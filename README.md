# Mizan

[Open the live web app](https://abysswatcher2.github.io/Mizan/)

Mizan is a local-first personal ledger for tracking expenses, income, and what you’re saving for. Log money by hand and see how each entry affects your accounts, budgets, and plans.

![Mizan’s desktop overview showing net cash flow, spending by category, and account balances](docs/overview.png)

## What you can track

- **Activity.** Log income, expenses, and transfers. Search the ledger, split purchases across categories, link refunds, and save favorite entries.
- **Accounts.** Track cash, checking, savings, and credit cards. Transfers and credit card payments move balances without adding expenses.
- **Plan.** Track bills, subscriptions, and expected paychecks. Confirm when money moves. Set budgets and savings goals, and tag entries to trips or projects.
- **Insights.** Compare periods, see spending by category and income by source, and keep a monthly review note.

## Mobile and budgeting

<p>
  <img src="docs/mobile-overview.png" width="290" alt="Mizan overview on a phone">
  <img src="docs/mobile-entry.png" width="290" alt="Amount-first expense entry on a phone">
</p>

![Mizan's budget screen showing remaining spending limits for the overall budget and individual categories](docs/budgets.png)

Screenshots show Mizan’s sample ledger. Choose **Open my ledger** to start your own.

## Run locally

From the project directory, serve the static files with Python 3.

```sh
python3 -m http.server 4173 --directory dist --bind 127.0.0.1
```

Open [http://localhost:4173](http://localhost:4173).

## Home-screen installation and offline use

To install on a phone, open the live web app over HTTPS. In iPhone Safari, choose **Share → Add to Home Screen**. In Android Chrome, choose **Install app** or **Add to Home screen**. Open the app online once to prepare offline access.

GitHub Pages serves the root of the `gh-pages` branch. Update that branch with the contents of `dist/` when publishing a new version. Update the cache version in `dist/sw.js` when changing the app shell.

## Data and backups

Your personal ledger is stored in the current browser on the current device. Mizan runs without sign-in, bank connections, or external assets. Use **Settings → Data & backups** to export a CSV, download a complete JSON backup, or restore your ledger on another device. Keep backup files outside any public repository.

## How amounts are counted

- A credit card purchase increases the amount owed. A transfer to the card records the payment.
- Refunds reduce spending in the period when they’re received. Refunds on split purchases apply to the original categories in entry order.
- Recurring items appear as upcoming or overdue until you confirm them. Confirming records one transaction.
- Savings contributions track earmarked money. Record an account transfer separately when moving it.
- Currency is a ledger-wide display setting. It preserves the amounts already recorded.

## Development

Mizan is plain HTML, CSS, and JavaScript. Use Node.js to run the checks.

```sh
npm run build
npm test
```
