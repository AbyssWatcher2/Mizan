use chrono::NaiveDate;
use mizan_core::*;
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
};
fn ledger() -> Ledger {
    Ledger::from_json(include_str!("../../desktop/src/starter.json")).unwrap()
}
fn date(value: &str) -> NaiveDate {
    value.parse().unwrap()
}
fn entry(id: &str, kind: &str, amount: i64, account: &str, day: &str) -> Entry {
    Entry {
        id: id.into(),
        kind: kind.into(),
        amount,
        account: account.into(),
        date: date(day),
        category: Some("food".into()),
        name: id.into(),
        note: String::new(),
        project: String::new(),
        to: None,
        original: None,
        parts: None,
        foreign: None,
        bill_id: None,
        due: None,
        created: None,
    }
}
#[test]
fn card_transfers_and_split_foreign_refunds_match_the_legacy_ledger() {
    let mut l = ledger();
    let mut expense = entry("purchase", "expense", 50000, "card", "2026-11-12");
    expense.parts = Some(vec![
        Part {
            category: "food".into(),
            amount: 12000,
        },
        Part {
            category: "shopping".into(),
            amount: 38000,
        },
    ]);
    expense.foreign = Some(Foreign {
        currency: "USD".into(),
        amount: 1000,
        rate: 50.,
        parts: Some(vec![240, 760]),
    });
    let mut refund = entry("refund", "refund", 15000, "card", "2026-12-02");
    refund.original = Some("purchase".into());
    refund.foreign = Some(Foreign {
        currency: "USD".into(),
        amount: 300,
        rate: 50.,
        parts: None,
    });
    let mut payment = entry("payment", "transfer", 35000, "cash", "2026-12-02");
    payment.to = Some("card".into());
    l.transactions = vec![expense, refund, payment];
    l.validate().unwrap();
    assert_eq!(balance(&l, "card", None), 0);
    assert_eq!(balance(&l, "cash", None), -35000);
    let totals = summarize(
        &l,
        &Filter {
            from: Some(date("2026-12-01")),
            ..Filter::default()
        },
    );
    assert_eq!(totals.expense, -15000);
    assert_eq!(totals.categories["food"], -12000);
    assert_eq!(totals.categories["shopping"], -3000);
    let cells = report(
        &l,
        &Filter::default(),
        "spending",
        "category",
        "month",
        date("2026-12-31"),
    )
    .unwrap();
    assert_eq!(cells.iter().map(|cell| cell.amount).sum::<i64>(), 35000);
    assert_eq!(
        entry_ids(
            &l,
            &Filter {
                category: "shopping".into(),
                ..Filter::default()
            }
        ),
        vec!["purchase", "refund"]
    );
}
#[test]
fn report_slicers_and_chart_selection_keep_split_subtotals_in_ledger_currency() {
    let mut ledger = ledger();
    let mut purchase = entry("split", "expense", 50_000, "card", "2026-11-12");
    purchase.parts = Some(vec![
        Part {
            category: "groceries".into(),
            amount: 30_000,
        },
        Part {
            category: "shopping".into(),
            amount: 20_000,
        },
    ]);
    purchase.foreign = Some(Foreign {
        currency: "USD".into(),
        amount: 1_000,
        rate: 50.,
        parts: Some(vec![600, 400]),
    });
    ledger.transactions = vec![
        purchase,
        entry("other", "expense", 600, "cash", "2026-11-12"),
    ];
    let filter = Filter {
        slicers: Slicers {
            account: vec!["card".into(), "cash".into()],
            category: vec!["groceries".into(), "shopping".into()],
            currency: vec!["USD".into()],
            ..Slicers::default()
        },
        point: Some(ReportPoint {
            group: "category".into(),
            row: "groceries".into(),
            column_group: String::new(),
            column: String::new(),
        }),
        ..Filter::default()
    };
    let cells = report(&ledger, &filter, "cash flow", "day", "", date("2026-11-30")).unwrap();
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0].amount, -30_000);
    assert_eq!(cells[0].ids, ["split"]);
    assert_eq!(ledger.transactions[0].amount, 50_000);
    assert_eq!(summarize(&ledger, &filter).expense, 30_000);
    assert_eq!(entry_ids(&ledger, &filter), ["split"]);

    let legacy: Filter =
        serde_json::from_str(r#"{"account":"card","category":"groceries"}"#).unwrap();
    assert_eq!(summarize(&ledger, &legacy).expense, 30_000);
}

#[test]
fn compatible_encrypted_backup_keeps_records_and_rejects_the_wrong_password() {
    let l = ledger();
    let password = "test passphrase only";
    let encrypted = encode_backup(&l, password, &[17; 28]).unwrap();
    assert!(backup_requires_password(&encrypted));
    assert!(decode_backup(&encrypted, "incorrect").is_err());
    assert_eq!(decode_backup(&encrypted, password).unwrap(), l);
}
#[test]
fn rust_restores_an_encrypted_webcrypto_backup() {
    let input = include_str!("../../../test/webcrypto-backup.json");
    let restored = decode_backup(input, "Mizan test fixture").unwrap();
    assert_eq!(restored.transactions.len(), 1);
    assert_eq!(restored.transactions[0].id, "fixture-amount");
    assert_eq!(restored.transactions[0].entered(), 250);
    assert_eq!(restored.transactions[0].amount, 12500);
}
#[test]
fn forecast_and_net_worth_use_as_of_dates_and_do_not_change_posting() {
    let mut l = ledger();
    l.accounts[0].opening = 100000;
    l.assets.push(Asset {
        id: "asset".into(),
        name: "Car".into(),
        valuations: vec![
            Valuation {
                date: date("2026-11-01"),
                amount: 350000,
            },
            Valuation {
                date: date("2027-01-01"),
                amount: 300000,
            },
        ],
    });
    l.bills.push(Bill {
        id: "income".into(),
        name: "Paycheck".into(),
        kind: "paycheck".into(),
        amount: 100000,
        start: date("2026-11-28"),
        interval: "monthly".into(),
        account: "cash".into(),
        category: "salary".into(),
    });
    let scenario = Scenario {
        id: "plan".into(),
        name: "Purchase".into(),
        changes: vec![ScenarioChange {
            date: date("2026-11-25"),
            amount: -25000,
            name: "Cash purchase".into(),
        }],
    };
    let data = forecast(&l, date("2026-11-24"), Some(&scenario));
    assert_eq!(data[1].baseline, 100000);
    assert_eq!(data[1].scenario, 75000);
    assert_eq!(data[4].scenario, 175000);
    assert_eq!(net_worth(&l, date("2026-11-30")), 450000);
    assert_eq!(net_worth(&l, date("2027-01-01")), 400000);
    assert!(l.transactions.is_empty());
    assert_eq!(
        occurrence(date("2028-01-31"), "monthly", 1),
        Some(date("2028-02-29"))
    );
    assert_eq!(
        occurrence(date("2028-01-31"), "monthly", 2),
        Some(date("2028-03-31"))
    );
}
#[test]
fn file_merge_requires_choices_and_checks_references() {
    let mut local = ledger();
    local
        .transactions
        .push(entry("one", "expense", 500, "cash", "2026-11-12"));
    let mut incoming = local.clone();
    incoming.transactions[0].amount = 600;
    incoming
        .transactions
        .push(entry("two", "income", 1000, "cash", "2026-11-12"));
    assert_eq!(preview_merge(&local, &incoming).unwrap().additions, 1);
    assert!(merge(&local, &incoming, &[]).is_err());
    assert_eq!(
        merge(&local, &incoming, &[false]).unwrap().transactions[0].amount,
        500
    );
    assert_eq!(
        merge(&local, &incoming, &[true]).unwrap().transactions[0].amount,
        600
    );
    assert_eq!(local.transactions.len(), 1);
}
#[test]
fn statement_preview_uses_rules_and_marks_matches() {
    let mut l = ledger();
    l.transactions
        .push(entry("existing", "expense", 1500, "cash", "2026-11-26"));
    l.rules.push(Rule {
        id: "match".into(),
        contains: "ride".into(),
        category: "transport".into(),
    });
    let statement =
        "Date,Memo,Value\n2026-11-26,Ride,-15\n2026-11-26,Ride,-15\n2026-11-27,Ride,-18\n";
    let rows = statement_preview(
        &l,
        "cash",
        statement,
        &Mapping {
            date: 0,
            description: 1,
            amount: 2,
            invert: false,
            day_first: false,
        },
    )
    .unwrap();
    assert_eq!(rows[0].suggestion, "transport");
    assert_eq!(rows[0].matches, vec!["existing"]);
    assert!(rows[1].repeated_in_file);
    assert!(rows[2].matches.is_empty());
}
#[test]
fn closed_statement_blocks_edits_and_month_exports_are_readable() {
    let mut l = ledger();
    l.transactions
        .push(entry("one", "expense", 500, "cash", "2026-11-12"));
    l.reconciliations.push(Reconciliation {
        id: "close".into(),
        account: "cash".into(),
        date: date("2026-11-28"),
        balance: -500,
        entries: vec!["one".into()],
    });
    l.validate().unwrap();
    assert!(can_edit(&l, "one").is_err());
    l.month_closes.push(MonthClose {
        id: "month".into(),
        period: "2026-11".into(),
        date: date("2026-11-28"),
        income: 0,
        expense: 500,
        net_worth: -500,
        notes: "Test".into(),
        accounts: BTreeMap::from([("Cash".into(), -500)]),
    });
    let xlsx = month_export(&l, "month", "xlsx").unwrap();
    let mut zip = zip::ZipArchive::new(Cursor::new(xlsx)).unwrap();
    let mut sheet = String::new();
    zip.by_name("xl/worksheets/sheet1.xml")
        .unwrap()
        .read_to_string(&mut sheet)
        .unwrap();
    assert!(sheet.contains("<v>-5.00</v>"));
    let pdf = month_export(&l, "month", "pdf").unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(pdf.ends_with(b"%%EOF\n"));
}
