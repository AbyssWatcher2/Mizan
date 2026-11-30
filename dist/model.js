export const palette = ['#3d7b6e', '#db9a65', '#84a4bb', '#b38ca0', '#a4a777', '#ca7d70', '#797da7', '#688d9d'];
export const currencies = ['USD', 'EUR', 'GBP', 'CAD', 'AUD', 'CHF', 'AED', 'SAR', 'INR', 'MAD', 'EGP', 'ZAR', 'BRL', 'MXN', 'NZD', 'SGD', 'PHP', 'PLN', 'SEK', 'NOK', 'DKK'];
export const accountTypes = { cash: 'Cash', checking: 'Checking', savings: 'Savings', card: 'Credit card', loan: 'Loan' };
export const intervals = { weekly: 'Weekly', biweekly: 'Every two weeks', monthly: 'Monthly', quarterly: 'Quarterly', yearly: 'Yearly' };
export const uid = () => globalThis.crypto?.randomUUID?.() ?? `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`;
const pad = value => String(value).padStart(2, '0');
export const iso = date => `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
export const asDate = value => new Date(`${value}T12:00:00`);
export const today = () => iso(new Date());
export const monthKey = (value = today()) => value.slice(0, 7);
export function addDays(value, days) {
  const date = asDate(value);
  date.setDate(date.getDate() + days);
  return iso(date);
}
export function moveMonth(key, steps) {
  const [year, month] = key.split('-').map(Number);
  return monthKey(iso(new Date(year, month - 1 + steps, 1, 12)));
}
export function cycleKey(value, startDay) {
  return Number(value.slice(8)) < startDay ? moveMonth(monthKey(value), -1) : monthKey(value);
}
export function inCycle(value, key, startDay) {
  return value >= `${key}-${pad(startDay)}` && value < `${moveMonth(key, 1)}-${pad(startDay)}`;
}
export function minor(value) {
  const normalized = String(value).trim().replace(',', '.');
  if (!/^-?(?:\d+(?:\.\d{0,2})?|\.\d{1,2})$/.test(normalized)) return NaN;
  const amount = Math.round(Number(normalized) * 100);
  return Math.abs(amount) <= 99999999999 ? amount : NaN;
}

export const entryCurrencyOptions = base => [...new Set([base, 'EGP', 'USD'])];
export const enteredAmount = entry => entry.foreign?.amount ?? entry.amount;
export function exchangeRate(value) {
  const normalized = String(value).trim().replace(',', '.');
  if (!/^(?:\d+(?:\.\d{0,8})?|\.\d{1,8})$/.test(normalized)) return NaN;
  const rate = Number(normalized);
  return rate > 0 && rate <= 1000000 ? rate : NaN;
}
export function convertAmount(amount, rate) {
  const units = BigInt(Math.round(rate * 1e8));
  return Number((BigInt(amount) * units + 50000000n) / 100000000n);
}
export function hasLedgerAmounts(ledger) {
  return [ledger.transactions, ledger.bills, ledger.budgets, ledger.goals, ledger.favorites].some(list => list.length)
    || ledger.accounts.some(account => account.opening !== 0) || ledger.projects.some(project => project.budget !== 0);
}

const originalCategories = [
  ['home', 'Housing', 'house'], ['groceries', 'Groceries', 'basket'], ['food', 'Food & drink', 'coffee'],
  ['transport', 'Transport', 'train'], ['shopping', 'Shopping', 'bag'], ['bills', 'Bills & utilities', 'bolt'],
  ['leisure', 'Leisure', 'ticket'], ['travel', 'Travel', 'plane'], ['other', 'Other', 'grid'],
  ['salary', 'Salary', 'wallet', 'income'], ['freelance', 'Freelance', 'briefcase', 'income'],
  ['other-income', 'Other income', 'grid', 'income'],
];
const addedCategories = [
  ['health', 'Health & pharmacy', 'plus'],
  ['personal-care', 'Personal care', 'bag'],
  ['household', 'Household supplies', 'house'],
  ['fuel-car', 'Fuel & car', 'train'],
  ['phone-internet', 'Phone & internet', 'bolt'],
  ['subscriptions', 'Subscriptions', 'clock'],
  ['education', 'Education', 'briefcase'],
  ['work-expenses', 'Work expenses', 'briefcase'],
  ['family', 'Family & childcare', 'house'],
  ['pets', 'Pets', 'grid'],
  ['insurance', 'Insurance', 'lock'],
  ['gifts', 'Gifts', 'bag'],
  ['donations', 'Donations', 'wallet'],
  ['taxes-fees', 'Taxes & fees', 'card'],
  ['bonus', 'Bonus', 'wallet', 'income'],
  ['business-income', 'Business income', 'briefcase', 'income'],
  ['rental-income', 'Rental income', 'house', 'income'],
  ['investment-income', 'Interest & dividends', 'insights', 'income'],
  ['pension-benefits', 'Pension & benefits', 'wallet', 'income'],
  ['gifts-received', 'Gifts received', 'bag', 'income'],
];
const starterCategory = ([id, name, icon, type = 'expense'], index) => ({
  id, name, icon, type, color: index % palette.length, archived: false,
});
const categoryNameKey = ({type, name}) => `${type}:${name.normalize('NFKC').trim().replace(/\s+/g,' ').toLowerCase()}`;

export function addStarterCategories(ledger) {
  if (ledger.categoryCatalog === 1) return ledger;
  const ids = new Set(ledger.categories.map(category => category.id));
  const names = new Set(ledger.categories.map(categoryNameKey));
  const additions = addedCategories.map((row,index) => starterCategory(row,index + originalCategories.length))
    .filter(category => !ids.has(category.id) && !names.has(categoryNameKey(category)));
  return {...ledger, categoryCatalog:1, categories:[...ledger.categories,...additions]};
}

export function upgradeLedger(ledger) {
  const updated = addStarterCategories(ledger);
  if (updated.accountCatalog === 1) return updated;
  const accounts = updated.accounts;
  const starterCashOnly = accounts.length === 1 && accounts[0].id === 'cash' && accounts[0].type === 'cash';
  return {
    ...updated,
    accountCatalog: 1,
    accounts: starterCashOnly ? [...accounts, {id:'card', name:'Credit card', type:'card', opening:0}] : accounts,
  };
}

export function emptyLedger() {
  return upgradeLedger({
    version: 1,
    settings: { currency: 'EGP', dateStyle: 'short', theme: 'system', startDay: 1, hide: false },
    accounts: [{ id: 'cash', name: 'Cash', type: 'cash', opening: 0 }],
    categories: originalCategories.map(starterCategory),
    transactions: [], bills: [], budgets: [], goals: [], projects: [], favorites: [], notes: {},
  });
}

export function demoLedger() {
  const ledger = emptyLedger();
  const current = today();
  const month = monthKey(current);
  const day = Number(current.slice(8));
  const date = offset => `${month}-${pad(Math.max(1, day - offset))}`;
  ledger.accounts = [
    { id:'checking', name:'Everyday checking', type:'checking', opening: 192682 },
    { id:'credit', name:'Credit card', type:'card', opening: 0 },
    { id:'savings', name:'Savings', type:'savings', opening: 360000 },
  ];
  const rows = [
    [0, 'Sunday market', 6840, 'groceries', 'checking'], [1, 'Corner coffee', 1250, 'food', 'credit'],
    [2, 'Metro pass', 4200, 'transport', 'checking'], [3, 'Studio invoice', 48000, 'freelance', 'checking'],
    [4, 'Bookshop', 3450, 'shopping', 'credit'], [5, 'Dinner at Lupa', 8600, 'food', 'credit'],
    [6, 'Weekly groceries', 10655, 'groceries', 'checking'], [7, 'Internet', 6500, 'bills', 'checking'],
    [8, 'Train to the coast', 6200, 'transport', 'credit'], [9, 'Household supplies', 5180, 'shopping', 'checking'],
    [12, 'City cinema', 2800, 'leisure', 'credit'], [15, 'Monthly rent', 124000, 'home', 'checking'],
    [20, 'Paycheck', 372000, 'salary', 'checking'],
  ];
  ledger.transactions = rows.map(([offset, name, amount, category, account], index) => ({
    id: `demo-${index}`, name, type: ['salary', 'freelance'].includes(category) ? 'income' : 'expense', amount,
    category, account, date: date(offset), note:'', project: index === 8 ? 'coast' : '',
  }));
  ledger.bills = [
    {id:'rent', name:'Apartment rent', kind:'bill', amount:124000, start:addDays(current, 3), interval:'monthly', category:'home', account:'checking'},
    {id:'music', name:'Music subscription', kind:'subscription', amount:1099, start:addDays(current, 6), interval:'monthly', category:'leisure', account:'credit'},
    {id:'paycheck', name:'Paycheck', kind:'paycheck', amount:372000, start:addDays(current, 8), interval:'monthly', category:'salary', account:'checking'},
  ];
  ledger.budgets = [{id:'overall', category:'', amount:240000}, {id:'groceries-budget', category:'groceries', amount:32000}, {id:'food-budget', category:'food', amount:18000}];
  ledger.goals = [{id:'buffer', name:'Emergency fund', target:600000, date:addDays(current, 183), contributions:[{id:'starter', amount:360000, date:date(10)}]}];
  ledger.projects = [{id:'coast', name:'Weekend on the coast', budget:50000, note:''}];
  return ledger;
}

export function accountBalance(ledger, account) {
  return ledger.transactions.reduce((balance, entry) => {
    if (entry.type === 'transfer') {
      return balance + (entry.to === account.id ? entry.amount : 0) - (entry.account === account.id ? entry.amount : 0);
    }
    if (entry.account !== account.id) return balance;
    return balance + (entry.type === 'expense' ? -entry.amount : entry.amount);
  }, account.opening);
}

export const categoryParts = entry => entry.parts || [{ category: entry.category, amount: entry.amount }];
const byDate = (a, b) => a.date.localeCompare(b.date) || a.id.localeCompare(b.id);
export function summarize(ledger, entries) {
  const totals = { income: 0, expense: 0, categories: Object.create(null), sources: Object.create(null) };
  const selected = new Set(entries.map(entry => entry.id));
  const addCategory = (key, amount) => { totals.categories[key] = (totals.categories[key] || 0) + amount; };
  const refunds = new Map();
  for (const entry of ledger.transactions) {
    if (entry.type !== 'refund') continue;
    if (!refunds.has(entry.original)) refunds.set(entry.original, []);
    refunds.get(entry.original).push(entry);
  }
  for (const original of ledger.transactions) {
    if (original.type !== 'expense') continue;
    const parts = categoryParts(original);
    if (selected.has(original.id)) {
      totals.expense += original.amount;
      for (const part of parts) addCategory(part.category, part.amount);
    }
    let refunded = 0;
    const linked = refunds.get(original.id) || [];
    for (const refund of [...linked].sort(byDate)) {
      if (selected.has(refund.id)) {
        totals.expense -= refund.amount;
        // Allocate each refund over the remaining split balances in order.
        // This keeps every category within its original expense total.
        let start = 0;
        for (const part of parts) {
          const end = start + part.amount;
          const portion = Math.max(0, Math.min(end, refunded + refund.amount) - Math.max(start, refunded));
          if (portion) addCategory(part.category, -portion);
          start = end;
        }
      }
      refunded += refund.amount;
    }
  }
  for (const entry of entries) {
    if (entry.type !== 'income') continue;
    totals.income += entry.amount;
    totals.sources[entry.category] = (totals.sources[entry.category] || 0) + entry.amount;
  }
  return { ...totals, net: totals.income - totals.expense };
}

export function occurrenceDate(bill, index) {
  const freq = bill.interval;
  if (freq === 'weekly' || freq === 'biweekly') return addDays(bill.start, index * (freq === 'weekly' ? 7 : 14));
  const key = moveMonth(monthKey(bill.start), index * ({ monthly: 1, quarterly: 3, yearly: 12 }[freq]));
  const [year, month] = key.split('-').map(Number);
  const lastDay = new Date(year, month, 0).getDate();
  return `${key}-${pad(Math.min(Number(bill.start.slice(8)), lastDay))}`;
}

export function billOccurrences(ledger, through = addDays(today(), 31)) {
  const posted = new Map(ledger.transactions.filter(entry => entry.billId).map(entry => [JSON.stringify([entry.billId, entry.due]), entry]));
  const result = [];
  for (const bill of ledger.bills) {
    const start = asDate(bill.start);
    const end = asDate(through);
    const elapsedDays = (end - start) / 86400000;
    const elapsedMonths = (end.getFullYear() - start.getFullYear()) * 12 + end.getMonth() - start.getMonth();
    const units = bill.interval === 'weekly' ? elapsedDays / 7 : bill.interval === 'biweekly' ? elapsedDays / 14 : elapsedMonths / ({ monthly: 1, quarterly: 3, yearly: 12 }[bill.interval]);
    for (let index = Math.max(0, Math.floor(units) - 100); index <= Math.ceil(units) + 1; index++) {
      const due = occurrenceDate(bill, index);
      if (due > through) break;
      result.push({ bill, due, entry: posted.get(JSON.stringify([bill.id, due])) });
    }
  }
  return result.sort((a, b) => a.due.localeCompare(b.due));
}

const idString = value => typeof value === 'string' && value.length > 0 && value.length <= 120;
const nameString = value => typeof value === 'string' && value.trim().length > 0 && value.length <= 100;
const optionalText = value => typeof value === 'string' && value.length <= 2000;
const amountValid = value => Number.isSafeInteger(value) && Math.abs(value) <= 99999999999;
const positive = value => amountValid(value) && value > 0;
const dateValid = value => typeof value === 'string' && /^[1-9]\d{3}-\d\d-\d\d$/.test(value) && Number.isFinite(+asDate(value)) && iso(asDate(value)) === value;
const isRecord = value => value !== null && typeof value === 'object' && !Array.isArray(value);
const itemsValid = (items, predicate) => Array.isArray(items) && new Set(items.map(item => item?.id)).size === items.length
  && items.every(item => isRecord(item) && idString(item.id) && predicate(item));

export function validLedger(data) {
  if (!isRecord(data) || ![1,2].includes(data.version)
    || (data.categoryCatalog !== undefined && data.categoryCatalog !== 1)
    || (data.accountCatalog !== undefined && data.accountCatalog !== 1)) return false;
  const { settings, accounts, categories, transactions, bills, budgets, goals, projects, notes, favorites } = data;
  if (!isRecord(settings) || !currencies.includes(settings.currency) || !['short','long','iso'].includes(settings.dateStyle)
    || !['system','light','dark'].includes(settings.theme) || typeof settings.hide !== 'boolean'
    || !Number.isInteger(settings.startDay) || settings.startDay < 1 || settings.startDay > 28) return false;
  if (!itemsValid(accounts, a => nameString(a.name) && typeof a.type === 'string' && Object.hasOwn(accountTypes, a.type) && amountValid(a.opening)) || !accounts.length) return false;
  if (!itemsValid(categories, c => nameString(c.name) && idString(c.icon) && ['expense','income'].includes(c.type) && typeof c.archived === 'boolean' && Number.isInteger(c.color) && c.color >= 0 && c.color < palette.length)) return false;
  const accountIds = new Set(accounts.map(account => account.id));
  const categoryIds = new Set(categories.map(category => category.id));
  if (!itemsValid(projects, p => nameString(p.name) && amountValid(p.budget) && p.budget >= 0 && optionalText(p.note))) return false;
  const projectIds = new Set(projects.map(project => project.id));
  const validForeign = entry => {
    const foreign = entry.foreign;
    if (foreign === undefined) return true;
    if (!isRecord(foreign) || !entryCurrencyOptions(settings.currency).slice(1).includes(foreign.currency)
      || !positive(foreign.amount) || typeof foreign.rate !== 'number' || !Number.isFinite(exchangeRate(foreign.rate.toFixed(8)))
      || foreign.rate !== Number(foreign.rate.toFixed(8))) return false;
    if (entry.type !== 'refund' && convertAmount(foreign.amount, foreign.rate) !== entry.amount) return false;
    if (!entry.parts) return foreign.parts === undefined;
    if (!Array.isArray(foreign.parts) || foreign.parts.length !== entry.parts.length || !foreign.parts.every(positive)) return false;
    let total = 0;
    return foreign.parts.every((amount,index) => {
      const previous = convertAmount(total,foreign.rate);
      total += amount;
      return entry.parts[index].amount === convertAmount(total,foreign.rate) - previous;
    }) && total === foreign.amount;
  };
  const validDraft = t => nameString(t.name) && positive(t.amount) && accountIds.has(t.account) && dateValid(t.date)
    && optionalText(t.note) && (t.project === '' || projectIds.has(t.project))
    && (t.created === undefined || (Number.isSafeInteger(t.created) && t.created >= 0))
    && (t.billId === undefined ? t.due === undefined : idString(t.billId) && dateValid(t.due))
    && (t.type === 'transfer' ? accountIds.has(t.to) && t.to !== t.account : t.to === undefined)
    && (t.type === 'refund' ? idString(t.original) : t.original === undefined)
    && (t.type === 'expense' || t.type === 'income' ? categoryIds.has(t.category)
      : ['transfer','refund'].includes(t.type) && (t.category === undefined || categoryIds.has(t.category)))
    && (t.parts === undefined || (t.type === 'expense' && Array.isArray(t.parts) && t.parts.length >= 2
      && t.parts.every(part => isRecord(part) && positive(part.amount) && categoryIds.has(part.category))
      && t.parts.reduce((sum,part) => sum + part.amount,0) === t.amount));
  if (!itemsValid(transactions, t => validDraft(t) && validForeign(t)) || !itemsValid(favorites, t => validDraft(t) && validForeign(t) && ['expense','income','transfer'].includes(t.type))) return false;
  const postings = transactions.filter(t => t.billId).map(t => JSON.stringify([t.billId,t.due]));
  if (new Set(postings).size !== postings.length) return false;
  const originalTotals = new Map(transactions.filter(t => t.type === 'expense').map(t => [t.id, t]));
  const refundTotals = new Map();
  const nativeRefundTotals = new Map();
  for (const refund of transactions.filter(t => t.type === 'refund')) {
    const original = originalTotals.get(refund.original);
    const sum = (refundTotals.get(refund.original) || 0) + refund.amount;
    const nativeSum = (nativeRefundTotals.get(refund.original) || 0) + enteredAmount(refund);
    if (!original || refund.date < original.date || sum > original.amount || nativeSum > enteredAmount(original)
      || refund.foreign?.currency !== original.foreign?.currency || refund.foreign?.rate !== original.foreign?.rate
      || ((nativeSum === enteredAmount(original)) !== (sum === original.amount))) return false;
    refundTotals.set(refund.original, sum);
    nativeRefundTotals.set(refund.original, nativeSum);
  }
  return itemsValid(bills, b => nameString(b.name) && ['bill','subscription','paycheck'].includes(b.kind) && positive(b.amount)
    && dateValid(b.start) && typeof b.interval === 'string' && Object.hasOwn(intervals,b.interval) && accountIds.has(b.account) && categoryIds.has(b.category))
    && itemsValid(budgets, b => (b.category === '' || categoryIds.has(b.category)) && positive(b.amount))
    && new Set(budgets.map(b => b.category)).size === budgets.length
    && itemsValid(goals, g => nameString(g.name) && positive(g.target) && (g.date === '' || dateValid(g.date))
      && itemsValid(g.contributions,c => amountValid(c.amount) && c.amount !== 0 && dateValid(c.date)))
    && isRecord(notes)
    && Object.entries(notes).every(([key, note]) => /^[1-9]\d{3}-(?:0[1-9]|1[0-2])$/.test(key) && optionalText(note));
}
