#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod store;

use chrono::{Local, NaiveDate};
use iced::widget::{
    button, checkbox, column, container, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{color, keyboard, Element, Length, Subscription, Task, Theme};
use mizan_core::*;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    path::PathBuf,
};
use store::Store;

fn main() -> iced::Result {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments.first().is_some_and(|a| a == "--smoke-test") {
        let result = (|| {
            let mode = arguments.get(1).ok_or("Missing test mode.")?;
            let path = arguments.get(2).ok_or("Missing test database path.")?;
            let (mut store, mut ledger) = Store::at(PathBuf::from(path))?;
            if mode == "create" {
                ledger
                    .notes
                    .insert("2026-11".into(), "Installer smoke ledger".into());
                store.save(&ledger)
            } else if ledger
                .notes
                .get("2026-11")
                .is_some_and(|note| note == "Installer smoke ledger")
            {
                Ok(())
            } else {
                Err("The upgraded app could not read the saved ledger.".into())
            }
        })();
        if let Err(error) = result {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    iced::application("Mizan", App::update, App::view)
        .theme(
            |app: &App| match app.ledger.as_ref().map(|l| l.settings.theme.as_str()) {
                Some("dark") => Theme::Dark,
                _ => Theme::Light,
            },
        )
        .subscription(App::subscription)
        .window_size((1150.0, 790.0))
        .run_with(|| (App::open(), Task::none()))
}

fn today() -> NaiveDate {
    Local::now().date_naive()
}
fn id() -> String {
    uuid::Uuid::new_v4().to_string()
}
fn stringify(error: impl fmt::Display) -> String {
    error.to_string()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Overview,
    Transactions,
    Accounts,
    Plan,
    Reports,
    Data,
}
impl Page {
    fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Transactions => "Activity",
            Self::Accounts => "Accounts",
            Self::Plan => "Plan",
            Self::Reports => "Reports",
            Self::Data => "Settings",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Choice {
    value: String,
    label: String,
}
impl fmt::Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.label.fmt(f)
    }
}
fn choices(values: &[&str]) -> Vec<Choice> {
    values
        .iter()
        .map(|value| Choice {
            value: (*value).into(),
            label: (*value).into(),
        })
        .collect()
}
#[derive(Clone, Debug)]
struct Form {
    kind: &'static str,
    id: String,
    fields: BTreeMap<&'static str, String>,
}
impl Form {
    fn new(kind: &'static str, id: String) -> Self {
        Self {
            kind,
            id,
            fields: BTreeMap::new(),
        }
    }
    fn set(&mut self, field: &'static str, value: impl Into<String>) {
        self.fields.insert(field, value.into());
    }
    fn get(&self, field: &str) -> &str {
        self.fields.get(field).map(String::as_str).unwrap_or("")
    }
    fn amount(&self, field: &str) -> Result<i64> {
        parse_amount(self.get(field))
    }
    fn date(&self, field: &str) -> Result<NaiveDate> {
        self.get(field)
            .parse()
            .map_err(|_| format!("Enter a valid {field} as YYYY-MM-DD."))
    }
}
#[derive(Clone, Debug)]
enum Message {
    Go(Page),
    New(&'static str),
    EditEntry(String),
    FormField(&'static str, String),
    Cancel,
    Save,
    Search(String),
    Filter(&'static str, String),
    OpenFile(&'static str),
    File(&'static str, std::result::Result<Option<String>, String>),
    Write(&'static str),
    WriteMonth(String, &'static str),
    Written(std::result::Result<Option<PathBuf>, String>),
    MergeChoice(usize, bool),
    Drill(Vec<String>),
    BuiltIn(String),
    SelectReport(String),
    Delete(&'static str, String),
    ConfirmDelete,
    Shortcut,
    Settings(&'static str, String),
}
enum Pending {
    Backup(String),
    Merge(Ledger, Vec<Option<bool>>),
    Csv(String, Vec<String>),
    Statement(Vec<StatementRow>),
}
struct App {
    store: Option<Store>,
    ledger: Option<Ledger>,
    page: Page,
    notice: String,
    form: Option<Form>,
    search: String,
    filter: Filter,
    selection: Option<BTreeSet<String>>,
    pending: Option<Pending>,
    report: String,
    deletion: Option<(&'static str, String)>,
}
impl App {
    fn open() -> Self {
        let (store, ledger, notice) = match Store::open() {
            Ok((store, ledger)) => (Some(store), Some(ledger), String::new()),
            Err(error) => (None, None, error),
        };
        Self {
            store,
            ledger,
            notice,
            page: Page::Overview,
            form: None,
            search: String::new(),
            filter: Filter::default(),
            selection: None,
            pending: None,
            report: "Cash flow".into(),
            deletion: None,
        }
    }
    fn subscription(&self) -> Subscription<Message> {
        keyboard::on_key_press(|key, modifiers| {
            if modifiers.control()
                && matches!(key,keyboard::Key::Character(c) if c.eq_ignore_ascii_case("n"))
            {
                Some(Message::Shortcut)
            } else {
                None
            }
        })
    }
    fn commit(&mut self, next: Ledger, message: &str) -> Result<()> {
        self.store
            .as_mut()
            .ok_or("Mizan could not open the database.")?
            .save(&next)?;
        self.ledger = Some(next);
        self.notice = message.into();
        Ok(())
    }
    fn new_form(&mut self, kind: &'static str) {
        let Some(ledger) = &self.ledger else {
            return;
        };
        let mut form = Form::new(kind, id());
        let account = ledger
            .transactions
            .iter()
            .filter_map(|entry| entry.created.map(|t| (t, &entry.account)))
            .max_by_key(|(t, _)| *t)
            .map(|(_, id)| id)
            .or_else(|| ledger.accounts.first().map(|a| &a.id))
            .cloned()
            .unwrap_or_default();
        let category = ledger
            .categories
            .iter()
            .find(|c| !c.archived)
            .map(|c| c.id.clone())
            .unwrap_or_default();
        form.set("date", today().to_string());
        form.set("account", account);
        form.set("category", category);
        form.set("currency", &ledger.settings.currency);
        form.set(
            "type",
            match kind {
                "Account" => "checking",
                "Schedule" => "bill",
                _ => "expense",
            },
        );
        form.set("interval", "monthly");
        form.set("chart", "bar");
        form.set("measure", "spending");
        form.set("group", "category");
        form.set("width", "1");
        self.form = Some(form);
        self.notice.clear();
    }
    fn handle(&mut self, message: Message) -> Result<Task<Message>> {
        match message {
            Message::Go(page) => {
                self.page = page;
                self.form = None;
                self.pending = None;
                self.deletion = None;
                self.selection = None;
                self.notice.clear();
            }
            Message::New(kind) => self.new_form(kind),
            Message::Shortcut if self.form.is_none() => self.new_form("Entry"),
            Message::Shortcut => (),
            Message::Search(value) => {
                self.search = value;
                self.selection = None;
            }
            Message::Filter(key, value) => match key {
                "from" => self.filter.from = value.parse().ok(),
                "through" => self.filter.through = value.parse().ok(),
                "account" => self.filter.account = value,
                "category" => self.filter.category = value,
                "project" => self.filter.project = value,
                _ => (),
            },
            Message::FormField(key, value) => {
                if let Some(form) = &mut self.form {
                    form.set(key, value);
                }
            }
            Message::Cancel => {
                self.form = None;
                self.pending = None;
                self.deletion = None;
                self.notice.clear();
            }
            Message::EditEntry(entry_id) => self.edit_entry(&entry_id)?,
            Message::Save => self.save_form()?,
            Message::OpenFile(kind) => {
                return Ok(Task::perform(pick_file(kind), move |result| {
                    Message::File(kind, result)
                }))
            }
            Message::File(kind, result) => {
                if let Some(content) = result? {
                    if kind == "Statement" {
                        let headers = statement_headers(&content)?;
                        self.pending = Some(Pending::Csv(content, headers));
                        self.new_form("Map statement");
                    } else {
                        self.pending = Some(Pending::Backup(content));
                        self.new_form(kind);
                    }
                }
            }
            Message::Write(kind) => return self.write(kind),
            Message::WriteMonth(id, format) => {
                let bytes = month_export(self.ledger.as_ref().unwrap(), &id, format)?;
                return Ok(Task::perform(save_file(format, bytes), Message::Written));
            }
            Message::Written(result) => {
                if let Some(path) = result? {
                    self.notice = format!("Saved {}", path.display());
                    self.form = None;
                }
            }
            Message::MergeChoice(index, value) => {
                if let Some(Pending::Merge(_, choices)) = &mut self.pending {
                    if let Some(choice) = choices.get_mut(index) {
                        *choice = Some(value);
                    }
                }
            }
            Message::Drill(ids) => {
                self.page = Page::Transactions;
                self.search.clear();
                self.selection = Some(ids.into_iter().collect());
            }
            Message::BuiltIn(name) | Message::SelectReport(name) => self.report = name,
            Message::Delete(section, id) => self.deletion = Some((section, id)),
            Message::ConfirmDelete => {
                if let Some((section, id)) = self.deletion.clone() {
                    let mut next = self.ledger.as_ref().unwrap().clone();
                    if section == "transactions" {
                        can_edit(&next, &id)?;
                    }
                    let mut value = serde_json::to_value(&next).map_err(stringify)?;
                    value[section]
                        .as_array_mut()
                        .ok_or("Unknown record type.")?
                        .retain(|r| r["id"] != id);
                    next = serde_json::from_value(value).map_err(stringify)?;
                    next.tombstones.entry(section.into()).or_default().push(id);
                    self.commit(next, "Removed.")?;
                    self.deletion = None;
                }
            }
            Message::Settings(key, value) => {
                let mut next = self.ledger.as_ref().unwrap().clone();
                match key {
                    "theme" => next.settings.theme = value,
                    "hide" => next.settings.hide = value == "true",
                    _ => (),
                }
                self.commit(next, "Preferences saved.")?;
            }
        }
        Ok(Task::none())
    }
    fn update(&mut self, message: Message) -> Task<Message> {
        match self.handle(message) {
            Ok(task) => task,
            Err(err) => {
                self.notice = err;
                Task::none()
            }
        }
    }
    fn edit_entry(&mut self, id: &str) -> Result<()> {
        let ledger = self.ledger.as_ref().ok_or("No ledger is open.")?;
        can_edit(ledger, id)?;
        let entry = ledger
            .transactions
            .iter()
            .find(|e| e.id == id)
            .ok_or("Entry not found.")?
            .clone();
        let mut form = Form::new("Entry", entry.id.clone());
        form.set("type", entry.kind);
        form.set("name", entry.name);
        form.set("account", entry.account);
        form.set("category", entry.category.unwrap_or_default());
        form.set("project", entry.project);
        form.set("note", entry.note);
        form.set("date", entry.date.to_string());
        form.set("to", entry.to.unwrap_or_default());
        form.set(
            "amount",
            decimal(entry.foreign.as_ref().map_or(entry.amount, |f| f.amount)),
        );
        form.set(
            "currency",
            entry
                .foreign
                .as_ref()
                .map_or(ledger.settings.currency.as_str(), |f| &f.currency),
        );
        if let Some(fx) = entry.foreign {
            form.set("rate", fx.rate.to_string());
        }
        if let Some(original) = entry.original {
            form.set("original", original);
        }
        self.form = Some(form);
        Ok(())
    }
    fn save_form(&mut self) -> Result<()> {
        let form = self.form.clone().ok_or("No form is open.")?;
        let mut next = self.ledger.as_ref().ok_or("No ledger is open.")?.clone();
        let date = || form.date("date");
        let amount = || form.amount("amount");
        let name = form.get("name").trim();
        let account = form.get("account");
        let category = form.get("category");
        match form.kind {
            "Entry" => {
                let previous = next.transactions.iter().find(|e| e.id == form.id).cloned();
                if previous.is_some() {
                    can_edit(&next, &form.id)?;
                }
                let kind = form.get("type");
                let native = amount()?;
                let curr = form.get("currency");
                let orig = next
                    .transactions
                    .iter()
                    .find(|e| e.id == form.get("original"));
                let foreign_rate = if kind == "refund" {
                    orig.and_then(|e| e.foreign.as_ref().map(|f| (f.currency.clone(), f.rate)))
                } else if curr != next.settings.currency {
                    Some((
                        curr.to_owned(),
                        form.get("rate")
                            .replace(',', ".")
                            .parse::<f64>()
                            .map_err(|_| "Enter an exchange rate.")?,
                    ))
                } else {
                    None
                };
                let mut total = if let Some((_, rate)) = &foreign_rate {
                    convert(native, *rate)?
                } else {
                    native
                };
                if let Some(original) = orig.filter(|_| kind == "refund") {
                    let other: Vec<_> = next
                        .transactions
                        .iter()
                        .filter(|e| e.original.as_deref() == Some(&original.id) && e.id != form.id)
                        .collect();
                    let remaining =
                        original.entered() - other.iter().map(|e| e.entered()).sum::<i64>();
                    let base = original.amount - other.iter().map(|e| e.amount).sum::<i64>();
                    if native > remaining {
                        return fail("The refund is larger than the remaining purchase.");
                    }
                    if foreign_rate.is_some() {
                        total = if native == remaining {
                            base
                        } else {
                            total.min(base - 1)
                        };
                    }
                }
                let mut entry = Entry {
                    id: form.id.clone(),
                    name: if name.is_empty() {
                        kind.into()
                    } else {
                        name.into()
                    },
                    kind: kind.into(),
                    amount: total,
                    account: account.into(),
                    date: date()?,
                    note: form.get("note").into(),
                    project: if matches!(kind, "expense" | "income") {
                        form.get("project").into()
                    } else {
                        String::new()
                    },
                    category: matches!(kind, "expense" | "income").then(|| category.into()),
                    to: (kind == "transfer").then(|| form.get("to").into()),
                    original: (kind == "refund").then(|| form.get("original").into()),
                    parts: None,
                    foreign: foreign_rate.map(|(currency, rate)| Foreign {
                        currency,
                        amount: native,
                        rate,
                        parts: None,
                    }),
                    bill_id: previous.as_ref().and_then(|e| e.bill_id.clone()),
                    due: previous.as_ref().and_then(|e| e.due),
                    created: previous
                        .as_ref()
                        .and_then(|e| e.created)
                        .or_else(|| Some(chrono::Utc::now().timestamp_millis() as u64)),
                };
                if kind == "expense" && !form.get("split amount").is_empty() {
                    let first = form.amount("split amount")?;
                    if !(1..native).contains(&first) {
                        return fail("The first split must be smaller than the total.");
                    }
                    let base_first = entry
                        .foreign
                        .as_ref()
                        .map_or(Ok(first), |f| convert(first, f.rate))?;
                    if let Some(f) = &mut entry.foreign {
                        f.parts = Some(vec![first, native - first]);
                    }
                    entry.parts = Some(vec![
                        Part {
                            category: category.into(),
                            amount: base_first,
                        },
                        Part {
                            category: form.get("second category").into(),
                            amount: total - base_first,
                        },
                    ]);
                } else if let Some(previous) = previous.as_ref().filter(|e| e.parts.is_some()) {
                    if entry.amount != previous.amount
                        || entry.category != previous.category
                        || entry
                            .foreign
                            .as_ref()
                            .map(|f| (&f.currency, f.rate, f.amount))
                            != previous
                                .foreign
                                .as_ref()
                                .map(|f| (&f.currency, f.rate, f.amount))
                    {
                        return fail("Enter the split amounts to change a split purchase.");
                    }
                    entry.parts = previous.parts.clone();
                    entry.foreign = previous.foreign.clone();
                }
                if form.get("favorite") == "true" && kind != "refund" {
                    let mut saved = entry.clone();
                    saved.id = id();
                    saved.bill_id = None;
                    saved.due = None;
                    saved.created = None;
                    next.favorites.push(saved);
                }
                next.transactions.retain(|e| e.id != entry.id);
                next.transactions.push(entry);
            }
            "Account" => next.accounts.push(Account {
                id: form.id.clone(),
                name: name.into(),
                kind: form.get("type").into(),
                opening: if matches!(form.get("type"), "card" | "loan") {
                    -amount()?
                } else {
                    amount()?
                },
            }),
            "Category" => next.categories.push(Category {
                id: form.id.clone(),
                name: name.into(),
                kind: form.get("type").into(),
                icon: "grid".into(),
                color: (next.categories.len() % 8) as u8,
                archived: false,
            }),
            "Schedule" => next.bills.push(Bill {
                id: form.id.clone(),
                name: name.into(),
                kind: form.get("type").into(),
                amount: amount()?,
                start: date()?,
                interval: form.get("interval").into(),
                account: account.into(),
                category: category.into(),
            }),
            "Confirm schedule" => {
                let bill = next
                    .bills
                    .iter()
                    .find(|b| b.id == form.get("bill"))
                    .ok_or("Select a schedule.")?;
                let due = date()?;
                if !occurrences(bill.start, &bill.interval, due, due).contains(&due) {
                    return fail("Choose a valid due date for the schedule.");
                }
                let kind = if bill.kind == "paycheck" {
                    "income"
                } else {
                    "expense"
                };
                next.transactions.push(Entry {
                    id: id(),
                    name: bill.name.clone(),
                    kind: kind.into(),
                    amount: amount()?,
                    account: bill.account.clone(),
                    date: form.date("paid date")?,
                    note: String::new(),
                    project: String::new(),
                    category: Some(bill.category.clone()),
                    to: None,
                    original: None,
                    parts: None,
                    foreign: None,
                    bill_id: Some(bill.id.clone()),
                    due: Some(due),
                    created: None,
                });
            }
            "Budget" => next.budgets.push(Budget {
                id: form.id.clone(),
                category: category.into(),
                amount: amount()?,
            }),
            "Savings goal" => next.goals.push(Goal {
                id: form.id.clone(),
                name: name.into(),
                target: amount()?,
                date: form.get("date").into(),
                contributions: vec![],
            }),
            "Contribution" => next
                .goals
                .iter_mut()
                .find(|g| g.id == form.get("goal"))
                .ok_or("Select a savings goal.")?
                .contributions
                .push(Contribution {
                    id: id(),
                    amount: amount()?,
                    date: date()?,
                }),
            "Project" => next.projects.push(Project {
                id: form.id.clone(),
                name: name.into(),
                budget: amount()?,
                note: form.get("note").into(),
            }),
            "Asset" => next.assets.push(Asset {
                id: form.id.clone(),
                name: name.into(),
                valuations: vec![Valuation {
                    date: date()?,
                    amount: amount()?,
                }],
            }),
            "Valuation" => {
                let value = Valuation {
                    date: date()?,
                    amount: amount()?,
                };
                let asset = next
                    .assets
                    .iter_mut()
                    .find(|a| a.id == form.get("asset"))
                    .ok_or("Select an asset.")?;
                asset.valuations.retain(|v| v.date != value.date);
                asset.valuations.push(value);
            }
            "Debt plan" => next.debt_plans.push(DebtPlan {
                id: form.id.clone(),
                name: name.into(),
                account: account.into(),
                from: form.get("from").into(),
                amount: amount()?,
                start: date()?,
                interval: form.get("interval").into(),
            }),
            "Import rule" => next.rules.push(Rule {
                id: form.id.clone(),
                contains: name.into(),
                category: category.into(),
            }),
            "Scenario" => next.scenarios.push(Scenario {
                id: form.id.clone(),
                name: name.into(),
                changes: vec![ScenarioChange {
                    date: date()?,
                    amount: amount()?,
                    name: form.get("note").into(),
                }],
            }),
            "Reconcile" => {
                let date = date()?;
                next.reconciliations.push(Reconciliation {
                    id: form.id.clone(),
                    account: account.into(),
                    date,
                    balance: amount()?,
                    entries: statement_ids(&next, account, date),
                });
            }
            "Month close" => {
                let through = date()?;
                let from = cycle_start(through, next.settings.start_day);
                let totals = summarize(
                    &next,
                    &Filter {
                        from: Some(from),
                        through: Some(through),
                        ..Filter::default()
                    },
                );
                let snapshot = MonthClose {
                    id: form.id.clone(),
                    period: from.format("%Y-%m").to_string(),
                    date: through,
                    income: totals.income,
                    expense: totals.expense,
                    net_worth: net_worth(&next, through),
                    notes: form.get("note").into(),
                    accounts: next
                        .accounts
                        .iter()
                        .map(|a| (a.name.clone(), balance(&next, &a.id, Some(through))))
                        .collect(),
                };
                next.month_closes.push(snapshot);
            }
            "Report" => {
                let tile = Tile {
                    id: id(),
                    title: name.into(),
                    chart: form.get("chart").into(),
                    measure: form.get("measure").into(),
                    group: form.get("group").into(),
                    column: form.get("column").into(),
                    width: form.get("width").parse().unwrap_or(1),
                };
                if let Some(report) = next.reports.iter_mut().find(|r| r.id == form.get("report")) {
                    report.tiles.push(tile);
                } else {
                    next.reports.push(Report {
                        id: form.id.clone(),
                        name: name.into(),
                        filter: self.filter.clone(),
                        tiles: vec![tile],
                    });
                    self.report = form.id.clone();
                }
            }
            "Map statement" => {
                let Some(Pending::Csv(csv, _)) = &self.pending else {
                    return fail("Choose a statement file first.");
                };
                let index = |field| {
                    form.get(field)
                        .parse::<usize>()
                        .map_err(|_| "Map every required column.".to_string())
                };
                let mapping = Mapping {
                    date: index("date column")?,
                    description: index("description column")?,
                    amount: index("amount column")?,
                    invert: form.get("invert") == "true",
                    day_first: form.get("day first") == "true",
                };
                let rows = statement_preview(&next, account, csv, &mapping)?;
                self.pending = Some(Pending::Statement(rows));
                self.form = Some(Form::new("Import statement", account.into()));
                return Ok(());
            }
            "Import statement" => {
                let Some(Pending::Statement(rows)) = &self.pending else {
                    return fail("Preview a statement first.");
                };
                for row in rows
                    .iter()
                    .filter(|r| r.matches.is_empty() && !r.repeated_in_file)
                {
                    let category = if next
                        .categories
                        .iter()
                        .any(|c| c.id == row.suggestion && !c.archived)
                    {
                        row.suggestion.clone()
                    } else {
                        next.categories
                            .iter()
                            .find(|c| !c.archived)
                            .ok_or("Add a category before importing.")?
                            .id
                            .clone()
                    };
                    next.transactions.push(Entry {
                        id: id(),
                        name: row.name.clone(),
                        kind: if row.amount < 0 {
                            "expense".into()
                        } else {
                            "income".into()
                        },
                        amount: row.amount.abs(),
                        account: form.id.clone(),
                        date: row.date,
                        note: String::new(),
                        project: String::new(),
                        category: Some(category),
                        to: None,
                        original: None,
                        parts: None,
                        foreign: None,
                        bill_id: None,
                        due: None,
                        created: None,
                    });
                }
            }
            "Restore backup" | "Merge backup" => {
                let Some(Pending::Backup(content)) = &self.pending else {
                    return fail("Choose a backup first.");
                };
                let decoded = decode_backup(content, form.get("password"))?;
                if form.kind == "Merge backup" {
                    let preview = preview_merge(&next, &decoded)?;
                    self.pending =
                        Some(Pending::Merge(decoded, vec![None; preview.conflicts.len()]));
                    self.form = Some(Form::new("Confirm merge", id()));
                } else {
                    self.pending = Some(Pending::Merge(decoded, vec![]));
                    self.form = Some(Form::new("Confirm restore", id()));
                }
                return Ok(());
            }
            "Confirm merge" | "Confirm restore" => {
                let Some(Pending::Merge(incoming, choices)) = &self.pending else {
                    return fail("Choose a backup first.");
                };
                if form.kind == "Confirm restore" {
                    next = incoming.clone();
                } else {
                    let choices = choices
                        .iter()
                        .copied()
                        .collect::<Option<Vec<_>>>()
                        .ok_or("Choose a version for every conflict.")?;
                    next = merge(&next, incoming, &choices)?;
                }
            }
            "Encrypted backup" => return fail("Use Download to create the backup."),
            _ => return fail("Unknown form."),
        }
        self.commit(next, "Saved.")?;
        self.form = None;
        self.pending = None;
        Ok(())
    }
    fn write(&self, kind: &'static str) -> Result<Task<Message>> {
        let ledger = self.ledger.as_ref().ok_or("No ledger is open.")?.clone();
        let filter = self.filter.clone();
        let password = self
            .form
            .as_ref()
            .map(|f| f.get("password").to_owned())
            .unwrap_or_default();
        let confirmation = self
            .form
            .as_ref()
            .map(|f| f.get("confirm").to_owned())
            .unwrap_or_default();
        if kind == "Encrypted backup" && password != confirmation {
            return fail("The passwords must match.");
        }
        let content = move || match kind {
            "Encrypted backup" => {
                let mut entropy = [0_u8; 28];
                getrandom::fill(&mut entropy).map_err(stringify)?;
                Ok(encode_backup(&ledger, &password, &entropy)?.into_bytes())
            }
            "CSV" => csv_export(&ledger, &filter),
            _ => serde_json::to_vec_pretty(&ledger).map_err(stringify),
        };
        Ok(Task::perform(
            async move {
                let extension = if kind == "CSV" { "csv" } else { "json" };
                let Some(file) = rfd::AsyncFileDialog::new()
                    .set_file_name(format!("mizan-{}.{extension}", today()))
                    .save_file()
                    .await
                else {
                    return Ok(None);
                };
                let path = file.path().to_path_buf();
                let bytes = content()?;
                std::fs::write(&path, bytes).map_err(stringify)?;
                Ok(Some(path))
            },
            Message::Written,
        ))
    }
    fn money(&self, amount: i64) -> String {
        let settings = &self.ledger.as_ref().unwrap().settings;
        if settings.hide {
            "••••".into()
        } else {
            format!("{} {}", settings.currency, decimal(amount))
        }
    }
    fn view(&self) -> Element<'_, Message> {
        let Some(ledger) = &self.ledger else {
            return container(text(&self.notice).size(22)).padding(36).into();
        };
        let rail = column![
            text("Mizan").size(34).color(color!(0x256453)),
            button("+ New entry")
                .on_press(Message::New("Entry"))
                .width(Length::Fill),
        ]
        .spacing(12);
        let rail = [
            Page::Overview,
            Page::Transactions,
            Page::Accounts,
            Page::Plan,
            Page::Reports,
            Page::Data,
        ]
        .into_iter()
        .fold(rail, |rail, page| {
            rail.push(
                button(text(page.label()).size(16))
                    .width(Length::Fill)
                    .style(if self.page == page {
                        button::primary
                    } else {
                        button::text
                    })
                    .on_press(Message::Go(page)),
            )
        });
        let content = if let Some((_, _)) = &self.deletion {
            column![
                text("Remove this record?").size(30),
                row![
                    button("Remove").on_press(Message::ConfirmDelete),
                    button("Cancel").on_press(Message::Cancel)
                ]
                .spacing(12)
            ]
            .spacing(18)
            .into()
        } else if let Some(form) = &self.form {
            self.form_view(ledger, form)
        } else {
            match self.page {
                Page::Overview => self.overview(ledger),
                Page::Transactions => self.activity(ledger),
                Page::Accounts => self.accounts(ledger),
                Page::Plan => self.plan(ledger),
                Page::Reports => self.reports(ledger),
                Page::Data => self.data(ledger),
            }
        };
        row![
            container(rail).padding(22).width(195).height(Length::Fill),
            container(
                column![
                    scrollable(content).height(Length::Fill),
                    text(&self.notice).size(15).color(color!(0x256453))
                ]
                .spacing(10)
            )
            .height(Length::Fill)
            .width(Length::Fill)
            .padding(28)
        ]
        .into()
    }
    fn overview<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let date = today();
        let from = cycle_start(date, ledger.settings.start_day);
        let totals = summarize(
            ledger,
            &Filter {
                from: Some(from),
                through: Some(date),
                ..Filter::default()
            },
        );
        let cards = row![
            metric("Income", self.money(totals.income)),
            metric("Spending", self.money(totals.expense)),
            metric("Net cash flow", self.money(totals.net)),
            metric("Net worth", self.money(net_worth(ledger, date)))
        ]
        .spacing(16);
        let mut content = column![
            text("Overview").size(36),
            text(from.format("%B %Y").to_string()).size(18),
            cards,
            text("Recent activity").size(24)
        ]
        .spacing(18);
        let mut rows = ledger.transactions.iter().collect::<Vec<_>>();
        rows.sort_by_key(|r| std::cmp::Reverse((r.date, r.created)));
        for entry in rows.into_iter().take(8) {
            content = content.push(
                row![
                    text(entry.date.to_string()).width(120),
                    text(&entry.name).width(Length::Fill),
                    text(self.money(entry.amount))
                ]
                .spacing(14),
            );
        }
        content.into()
    }
    fn activity<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let mut filter = self.filter.clone();
        filter.search = self.search.clone();
        let ids = entry_ids(ledger, &filter);
        let mut rows: Vec<_> = ledger
            .transactions
            .iter()
            .filter(|e| {
                ids.binary_search(&e.id).is_ok()
                    && self
                        .selection
                        .as_ref()
                        .is_none_or(|ids| ids.contains(&e.id))
            })
            .collect();
        rows.sort_by_key(|e| std::cmp::Reverse((e.date, e.created)));
        let mut content = column![
            text("Activity").size(36),
            row![
                text_input("Search transactions", &self.search).on_input(Message::Search),
                button("Export CSV").on_press(Message::Write("CSV"))
            ]
            .spacing(12),
            self.filters(ledger),
            text(format!("{} transactions", rows.len())).size(15),
            row![
                text("Date").width(115),
                text("Description").width(Length::Fill),
                text("Account").width(155),
                text("Amount").width(150)
            ]
            .spacing(10),
        ]
        .spacing(12);
        for entry in rows.into_iter().take(500) {
            let account = ledger
                .accounts
                .iter()
                .find(|a| a.id == entry.account)
                .map(|a| a.name.as_str())
                .unwrap_or("");
            content = content.push(
                row![
                    text(entry.date.to_string()).width(115),
                    button(text(&entry.name))
                        .style(button::text)
                        .width(Length::Fill)
                        .on_press(Message::EditEntry(entry.id.clone())),
                    text(account).width(155),
                    text(self.money(if entry.kind == "expense" {
                        -entry.amount
                    } else {
                        entry.amount
                    }))
                    .width(150),
                    button("Remove")
                        .style(button::text)
                        .on_press(Message::Delete("transactions", entry.id.clone()))
                ]
                .spacing(10)
                .align_y(iced::Alignment::Center),
            );
        }
        content.into()
    }
    fn accounts<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let mut content = column![
            text("Accounts").size(36),
            row![
                button("Add account").on_press(Message::New("Account")),
                button("Reconcile").on_press(Message::New("Reconcile")),
                button("Add asset").on_press(Message::New("Asset")),
                button("Update valuation").on_press(Message::New("Valuation"))
            ]
            .spacing(12)
        ]
        .spacing(16);
        for a in &ledger.accounts {
            let value = balance(ledger, &a.id, Some(today()));
            content = content.push(
                row![
                    text(&a.name).width(Length::Fill),
                    text(&a.kind).width(110),
                    text(self.money(value)).width(200),
                    button("Remove")
                        .style(button::text)
                        .on_press(Message::Delete("accounts", a.id.clone()))
                ]
                .spacing(10),
            );
        }
        content = content.push(text("Assets").size(24));
        for asset in &ledger.assets {
            let value = asset
                .valuations
                .iter()
                .filter(|v| v.date <= today())
                .max_by_key(|v| v.date)
                .map_or(0, |v| v.amount);
            content = content.push(
                row![
                    text(&asset.name).width(Length::Fill),
                    text(self.money(value))
                ]
                .spacing(12),
            );
        }
        content = content.push(text("Reconciled statements").size(24));
        for r in &ledger.reconciliations {
            let account = ledger
                .accounts
                .iter()
                .find(|a| a.id == r.account)
                .map_or("", |a| &a.name);
            content = content.push(
                row![
                    text(format!("{account} · {}", r.date)).width(Length::Fill),
                    text(self.money(r.balance)),
                    button("Reopen").on_press(Message::Delete("reconciliations", r.id.clone()))
                ]
                .spacing(12),
            );
        }
        content.into()
    }
    fn plan<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let mut content = column![
            text("Plan").size(36),
            row![
                button("Schedule").on_press(Message::New("Schedule")),
                button("Confirm due item").on_press(Message::New("Confirm schedule")),
                button("Budget").on_press(Message::New("Budget")),
                button("Savings goal").on_press(Message::New("Savings goal")),
                button("Contribution").on_press(Message::New("Contribution"))
            ]
            .spacing(10),
            row![
                button("Project").on_press(Message::New("Project")),
                button("Debt plan").on_press(Message::New("Debt plan")),
                button("New scenario").on_press(Message::New("Scenario")),
                button("Close month").on_press(Message::New("Month close"))
            ]
            .spacing(10),
        ]
        .spacing(16);
        let points = forecast(ledger, today(), ledger.scenarios.last());
        if let Some(low) = points.iter().min_by_key(|p| p.scenario) {
            content = content.push(
                row![
                    metric("90-day forecast low", self.money(low.scenario)),
                    metric("Date", low.date.to_string())
                ]
                .spacing(16),
            );
        }
        content = content.push(text("Scheduled bills and income").size(24));
        for bill in &ledger.bills {
            content = content.push(
                row![
                    text(&bill.name).width(Length::Fill),
                    text(&bill.interval),
                    text(self.money(bill.amount)),
                    button("Remove")
                        .style(button::text)
                        .on_press(Message::Delete("bills", bill.id.clone()))
                ]
                .spacing(15),
            );
        }
        content = content.push(text("Budgets, goals, and projects").size(24));
        for b in &ledger.budgets {
            let name = ledger
                .categories
                .iter()
                .find(|c| c.id == b.category)
                .map_or("Overall", |c| c.name.as_str());
            let filter = Filter {
                from: Some(cycle_start(today(), ledger.settings.start_day)),
                through: Some(today()),
                category: b.category.clone(),
                ..Filter::default()
            };
            content = content.push(
                row![
                    text(name).width(Length::Fill),
                    text(format!(
                        "{} left",
                        self.money(b.amount - summarize(ledger, &filter).expense)
                    )),
                    button("Remove")
                        .style(button::text)
                        .on_press(Message::Delete("budgets", b.id.clone()))
                ]
                .spacing(12),
            );
        }
        for goal in &ledger.goals {
            content = content.push(text(format!(
                "{} · {} of {}",
                goal.name,
                self.money(goal.contributions.iter().map(|c| c.amount).sum()),
                self.money(goal.target)
            )));
        }
        for project in &ledger.projects {
            content = content.push(text(format!(
                "{} · {} spent",
                project.name,
                self.money(
                    summarize(
                        ledger,
                        &Filter {
                            project: project.id.clone(),
                            ..Filter::default()
                        }
                    )
                    .expense
                )
            )));
        }
        content = content.push(text("Month-close snapshots").size(24));
        for close in &ledger.month_closes {
            content = content.push(
                row![
                    text(format!(
                        "{} · {} cash flow · {} net worth",
                        close.period,
                        self.money(close.income - close.expense),
                        self.money(close.net_worth)
                    ))
                    .width(Length::Fill),
                    button("Excel").on_press(Message::WriteMonth(close.id.clone(), "xlsx")),
                    button("PDF").on_press(Message::WriteMonth(close.id.clone(), "pdf"))
                ]
                .spacing(10),
            );
        }
        content.into()
    }
    fn filters<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let options = |mut items: Vec<Choice>| {
            items.insert(
                0,
                Choice {
                    value: String::new(),
                    label: "All".into(),
                },
            );
            items
        };
        row![
            filter_choice(
                "Account",
                "account",
                options(account_choices(ledger)),
                &self.filter.account
            ),
            filter_choice(
                "Category",
                "category",
                options(category_choices(ledger)),
                &self.filter.category
            ),
            filter_choice(
                "Project",
                "project",
                options(named_choices(&ledger.projects, |p| (&p.id, &p.name))),
                &self.filter.project
            )
        ]
        .spacing(10)
        .into()
    }
    fn reports<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let builtins = [
            ("Cash flow", "cash flow", "month"),
            ("Spending", "spending", "category"),
            ("Budgets", "budget variance", "category"),
            ("Net worth", "net worth", "month"),
            ("Debt", "debt", "account"),
        ];
        let tabs = builtins.iter().fold(row![].spacing(8), |r, (title, _, _)| {
            r.push(button(*title).on_press(Message::BuiltIn((*title).into())))
        });
        let report_list = ledger.reports.iter().fold(row![].spacing(8), |r, p| {
            r.push(button(text(&p.name)).on_press(Message::SelectReport(p.id.clone())))
        });
        let mut content = column![
            text("Reports").size(36),
            tabs,
            report_list,
            self.filters(ledger),
            button("Add report tile").on_press(Message::New("Report"))
        ]
        .spacing(14);
        let tile = |title: &str,
                    measure: &str,
                    group: &str,
                    column: &str,
                    chart: &str,
                    filter: &Filter|
         -> Element<'a, Message> {
            let mut widget = iced::widget::column![text(title.to_owned()).size(22)].spacing(6);
            match report(ledger, filter, measure, group, column, today()) {
                Ok(cells) => {
                    let max = cells
                        .iter()
                        .map(|c| c.amount.unsigned_abs())
                        .max()
                        .unwrap_or(1)
                        .max(1);
                    for cell in cells.into_iter().take(80) {
                        let label = label_for(ledger, &cell.row);
                        let caption = if cell.column.is_empty() {
                            label
                        } else {
                            format!("{label} · {}", label_for(ledger, &cell.column))
                        };
                        let control = button(text(caption))
                            .style(button::text)
                            .width(190)
                            .on_press(Message::Drill(cell.ids));
                        let graph = if matches!(chart, "table" | "pivot" | "metric")
                            || ledger.settings.hide
                        {
                            Element::from(Space::with_width(Length::Fill))
                        } else {
                            Element::from(
                                iced::widget::progress_bar(
                                    0.0..=1.0,
                                    cell.amount.unsigned_abs() as f32 / max as f32,
                                )
                                .width(Length::Fill)
                                .height(8),
                            )
                        };
                        widget = widget.push(
                            row![control, graph, text(self.money(cell.amount)).width(150)]
                                .spacing(12)
                                .align_y(iced::Alignment::Center),
                        );
                    }
                }
                Err(error) => widget = widget.push(text(error)),
            }
            container(widget).padding(14).width(Length::Fill).into()
        };
        if let Some(saved) = ledger.reports.iter().find(|r| r.id == self.report) {
            for t in &saved.tiles {
                content = content.push(tile(
                    &t.title,
                    &t.measure,
                    &t.group,
                    &t.column,
                    &t.chart,
                    &saved.filter,
                ));
            }
        } else {
            let (title, measure, group) = builtins
                .iter()
                .find(|(title, _, _)| *title == self.report)
                .copied()
                .unwrap_or(builtins[0]);
            content = content.push(tile(title, measure, group, "", "bar", &self.filter));
        }
        content.into()
    }
    fn data<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        column![
            text("Settings").size(36),
            text("Data and backups").size(24),
            row![
                button("Encrypted backup").on_press(Message::New("Encrypted backup")),
                button("Unencrypted backup").on_press(Message::Write("Plain")),
                button("Restore backup").on_press(Message::OpenFile("Restore backup")),
                button("Merge backup").on_press(Message::OpenFile("Merge backup"))
            ]
            .spacing(10),
            text("Statement import").size(24),
            row![
                button("Import CSV statement").on_press(Message::OpenFile("Statement")),
                button("Add category rule").on_press(Message::New("Import rule"))
            ]
            .spacing(10),
            text("Preferences").size(24),
            row![
                button("Light").on_press(Message::Settings("theme", "light".into())),
                button("Dark").on_press(Message::Settings("theme", "dark".into())),
                checkbox("Hide amounts", ledger.settings.hide)
                    .on_toggle(|hide| Message::Settings("hide", hide.to_string())),
                button("Add category").on_press(Message::New("Category"))
            ]
            .spacing(14),
        ]
        .spacing(16)
        .into()
    }
    fn form_view<'a>(&'a self, ledger: &'a Ledger, form: &'a Form) -> Element<'a, Message> {
        let mut content = iced::widget::column![text(form.kind).size(32)]
            .spacing(13)
            .max_width(700);
        let input = |field, caption| field_ui(form, field, caption);
        let picker = |field, caption, options| select_ui(form, field, caption, options);
        let accounts = || account_choices(ledger);
        let categories = || {
            category_choices(ledger)
                .into_iter()
                .filter(|c| {
                    form.get("search category").is_empty()
                        || c.label
                            .to_lowercase()
                            .contains(&form.get("search category").to_lowercase())
                })
                .collect()
        };
        let value = || input("amount", "Amount");
        let date = || input("date", "Date (YYYY-MM-DD)");
        let name = || input("name", "Name");
        let note = || input("note", "Note");
        let category = || picker("category", "Category", categories());
        let account = || picker("account", "Account", accounts());
        let interval = || {
            picker(
                "interval",
                "Repeats",
                choices(&["weekly", "biweekly", "monthly", "quarterly", "yearly"]),
            )
        };
        content=match form.kind {
            "Entry" => {
                let mut kinds=choices(&["expense","income","transfer","refund"]);
                if form.get("type")=="refund" {kinds.swap(0,3);}
                content=content.push(picker("type","Entry type",kinds)).push(row![value(),picker("currency","Currency",choices(&[&ledger.settings.currency,"USD","EGP"]))].spacing(12));
                if form.get("currency")!=ledger.settings.currency && form.get("type")!="refund" {
                    content=content.push(input("rate","Exchange rate in ledger currency"));
                    if let Ok(amount)=form.amount("amount") {if let Ok(rate)=form.get("rate").parse() {if let Ok(total)=convert(amount,rate) {
                        content=content.push(text(format!("Ledger amount {}",self.money(total))));
                    }}}
                }
                content=content.push(row![account(),date()].spacing(12)).push(name());
                match form.get("type") {
                    "transfer"=>content=content.push(picker("to","To account",accounts().into_iter().filter(|a|a.value!=form.get("account")).collect())),
                    "refund"=>content=content.push(picker("original","Original expense",named_choices(
                        &ledger.transactions.iter().filter(|e|e.kind=="expense").collect::<Vec<_>>(),|e|(&e.id,&e.name)))),
                    _=>{
                        content=content.push(row![input("search category","Find a category"),category()].spacing(12))
                            .push(picker("project","Project",with_empty(named_choices(&ledger.projects,|p|(&p.id,&p.name)),"None")));
                        if form.get("type")=="expense" {
                            content=content.push(row![input("split amount","Optional first split amount"),picker("second category","Second split category",category_choices(ledger))].spacing(12));
                        }
                    }
                }
                content.push(note()).push(checkbox("Save as favorite",form.get("favorite")=="true").on_toggle(|value|Message::FormField("favorite",value.to_string())))
            }
            "Account"=>content.push(name()).push(picker("type","Account type",choices(&["cash","checking","savings","card","loan"]))).push(input("amount","Opening balance or amount owed")),
            "Category"=>content.push(name()).push(picker("type","Category type",choices(&["expense","income"]))),
            "Schedule"=>content.push(name()).push(row![picker("type","Type",choices(&["bill","subscription","paycheck"])),interval()].spacing(12)).push(row![value(),date(),account(),category()].spacing(12)),
            "Confirm schedule"=>content.push(picker("bill","Schedule",named_choices(&ledger.bills,|b|(&b.id,&b.name)))).push(date()).push(input("paid date","Paid date (YYYY-MM-DD)")).push(value()),
            "Budget"=>content.push(picker("category","Budget category",with_empty(category_choices(ledger),"Overall spending"))).push(value()),
            "Savings goal"=>content.push(name()).push(value()).push(date()),
            "Contribution"=>content.push(picker("goal","Savings goal",named_choices(&ledger.goals,|g|(&g.id,&g.name)))).push(value()).push(date()),
            "Project"=>content.push(name()).push(input("amount","Budget")).push(note()),
            "Asset"=>content.push(name()).push(value()).push(date()),
            "Valuation"=>content.push(picker("asset","Asset",named_choices(&ledger.assets,|a|(&a.id,&a.name)))).push(value()).push(date()),
            "Debt plan"=>content.push(name()).push(row![picker("account","Debt account",named_choices(&ledger.accounts.iter().filter(|a|matches!(a.kind.as_str(),"card"|"loan")).collect::<Vec<_>>(),|a|(&a.id,&a.name))),
                picker("from","Payment account",named_choices(&ledger.accounts.iter().filter(|a|matches!(a.kind.as_str(),"cash"|"checking"|"savings")).collect::<Vec<_>>(),|a|(&a.id,&a.name)))].spacing(12))
                .push(row![value(),date(),interval()].spacing(12)),
            "Scenario"=>content.push(name()).push(input("amount","Change to cash (negative for spending)")).push(date()).push(input("note","What changes?")),
            "Reconcile"=>content.push(account()).push(date()).push(input("amount","Statement closing balance")).push(text("Enter a negative balance for debt owed.")),
            "Month close"=>content.push(date()).push(note()).push(text("Review account balances, unpaid schedules and any unreconciled activity before closing.")),
            "Import rule"=>content.push(input("name","Description contains")).push(category()),
            "Report"=>content.push(name()).push(picker("report","Add to report",with_empty(named_choices(&ledger.reports,|r|(&r.id,&r.name)),"New report"))).push(row![picker("chart","Chart or table",choices(CHARTS)),picker("measure","Measure",choices(MEASURES))].spacing(12))
                .push(row![picker("group","Rows",choices(GROUPS)),picker("column","Columns",choices(GROUPS)),picker("width","Tile width",choices(&["1","2"]))].spacing(12)),
            "Encrypted backup"=>content.push(password_ui(form,"password","Backup password")).push(password_ui(form,"confirm","Repeat password")),
            "Restore backup"|"Merge backup"=>content.push(password_ui(form,"password","Backup password, if encrypted")),
            "Confirm restore" => {
                let count=if let Some(Pending::Merge(incoming,_))=&self.pending {incoming.transactions.len()} else {0};
                content.push(text(format!("Replace this ledger with the backup containing {count} transactions?")))
            }
            "Confirm merge" => {
                if let Some(Pending::Merge(incoming,choices))=&self.pending {
                    if let Ok(preview)=preview_merge(ledger,incoming) {
                        content=content.push(text(format!("{} additions · {} conflicts",preview.additions,preview.conflicts.len())));
                        for (i,conflict) in preview.conflicts.iter().enumerate() {
                            content=content.push(text(format!("{} · {}",conflict.section,conflict.id))).push(row![
                                button(text(format!("Keep local · {}",record_name(&conflict.local)))).style(if choices[i]==Some(false) {button::primary}else{button::secondary}).on_press(Message::MergeChoice(i,false)),
                                button(text(format!("Use file · {}",record_name(&conflict.incoming)))).style(if choices[i]==Some(true) {button::primary}else{button::secondary}).on_press(Message::MergeChoice(i,true)),
                            ].spacing(10));
                        }
                    }
                }
                content
            }
            "Map statement" => {
                let headers=if let Some(Pending::Csv(_,headers))=&self.pending {headers.iter().enumerate().map(|(n,h)|Choice{value:n.to_string(),label:h.clone()}).collect::<Vec<_>>()}else{vec![]};
                content.push(account()).push(row![picker("date column","Date column",headers.clone()),picker("description column","Description column",headers.clone()),picker("amount column","Amount column",headers)].spacing(12))
                    .push(checkbox("Day before month",form.get("day first")=="true").on_toggle(|v|Message::FormField("day first",v.to_string())))
                    .push(checkbox("Reverse statement signs",form.get("invert")=="true").on_toggle(|v|Message::FormField("invert",v.to_string())))
            }
            "Import statement" => {
                if let Some(Pending::Statement(rows))=&self.pending {
                    for row in rows.iter().take(300) {
                        content=content.push(text(format!("{} · {} · {} · {}",row.date,row.name,self.money(row.amount),
                            if row.matches.is_empty() && !row.repeated_in_file {label_for(ledger,&row.suggestion)} else {"Possible duplicate, skipped".into()})));
                    }
                }
                content
            }
            _=>content,
        };
        let (action, label) = match form.kind {
            "Encrypted backup" => (Message::Write("Encrypted backup"), "Download encrypted"),
            "Map statement" => (Message::Save, "Review statement"),
            "Import statement" => (Message::Save, "Import new rows"),
            "Restore backup" | "Merge backup" => (Message::Save, "Review backup"),
            _ => (Message::Save, "Save"),
        };
        content
            .push(
                row![
                    button(label).on_press(action),
                    button("Cancel").on_press(Message::Cancel)
                ]
                .spacing(12),
            )
            .into()
    }
}

fn record_name(row: &Value) -> String {
    if row.is_null() {
        "Removal".into()
    } else if let Some(name) = row["name"].as_str().or_else(|| row.as_str()) {
        name.into()
    } else if let Some(amount) = row["amount"].as_i64() {
        decimal(amount)
    } else {
        "Edited record".into()
    }
}
fn named_choices<T>(items: &[T], fields: impl Fn(&T) -> (&String, &String)) -> Vec<Choice> {
    items
        .iter()
        .map(|item| {
            let (id, name) = fields(item);
            Choice {
                value: id.clone(),
                label: name.clone(),
            }
        })
        .collect()
}
fn account_choices(ledger: &Ledger) -> Vec<Choice> {
    named_choices(&ledger.accounts, |a| (&a.id, &a.name))
}
fn category_choices(ledger: &Ledger) -> Vec<Choice> {
    ledger
        .categories
        .iter()
        .filter(|c| !c.archived)
        .map(|c| Choice {
            value: c.id.clone(),
            label: c.name.clone(),
        })
        .collect()
}
fn with_empty(mut options: Vec<Choice>, label: &str) -> Vec<Choice> {
    options.insert(
        0,
        Choice {
            value: String::new(),
            label: label.into(),
        },
    );
    options
}
fn field_ui<'a>(
    form: &'a Form,
    field: &'static str,
    caption: &'static str,
) -> Element<'a, Message> {
    column![
        text(caption).size(15),
        text_input(caption, form.get(field))
            .on_input(move |value| Message::FormField(field, value))
            .padding(8)
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}
fn password_ui<'a>(
    form: &'a Form,
    field: &'static str,
    caption: &'static str,
) -> Element<'a, Message> {
    column![
        text(caption).size(15),
        text_input(caption, form.get(field))
            .secure(true)
            .on_input(move |value| Message::FormField(field, value))
            .padding(8)
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}
fn select_ui<'a>(
    form: &Form,
    field: &'static str,
    caption: &'static str,
    values: Vec<Choice>,
) -> Element<'a, Message> {
    let selected = values
        .iter()
        .find(|choice| choice.value == form.get(field))
        .cloned();
    column![
        text(caption).size(15),
        pick_list(values, selected, move |choice| Message::FormField(
            field,
            choice.value
        ))
        .placeholder(caption)
        .width(Length::Fill)
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}
fn filter_choice<'a>(
    caption: &'static str,
    field: &'static str,
    values: Vec<Choice>,
    current: &str,
) -> Element<'a, Message> {
    let selected = values
        .iter()
        .find(|choice| choice.value == current)
        .cloned();
    column![
        text(caption).size(15),
        pick_list(values, selected, move |choice| Message::Filter(
            field,
            choice.value
        ))
        .width(Length::Fill)
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}
fn label_for(ledger: &Ledger, id: &str) -> String {
    ledger
        .categories
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.name.clone())
        .or_else(|| {
            ledger
                .accounts
                .iter()
                .find(|a| a.id == id)
                .map(|a| a.name.clone())
        })
        .or_else(|| {
            ledger
                .projects
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.name.clone())
        })
        .unwrap_or_else(|| {
            if id.is_empty() {
                "None".into()
            } else {
                id.into()
            }
        })
}
fn metric(label: &str, value: String) -> Element<'_, Message> {
    container(column![text(label).size(15), text(value).size(25)].spacing(6))
        .padding(14)
        .width(Length::Fill)
        .into()
}
async fn pick_file(kind: &str) -> Result<Option<String>> {
    let extension = if kind == "Statement" { "csv" } else { "json" };
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter(kind, &[extension])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let size = std::fs::metadata(file.path()).map_err(stringify)?.len();
    if size > 48 * 1024 * 1024 {
        return fail("This file exceeds the supported file size.");
    }
    std::fs::read_to_string(file.path())
        .map(Some)
        .map_err(stringify)
}

async fn save_file(extension: &str, bytes: Vec<u8>) -> Result<Option<PathBuf>> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_file_name(format!("mizan-report-{}.{extension}", today()))
        .save_file()
        .await
    else {
        return Ok(None);
    };
    let path = file.path().to_path_buf();
    std::fs::write(&path, bytes).map_err(stringify)?;
    Ok(Some(path))
}
