import test from 'node:test';
import assert from 'node:assert/strict';

test('the app renders navigation and posts entries into persistent local storage', async () => {
  const handlers = {};
  const storage = new Map();
  const root = {innerHTML:''};
  const dialog = {
    innerHTML:'', open:false, dataset:{},
    showModal() { this.open = true; },
    close() { this.open = false; },
    querySelector() { return null; },
    addEventListener() {},
  };
  const toast = {textContent:''};
  Object.assign(globalThis,{
    document:{
      documentElement:{dataset:{}},
      querySelector: selector => ({'#app':root,'#dialog':dialog,'#toast':toast}[selector]),
      addEventListener: (name,handler) => { handlers[name] = handler; },
    },
    localStorage:{getItem:key => storage.get(key) ?? null,setItem:(key,value) => storage.set(key,value)},
    location:{hash:''},
    history:{replaceState(_state,_title,url) { location.hash = url; }},
    window:{scrollTo() {},addEventListener() {}},
  });
  const originalFormData = globalThis.FormData;
  globalThis.FormData = class {
    constructor(form) { this.fields = form.fields; }
    get(key) { return this.fields[key] ?? null; }
    getAll(key) { return this.fields[key] || []; }
  };
  try {
    await import('../dist/app.js');
    const click = (action,dataset = {}) => handlers.click({target:{closest:() => ({dataset:{action,...dataset}})}});
    const submit = fields => handlers.submit({target:{id:'dialog-form',fields},preventDefault() {}});
    assert.match(root.innerHTML,/Sample ledger/);
    assert.match(root.innerHTML,/Sunday market/);
    click('personal');
    assert.doesNotMatch(root.innerHTML,/Sunday market/);
    click('new-entry');
    assert.match(dialog.innerHTML,/Save entry/);
    assert.match(dialog.innerHTML,/<option value="card"[^>]*>Credit card<\/option>/);
    assert.match(dialog.innerHTML,/Health &amp; pharmacy/);
    assert.match(dialog.innerHTML,/Rental income/);
    await submit({amount:'15.20',date:'2026-11-23',account:'cash',category:'food',name:'Lunch',note:'',favorite:'on'});
    assert.equal(dialog.open,false);
    const saved = JSON.parse(storage.get('mizan-ledger-v1'));
    assert.equal(saved.transactions[0].amount,1520);
    assert.equal(saved.favorites[0].name,'Lunch');
    click('go',{view:'activity'});
    assert.match(root.innerHTML,/Lunch/);
    click('edit-entry',{id:saved.transactions[0].id});
    click('refund-entry');
    assert.match(dialog.innerHTML,/Record refund/);
    await submit({amount:'3.20',date:'2026-11-24',account:'cash',name:'',note:''});
    const after = JSON.parse(storage.get('mizan-ledger-v1'));
    assert.equal(after.transactions[1].original,saved.transactions[0].id);
    click('new-entry');
    assert.match(dialog.innerHTML,/<option value="EGP" selected>/);
    assert.match(dialog.innerHTML,/<option value="USD"/);
    dialog.querySelector = selector => selector === 'form' ? {fields:{amount:'10.00',entryCurrency:'USD',account:'cash',category:'food',date:'2026-11-23',name:'USD purchase',note:''}} : null;
    handlers.change({target:{name:'entryCurrency',value:'USD',form:{id:'dialog-form'}}});
    assert.match(dialog.innerHTML,/Exchange rate/);
    await submit({amount:'10.00',exchangeRate:'50',account:'cash',category:'food',date:'2026-11-23',name:'USD purchase',note:''});
    const dollar = JSON.parse(storage.get('mizan-ledger-v1')).transactions[2];
    assert.equal(dollar.amount,50000);
    assert.deepEqual(dollar.foreign,{currency:'USD',amount:1000,rate:50});
    click('edit-entry',{id:dollar.id});
    click('refund-entry');
    await submit({amount:'2.50',account:'cash',date:'2026-11-24',name:'',note:''});
    const refund = JSON.parse(storage.get('mizan-ledger-v1')).transactions[3];
    assert.equal(refund.amount,12500);
    assert.deepEqual(refund.foreign,{currency:'USD',amount:250,rate:50});
    for (const view of ['accounts','plan','insights','settings']) {
      click('go',{view});
      assert.match(root.innerHTML,new RegExp('<h1>' + view[0].toUpperCase() + view.slice(1) + '</h1>'));
    }
    for (const action of ['edit-bill','edit-budget']) {
      click(action);
      assert.match(dialog.innerHTML,/Health &amp; pharmacy/);
      assert.match(dialog.innerHTML,/Rental income/);
      click('close');
    }
    for (const plan of ['budgets','goals','projects','bills']) {
      click('open-plan',{plan});
      assert.match(root.innerHTML,new RegExp('aria-labelledby="tab-' + plan + '"'));
    }
  } finally {
    globalThis.FormData = originalFormData;
  }
});
