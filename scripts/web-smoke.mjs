import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,sep} from 'node:path';
import {createRequire} from 'node:module';
import {emptyLedger,today} from '../dist/model.js';
const {chromium,webkit}=createRequire(import.meta.url)('playwright');
const browserType=process.env.MIZAN_TEST_BROWSER==='webkit'?webkit:chromium;
const root=resolve('dist');
let networkAvailable=true;
let shellRevision=1;
const mime={html:'text/html',js:'text/javascript',css:'text/css',wasm:'application/wasm',webmanifest:'application/manifest+json',woff2:'font/woff2',png:'image/png'};
const server=createServer(async(req,res)=>{
  if(!networkAvailable){req.socket.destroy();return;}
  const url=new URL(req.url,'http://localhost');
  if(!url.pathname.startsWith('/Mizan/')){res.writeHead(404).end();return;}
  const path=resolve(root,url.pathname.slice('/Mizan/'.length)||'index.html');
  if(!path.startsWith(root+sep)){res.writeHead(404).end();return;}
  try {
    let data=await readFile(path);
    if (path.endsWith(sep+'sw.js') && shellRevision>1) {
      data=data.toString().replace(/^(const version = '.*)';/, `$1-test-${shellRevision}';`);
    }
    res.writeHead(200,{'Content-Type':mime[path.split('.').at(-1)],'Cache-Control':'no-store'}).end(data);
  }
  catch{res.writeHead(404).end();}
});
await new Promise(done=>server.listen(0,'127.0.0.1',done));
const base='http://127.0.0.1:'+server.address().port+'/Mizan/';
const browser=await browserType.launch(process.env.MIZAN_CHROMIUM_PATH ? {executablePath:process.env.MIZAN_CHROMIUM_PATH,args:['--no-sandbox']} : {});
try {
  const context=await browser.newContext({viewport:{width:390,height:860},acceptDownloads:true});
  const page=await context.newPage();
  page.setDefaultTimeout(15000);
  const seed=emptyLedger();
  seed.transactions.push({id:'legacy',name:'Legacy item',type:'expense',amount:1700,account:'cash',category:'groceries',date:today(),note:'',project:''});
  await page.addInitScript(seed=>{
    if(!localStorage.getItem('mizan-ledger-v1')) localStorage.setItem('mizan-ledger-v1',JSON.stringify(seed));
  },seed);
  await page.goto(base);
  await page.getByText('Legacy item',{exact:true}).waitFor();
  await page.getByRole('button',{name:'New entry',exact:true}).click();
  await page.getByLabel('Amount',{exact:true}).fill('42');
  await page.getByLabel('Description').fill('Desktop parity expense');
  await page.getByRole('button',{name:'Save entry'}).click();
  await page.getByText('Desktop parity expense',{exact:true}).waitFor();
  assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('mizan-ledger-v1')).transactions.length),1);
  await page.getByRole('button',{name:'Settings',exact:true}).click();
  await page.getByText('Published by CipherVaults. Credits to Mohamed Sayed.').waitFor();
  await page.getByRole('button',{name:'Add import rule',exact:true}).click();
  await page.getByLabel('Description contains').fill('Cafe');
  await page.getByLabel('Suggest category').selectOption('food');
  await page.getByRole('button',{name:'Save',exact:true}).click();
  await page.getByRole('button',{name:'Import statement',exact:true}).click();
  await page.getByLabel('CSV statement').setInputFiles({
    name:'statement.csv',mimeType:'text/csv',buffer:Buffer.from(
      `Date,Description,Amount\r\n${today()},Cafe receipt,-3.00\r\n${today()},Desktop parity expense,-42.00\r\n`
    )
  });
  await page.getByRole('button',{name:'Map columns',exact:true}).click();
  await page.getByLabel('Description column').selectOption('1');
  await page.getByLabel('Signed amount column').selectOption('2');
  await page.getByRole('button',{name:'Preview statement',exact:true}).click();
  const preview=page.getByRole('dialog',{name:'Review statement'});
  await preview.getByText('Possible match. Review before including.').waitFor();
  assert.equal(await preview.getByRole('checkbox',{name:/Desktop parity expense/}).isChecked(),false);
  assert.equal(await preview.getByRole('combobox',{name:'Category'}).first().inputValue(),'food');
  await preview.getByRole('button',{name:'Import selected',exact:true}).click();
  await preview.waitFor({state:'hidden'});
  await page.getByRole('navigation').getByRole('button',{name:'Insights',exact:true}).click();
  await page.getByRole('button',{name:'Reports',exact:true}).click();
  await page.getByRole('button',{name:'Spending',exact:true}).click();
  await page.getByRole('heading',{name:'Spending by category'}).waitFor();
  await page.getByRole('button',{name:/59\.00/}).first().click();
  await page.getByText('Desktop parity expense',{exact:true}).waitFor();
  await page.getByRole('navigation').getByRole('button',{name:'Insights',exact:true}).click();
  await page.getByRole('button',{name:'Reports',exact:true}).click();
  await page.getByRole('button',{name:'New report',exact:true}).click();
  await page.getByLabel('Report name').fill('Monthly activity pivot');
  await page.getByLabel('Chart or table').selectOption('pivot');
  await page.getByRole('dialog').locator('select[name=column]').selectOption('month');
  await page.getByRole('button',{name:'Save',exact:true}).click();
  await page.getByRole('heading',{name:'Monthly activity pivot',exact:true}).waitFor();
  await page.getByRole('button',{name:/3\.00/}).first().click();
  await page.getByText('Cafe receipt',{exact:true}).waitFor();
  await page.getByRole('button',{name:'Plan',exact:true}).click();
  await page.getByRole('button',{name:'Planning workspace'}).click();
  await page.getByRole('button',{name:'Add asset'}).click();
  await page.getByLabel('Asset name').fill('Test car');
  await page.getByLabel('Value in ledger currency').fill('44000');
  await page.getByRole('button',{name:'Save',exact:true}).click();
  await page.getByText('Test car',{exact:true}).waitFor();
  await page.getByRole('button',{name:'Add scenario'}).click();
  await page.getByLabel('Scenario name').fill('Later purchase');
  await page.getByLabel('Amount',{exact:true}).fill('100');
  await page.getByRole('button',{name:'Save',exact:true}).click();
  await page.getByText('Lowest projected cash balance',{exact:true}).waitFor();
  await page.waitForFunction(()=>navigator.serviceWorker.controller?.state==='activated');
  shellRevision=2;
  await Promise.all([
    page.waitForEvent('framenavigated', {predicate:frame=>frame===page.mainFrame()}),
    page.evaluate(()=>window.dispatchEvent(new Event('online')))
  ]);
  await page.getByText('Test car',{exact:true}).waitFor();
  networkAvailable=false;
  await page.reload();
  await page.getByText('Test car',{exact:true}).waitFor();
  console.log(`Passed ${process.env.MIZAN_TEST_BROWSER || 'chromium'} migration, statement review, chart and pivot drill-down, planning, automatic update, and offline reload.`);
} finally {
  await browser.close();
  server.closeAllConnections();
  server.close();
}
