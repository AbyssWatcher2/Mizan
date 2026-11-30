# Mizan

**[Open Mizan on GitHub Pages](https://abysswatcher2.github.io/Mizan/)**

Mizan is a local-first personal finance web app. Log expenses and income by hand, track your account balances, and see what you have left in your budget. Your ledger stays in your browser on your device.

## Windows and web for v1.0

Mizan’s native desktop app uses Rust, Iced, and SQLite. The PWA uses the same financial engine through WebAssembly and saves your ledger in IndexedDB. Both apps run locally and support the same encrypted ledger backups.

- **Windows** — Install with `Mizan-Setup.exe` from [GitHub Releases](https://github.com/AbyssWatcher2/Mizan/releases). Windows stores the ledger separately in `%LOCALAPPDATA%\Mizan`, so installer upgrades keep the database.
- **Web and phones** — Open Mizan on GitHub Pages. Existing browser ledgers migrate into the new store and retain their original recovery data.
- **Move between devices** — Use a complete backup to replace a ledger, or **Merge backup** to review additions and choose which version to keep for conflicting records.

## Get started

1. Open the app and explore the sample ledger.
2. Choose **Open my ledger** to start your own, then tap **+** or **New entry** to log a transaction.
3. Use **Settings → Data & backups** to save a copy of your ledger.

![Mizan’s desktop overview showing net cash flow, spending by category, and account balances](docs/screenshots/desktop-overview-egp.png)

## What you can track

- **Activity.** Log income, expenses, and transfers. Search the ledger, split purchases across categories, link refunds, and save favorite entries.
- **Accounts.** Start with Cash and Credit card, or add accounts from the Accounts screen. Transfers and credit card payments move balances without adding expenses.
- **Plan.** Track bills, subscriptions, and expected paychecks. Confirm when money moves. Set budgets and savings goals, and tag entries to trips or projects.
- **Insights.** Compare periods, see spending by category and income by source, and keep a monthly review note.

## Categories and currencies

Mizan includes 32 starter categories, from Health & pharmacy and Education to Rental income. All active categories appear in the pickers for entries, split expenses, recurring items, and budgets. Add, rename, reorder, or archive categories in **Settings → Categories**.

New ledgers use **EGP**. Choose **EGP** or **USD** when logging an entry. For a USD entry in an EGP ledger, enter the exchange rate to include it in your EGP balances and reports. Activity and CSV export keep both amounts. Existing ledgers retain their currency and amounts.

## Screenshots

<p>
  <img src="docs/screenshots/mobile-overview-egp.png" width="290" alt="Mizan overview on a phone">
  <img src="docs/screenshots/mobile-usd-entry.png" width="290" alt="Dark-mode USD expense entry with the EGP exchange rate and Education category">
</p>

![Mizan's budget screen showing remaining spending limits for the overall budget and individual categories](docs/screenshots/desktop-budgets-egp.png)

Screenshots show the sample ledger. The USD entry uses an illustrative exchange rate.

## Reports and planning

Use **Reports** to filter dashboards by date, account, category, and project. Drill into a chart or pivot result to see the matching entries. Save a report with your own tiles and filters, or export the current selection as CSV.

Use **Planning workspace** to record asset values and debt payments, reconcile statements, and compare a what-if scenario with the 90-day cash forecast. Saved month-close snapshots export to PDF and Excel. CSV statement import previews potential duplicates and applies category suggestions from your rules.

## Run locally

Install the pinned Rust toolchain, the WebAssembly target, and the matching Wasm bindings tool. Then build the browser engine and serve the static files with Python 3.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version 0.2.130
./scripts/build-web.sh
python3 -m http.server 4173 --directory dist --bind 127.0.0.1
```

Open [http://localhost:4173](http://localhost:4173).

## Home-screen installation and offline use

Open the live app online once so it can prepare for offline use. Mizan checks for updates when you open it, return to it, or reconnect to the internet. It reloads automatically when an update is ready and you’ve finished editing. **Settings → App updates → Check for updates** also runs a manual check.

- **iPhone (Safari)** — Tap **Share → Add to Home Screen**.
- **Android (Chrome)** — From the menu, choose **Install app** or **Add to Home screen**.

## Data and backups

Your personal ledger is stored in the current browser on the current device. Mizan runs without sign-in, bank connections, or external assets. Use **Settings → Data & backups** to export a CSV, download a password-encrypted or unencrypted JSON backup, or restore your ledger on another device. Keep the backup password separately. Anyone with an unencrypted backup or CSV can read it. Ledger data on the current device is stored in the browser as plaintext.

## How amounts are counted

- Choose **Credit card** in the Account field when recording a card purchase. It increases the amount owed. To record a payment, open **Accounts → Credit card → Pay card** and choose the account the money came from.
- Refunds reduce spending in the period when they’re received. Refunds on split purchases apply to the original categories in entry order.
- Recurring items appear as upcoming or overdue until you confirm them. Confirming records one transaction.
- Savings contributions track earmarked money. Record an account transfer separately when moving it.

## Development

Run these checks from the repository root.

```sh
cargo test --locked --workspace
npm run build
npm test
```

Run the native desktop app with `cargo run --locked -p mizan`. On Windows, build the release binary with `cargo build --release --locked -p mizan` and run NSIS against `packaging/installer.nsi` from the packaging directory.

GitHub Actions builds the Windows installer and checks installation and upgrade using a test ledger. The Pages workflow builds the shared WebAssembly engine, runs the tests, and publishes the static assets. Each deployment uses its commit SHA to version the offline cache.
