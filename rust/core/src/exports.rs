use crate::{decimal, fail, Ledger, MonthClose, Result};
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, ZipWriter};

pub fn month_export(ledger: &Ledger, id: &str, format: &str) -> Result<Vec<u8>> {
    let month = ledger
        .month_closes
        .iter()
        .find(|m| m.id == id)
        .ok_or("Month-close snapshot not found.")?;
    let rows = report_rows(month, &ledger.settings.currency);
    match format {
        "xlsx" => xlsx(&rows),
        "pdf" => Ok(pdf(&rows)),
        _ => fail("Unsupported report format."),
    }
}
fn report_rows(month: &MonthClose, currency: &str) -> Vec<(String, String, Option<i64>)> {
    let mut rows = vec![
        ("Mizan month close".into(), month.period.clone(), None),
        ("Closing date".into(), month.date.to_string(), None),
        ("Currency".into(), currency.into(), None),
        ("Income".into(), String::new(), Some(month.income)),
        ("Spending".into(), String::new(), Some(month.expense)),
        (
            "Net cash flow".into(),
            String::new(),
            Some(month.income - month.expense),
        ),
        ("Net worth".into(), String::new(), Some(month.net_worth)),
    ];
    rows.extend(
        month
            .accounts
            .iter()
            .map(|(name, balance)| (name.clone(), String::new(), Some(*balance))),
    );
    if !month.notes.is_empty() {
        rows.push(("Notes".into(), month.notes.clone(), None));
    }
    rows
}
fn xml(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
        .fold(String::new(), |mut out, c| {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                _ => out.push(c),
            }
            out
        })
}
fn xlsx(rows: &[(String, String, Option<i64>)]) -> Result<Vec<u8>> {
    let mut out = ZipWriter::new(Cursor::new(Vec::new()));
    for (path, text) in [
        (
            "[Content_Types].xml",
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#,
        ),
        (
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#,
        ),
        (
            "xl/workbook.xml",
            r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Month close" sheetId="1" r:id="r1"/></sheets></workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#,
        ),
    ] {
        out.start_file(path, SimpleFileOptions::default())
            .map_err(|e| e.to_string())?;
        out.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    }
    let mut sheet = String::from(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cols><col min="1" max="1" width="30" customWidth="1"/><col min="2" max="2" width="42" customWidth="1"/></cols><sheetData>"#,
    );
    for (i, (name, text, amount)) in rows.iter().enumerate() {
        let row = i + 1;
        let value = match amount {
            Some(amount) => format!(r#"<c r="B{row}"><v>{}</v></c>"#, decimal(*amount)),
            None => format!(
                r#"<c r="B{row}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
                xml(text)
            ),
        };
        sheet.push_str(&format!(
            r#"<row r="{row}"><c r="A{row}" t="inlineStr"><is><t>{}</t></is></c>{value}</row>"#,
            xml(name)
        ));
    }
    sheet.push_str("</sheetData></worksheet>");
    out.start_file("xl/worksheets/sheet1.xml", SimpleFileOptions::default())
        .map_err(|e| e.to_string())?;
    out.write_all(sheet.as_bytes()).map_err(|e| e.to_string())?;
    out.finish()
        .map(|out| out.into_inner())
        .map_err(|e| e.to_string())
}
fn pdf(rows: &[(String, String, Option<i64>)]) -> Vec<u8> {
    let mut lines = Vec::new();
    for (name, text, value) in rows {
        let value = value.map(decimal).unwrap_or_else(|| text.clone());
        let line = format!("{name}   {value}");
        let mut split = String::new();
        for c in line.chars() {
            if c == '\n' || split.chars().count() >= 82 {
                lines.push(std::mem::take(&mut split));
            }
            if c != '\n' {
                split.push(c);
            }
        }
        lines.push(split);
    }
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        String::new(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
    ];
    let mut pages = Vec::new();
    for chunk in lines.chunks(40) {
        let page = objects.len() + 1;
        pages.push(format!("{page} 0 R"));
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",page+1));
        let mut content = String::from("BT /F1 12 Tf 46 788 Td 18 TL\n");
        for line in chunk {
            let line = line
                .chars()
                .map(|c| match c {
                    '(' | ')' | '\\' => format!("\\{c}"),
                    ' '..='~' => c.to_string(),
                    '\u{a0}'..='\u{ff}' => format!("\\{:03o}", c as u8),
                    _ => "?".into(),
                })
                .collect::<String>();
            content.push_str(&format!("({line}) Tj T*\n"));
        }
        content.push_str("ET");
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ));
    }
    objects[1] = format!(
        "<< /Type /Pages /Count {} /Kids [{}] >>",
        pages.len(),
        pages.join(" ")
    );
    let mut pdf = String::from("%PDF-1.4\n");
    let mut positions = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        positions.push(pdf.len());
        pdf.push_str(&format!("{} 0 obj\n{object}\nendobj\n", index + 1));
    }
    let xref = pdf.len();
    pdf.push_str(&format!(
        "xref\n0 {}\n0000000000 65535 f \n",
        positions.len() + 1
    ));
    for offset in positions {
        pdf.push_str(&format!("{offset:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    ));
    pdf.into_bytes()
}
