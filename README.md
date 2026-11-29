# Mizan

**[Open Mizan on GitHub Pages](https://abysswatcher2.github.io/Mizan/)**

Mizan is a local-first personal finance web app. Log expenses and income by hand, track your account balances, and see what you have left in your budget. Your ledger stays in your browser on your device.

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

Your personal ledger is stored in the current browser on the current device. Mizan runs without sign-in, bank connections, or external assets. Use **Settings → Data & backups** to export a CSV, download a password-encrypted or unencrypted JSON backup, or restore your ledger on another device. Keep the backup password separately. Anyone with an unencrypted backup or CSV can read it. Ledger data on the current device is stored in the browser as plaintext.

## How amounts are counted

- Choose **Credit card** in the Account field when recording a card purchase. It increases the amount owed. To record a payment, open **Accounts → Credit card → Pay card** and choose the account the money came from.
- Refunds reduce spending in the period when they’re received. Refunds on split purchases apply to the original categories in entry order.
- Recurring items appear as upcoming or overdue until you confirm them. Confirming records one transaction.
- Savings contributions track earmarked money. Record an account transfer separately when moving it.

## Development

Mizan is plain HTML, CSS, and JavaScript. It uses [Source Sans 3](dist/fonts/source-sans-3-OFL.txt), bundled with the app so the same typography is available offline. The Pages workflow checks the app and deploys `dist/` when app files change on `main`. It requires **GitHub Actions** as the source under **Settings → Pages → Build and deployment**. Each deployment uses the commit SHA to version its app files and offline cache.

Use Node.js to run the checks.

```sh
npm run build
npm test
```
