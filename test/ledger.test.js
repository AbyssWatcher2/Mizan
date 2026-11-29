import test from 'node:test';
import assert from 'node:assert/strict';
import { emptyLedger, demoLedger, validLedger, minor, accountBalance, cycleKey, inCycle, summarize, occurrenceDate, billOccurrences, addStarterCategories, upgradeLedger } from '../dist/model.js';

function ledgerWithAccounts() {
  const ledger = emptyLedger();
  ledger.accounts[0].opening = 250000;
  return ledger;
}
const entry = (id, fields) => ({id,name:id,date:'2026-11-23',type:'expense',amount:10000,account:'card',category:'travel',project:'',note:'',...fields});

test('a credit card payment moves balances without counting another expense', () => {
  const ledger = ledgerWithAccounts();
  ledger.transactions.push(entry('hotel',{amount:12500}),entry('payment',{type:'transfer',account:'cash',to:'card',amount:12500}));
  const totals = summarize(ledger,ledger.transactions);
  assert.equal(totals.expense,12500);
  assert.equal(totals.categories.travel,12500);
  assert.equal(accountBalance(ledger,ledger.accounts[0]),237500);
  assert.equal(accountBalance(ledger,ledger.accounts[1]),0);
  assert.equal(validLedger(ledger),true);
});

test('partial refunds on split purchases reduce the correct category in the refund cycle', () => {
  const ledger = ledgerWithAccounts();
  const purchase = entry('supplies',{amount:6500,category:'groceries',parts:[{category:'groceries',amount:4000},{category:'shopping',amount:2500}]});
  const first = entry('refund-1',{type:'refund',date:'2026-11-25',original:purchase.id,amount:3000});
  const second = entry('refund-2',{type:'refund',date:'2026-12-02',original:purchase.id,amount:1800});
  ledger.transactions.push(purchase,first,second);
  assert.equal(validLedger(ledger),true);
  assert.deepEqual({...summarize(ledger,[second]).categories},{groceries:-1000,shopping:-800});
  assert.equal(summarize(ledger,[purchase,first]).expense,3500);
  assert.equal(accountBalance(ledger,ledger.accounts[1]),-1700);
  second.amount = 4100;
  assert.equal(validLedger(ledger),false);
});

test('budget cycles honor a custom day across month and year boundaries', () => {
  assert.equal(cycleKey('2027-01-01',15),'2026-12');
  assert.equal(inCycle('2026-12-15','2026-12',15),true);
  assert.equal(inCycle('2027-01-14','2026-12',15),true);
  assert.equal(inCycle('2027-01-15','2026-12',15),false);
  assert.equal(minor('12,50'),1250);
  assert.ok(Number.isNaN(minor('1.201')));
});

test('a monthly bill clamps at month end and resumes its original day', () => {
  const ledger = ledgerWithAccounts();
  const bill = {id:'rent',name:'Rent',kind:'bill',amount:120000,start:'2028-01-31',interval:'monthly',category:'home',account:'cash'};
  ledger.bills.push(bill);
  assert.equal(occurrenceDate(bill,1),'2028-02-29');
  assert.equal(occurrenceDate(bill,2),'2028-03-31');
  const paid = entry('rent-feb',{date:'2028-03-01',account:'cash',category:'home',amount:120000,billId:'rent',due:'2028-02-29'});
  ledger.transactions.push(paid);
  assert.equal(billOccurrences(ledger,'2028-03-31').find(item => item.due === paid.due)?.entry,paid);
  assert.equal(validLedger(ledger),true);
  ledger.transactions.push({...paid,id:'duplicate'});
  assert.equal(validLedger(ledger),false);
});

test('backup validation keeps references intact and accepts a fresh or sample ledger', () => {
  const restored = JSON.parse(JSON.stringify(demoLedger()));
  assert.equal(validLedger(restored),true);
  assert.equal(validLedger(emptyLedger()),true);
  restored.transactions[0].account = 'missing';
  assert.equal(validLedger(restored),false);
  assert.equal(validLedger({version:1}),false);
});

test('older ledgers gain the starter categories and keep archived and custom categories', () => {
  const ledger = emptyLedger();
  delete ledger.categoryCatalog;
  ledger.categories = [
    {id:'custom-health',name:' Health & Pharmacy ',icon:'grid',type:'expense',color:1,archived:true},
    {id:'bonus',name:'Extra pay',icon:'wallet',type:'income',color:0,archived:false},
    ...ledger.categories.filter(category => ['home','travel'].includes(category.id)),
  ];
  ledger.transactions.push(entry('hotel',{account:'cash'}));
  assert.equal(validLedger(ledger),true);
  const updated = addStarterCategories(ledger);
  assert.equal(validLedger(updated),true);
  assert.deepEqual(updated.transactions,ledger.transactions);
  assert.deepEqual(updated.categories.slice(0,ledger.categories.length),ledger.categories);
  assert.equal(updated.categories.some(category => category.id === 'health'),false);
  assert.equal(updated.categories.filter(category => category.id === 'bonus').length,1);
  assert.ok(updated.categories.some(category => category.id === 'education'));
  assert.equal(addStarterCategories(updated),updated);
});

test('entry type controls reports when income and expenses share a category', () => {
  const ledger = emptyLedger();
  ledger.transactions.push(entry('business-payment',{account:'cash',category:'business-income'}));
  ledger.transactions.push(entry('business-earnings',{account:'cash',category:'business-income',type:'income',amount:15000}));
  ledger.bills.push({id:'business-bill',name:'Business bill',kind:'bill',amount:1000,start:'2026-11-23',interval:'monthly',category:'business-income',account:'cash'});
  ledger.budgets.push({id:'business-limit',category:'business-income',amount:20000});
  assert.equal(validLedger(ledger),true);
  const totals = summarize(ledger,ledger.transactions);
  assert.equal(totals.categories['business-income'],10000);
  assert.equal(totals.sources['business-income'],15000);
});

test('the starter card is added once and preserves existing cash entries', () => {
  const ledger = emptyLedger();
  assert.deepEqual(ledger.accounts.map(account => account.type),['cash','card']);
  const oldLedger = {...ledger,accounts:ledger.accounts.slice(0,1)};
  delete oldLedger.accountCatalog;
  oldLedger.accounts[0].opening = 250000;
  oldLedger.transactions.push(entry('legacy-cash',{account:'cash'}));
  const upgraded = upgradeLedger(oldLedger);
  assert.equal(validLedger(upgraded),true);
  assert.equal(accountBalance(upgraded,upgraded.accounts[0]),240000);
  assert.equal(accountBalance(upgraded,upgraded.accounts[1]),0);
  assert.equal(upgradeLedger(upgraded),upgraded);
  const cardRemoved = {...upgraded,accounts:upgraded.accounts.slice(0,1)};
  assert.equal(upgradeLedger(cardRemoved).accounts.length,1);
  const customCard = {id:'custom-card',name:'My card',type:'card',opening:-1000};
  const configured = {...oldLedger,accounts:[...oldLedger.accounts,customCard]};
  assert.deepEqual(upgradeLedger(configured).accounts,configured.accounts);
});
