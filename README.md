# Mizan

**[Open Mizan on GitHub Pages](https://abysswatcher2.github.io/Mizan/)**

Mizan is a local-first personal finance web app. Log expenses and income by hand, track your account balances, and see what you have left in your budget. Your ledger stays in your browser on your device.

## Get started

1. Open the app and explore the sample ledger.
2. Choose **Open my ledger** to start your own, then tap **+** or **New entry** to log a transaction.
3. Use **Settings → Data & backups** to save a copy of your ledger.

![Mizan’s desktop overview showing net cash flow, spending by category, and account balances](docs/screenshots/overview-source-sans.png)

## What you can track

- **Activity.** Log income, expenses, and transfers. Search the ledger, split purchases across categories, link refunds, and save favorite entries.
- **Accounts.** Track cash, checking, savings, and credit cards. Transfers and credit card payments move balances without adding expenses.
- **Plan.** Track bills, subscriptions, and expected paychecks. Confirm when money moves. Set budgets and savings goals, and tag entries to trips or projects.
- **Insights.** Compare periods, see spending by category and income by source, and keep a monthly review note.

Use any active category in an income or expense entry, a recurring item, or a budget. Manage the list in **Settings → Categories**.

## Mobile and budgeting

<p>
  <img src="docs/screenshots/mobile-overview-source-sans.png" width="290" alt="Mizan overview on a phone">
  <img src="docs/screenshots/mobile-entry-source-sans.png" width="290" alt="Amount-first expense entry on a phone">
</p>

![Mizan's budget screen showing remaining spending limits for the overall budget and individual categories](docs/screenshots/budgets-source-sans.png)

All four screenshots show the sample ledger.

## Run locally

From the project directory, serve the static files with Python 3.

```sh
python3 -m http.server 4173 --directory dist --bind 127.0.0.1
```

Open [http://localhost:4173](http://localhost:4173).

## Home-screen installation and offline use

Open the live app online once so it can prepare for offline use. Mizan checks for updates when you open it, return to it, or reconnect to the internet. It reloads automatically when an update is ready and you’ve finished editing. **Settings → App updates → Check for updates** also runs a manual check.

- **iPhone (Safari)** — Tap **Share → Add to Home Screen**.
- **Android (Chrome)** — From the menu, choose **Install app** or **Add to Home screen**.

## Data and backups

Your personal ledger is stored in the current browser on the current device. Mizan runs without sign-in, bank connections, or external assets. Use **Settings → Data & backups** to export a CSV, download a complete JSON backup, or restore your ledger on another device. Keep backup files outside any public repository.

## How amounts are counted

- A credit card purchase increases the amount owed. A transfer to the card records the payment.
- Refunds reduce spending in the period when they’re received. Refunds on split purchases apply to the original categories in entry order.
- Recurring items appear as upcoming or overdue until you confirm them. Confirming records one transaction.
- Savings contributions track earmarked money. Record an account transfer separately when moving it.
- New ledgers use EGP. Choose EGP or USD on an entry. For an entry in a different currency, enter the exchange rate to record its value in the ledger currency. Activity and CSV export include the original and converted amounts. Existing ledgers retain their currency and amounts.

## Development

Mizan is plain HTML, CSS, and JavaScript. It uses [Source Sans 3](dist/fonts/source-sans-3-OFL.txt), bundled with the app so the same typography is available offline. The Pages workflow checks the app and deploys `dist/` when app files change on `main`. It requires **GitHub Actions** as the source under **Settings → Pages → Build and deployment**. Each deployment uses the commit SHA to version its app files and offline cache.

Use Node.js to run the checks.

```sh
npm run build
npm test
```
