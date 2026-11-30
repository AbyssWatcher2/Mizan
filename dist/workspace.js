import {addDays, cycleKey, minor, moveMonth, today, uid} from './model.js';
import {decryptBackup, isEncryptedBackup, readBackup} from './backup.js';

const measures = ['income','spending','cash flow','budget variance','balance','debt','net worth'];
const groups = ['none','month','day','category','account','project','type'];
const charts = ['metric','line','bar','stacked bar','donut','table','pivot'];
const builtins = {
  'Cash flow': [{title:'Net cash flow',chart:'line',measure:'cash flow',group:'month'}],
  'Spending': [{title:'Spending by category',chart:'donut',measure:'spending',group:'category'}],
  'Budgets': [{title:'Budget remaining',chart:'bar',measure:'budget variance',group:'category'}],
  'Net worth & debt': [{title:'Net worth',chart:'line',measure:'net worth',group:'month'},{title:'Debt by account',chart:'table',measure:'debt',group:'account'}],
};
export const emptyExtras = ledger => ({
  assets:[],debtPlans:[],rules:[],reconciliations:[],scenarios:[],reports:[],monthCloses:[],tombstones:{},...ledger,
});

export function workspace(ui) {
  const { e, button, panel, heading, label, select, textInput, dateInput, textArea, showDialog, empty,
    get, calc, update, render, download, money, notify, put, drop, dialog, drill, snapshot, replace, personal } = ui;
  let active = 'Cash flow';
  let filter = {};
  let scenarioId = '';
  let detail;
  const defaults = () => ({from:`${cycleKey(today(),get().settings.startDay)}-${String(get().settings.startDay).padStart(2,'0')}`,through:today(),account:'',category:'',project:''});
  const currentFilter = () => ({...defaults(),...filter});
  const option = values => values.map(value=>[value,value]);
  const names = rows => rows.map(row=>[row.id,row.name]);
  const accounts = () => names(get().accounts);
  const categories = () => names(get().categories.filter(c=>!c.archived));
  const selected = key => [['','All'],...key];
  const field = (name, caption, value = '', attrs = 'required') => label(caption,textInput(name,value,attrs));
  const date = (caption, value = today(), name = 'date') => label(caption,dateInput(name,value));
  const amount = (name = 'amount',caption = 'Amount',value = '') => field(name,caption,value,'required inputmode="decimal"');
  const picker = (name, caption, choices, value) => label(caption,select(name,choices,value));
  const positive = value => {
    const amount = minor(value);
    if (!(amount > 0)) throw new Error('Enter an amount greater than zero.');
    return amount;
  };
  const number = value => {
    const total = minor(value);
    if (!Number.isSafeInteger(total)) throw new Error('Enter a valid amount.');
    return total;
  };
  const name = value => {
    const text = value.trim();
    if (!text || text.length > 100) throw new Error('Enter a name up to 100 characters.');
    return text;
  };
  const pickName = id => [...get().categories,...get().accounts,...get().projects].find(item=>item.id===id)?.name ?? (id || 'None');
  const act = (label,command,id,attrs='') => button(label,command,'secondary','',`${id === undefined ? '' : `data-id="${e(id)}"`} ${attrs}`);
  const amountCell = amount => `<span class="sign">${e(money(amount))}</span>`;
  const list = (rows, caption = 'Nothing recorded yet.') => rows.join('') || empty(caption);
  const line = (title, value = '', actions = '') => `<div class="summary-row"><span>${e(title)}</span><span>${value} ${actions}</span></div>`;
  const saveForm = (title,body,apply,submit='Save') => showDialog(title,body,async data => {await apply(data);dialog.close();},{submit});
  const rowsFor = (tile,query) => calc({op:'report',measure:tile.measure,group:tile.group,column:tile.column || '',filter:query,date:today()});

  function cellsTable(cells,tileId,pivot) {
    const columns = [...new Set(cells.map(row=>row.column))];
    if (pivot && columns.some(Boolean)) {
      const rows=[...new Set(cells.map(cell=>cell.row))];
      const values = new Map(cells.map((cell,index)=>[JSON.stringify([cell.row,cell.column]),{...cell,index}]));
      const total = entries => entries.reduce((sum,entry)=>sum + (entry?.amount ?? 0),0);
      return `<div class="report-scroll"><table class="report-table"><thead><tr><th>Group</th>${columns.map(c=>`<th>${e(pickName(c))}</th>`).join('')}<th>Total</th></tr></thead>
        <tbody>${rows.map(row=>`<tr><th>${e(pickName(row))}</th>${columns.map(col=>{const cell=values.get(JSON.stringify([row,col]));return `<td>${cell ? act(money(cell.amount),'v1-drill',tileId,`data-cell="${cell.index}"`) : '—'}</td>`;}).join('')}<td>${amountCell(total(cells.filter(c=>c.row===row)))}</td></tr>`).join('')}
        <tr><th>Total</th>${columns.map(col=>`<td>${amountCell(total(cells.filter(c=>c.column===col)))}</td>`).join('')}<td>${amountCell(total(cells))}</td></tr></tbody></table></div>`;
    }
    return `<div class="report-scroll"><table class="report-table"><thead><tr><th>Group</th><th>Amount</th></tr></thead><tbody>${cells.map((cell,index)=>`<tr><td>${e([pickName(cell.row),cell.column && pickName(cell.column)].filter(Boolean).join(' · '))}</td><td>${act(money(cell.amount),'v1-drill',tileId,`data-cell="${index}"`)}</td></tr>`).join('')}</tbody></table></div>`;
  }
  function chart(cells, tile, tileId) {
    if (!cells.length) return empty('No records match this view.');
    if (get().settings.hide || ['table','pivot'].includes(tile.chart)) return cellsTable(cells,tileId,tile.chart==='pivot');
    const max = Math.max(1,...cells.map(cell=>Math.abs(cell.amount)));
    if (tile.chart === 'metric') {
      return `<p class="report-metric">${amountCell(cells.reduce((sum,cell)=>sum+cell.amount,0))}</p>`;
    }
    if (tile.chart === 'line') {
      const points=cells.map((cell,index)=>[22+556*index/Math.max(1,cells.length-1),80-60*cell.amount/max]);
      const line=`<svg class="report-line" viewBox="0 0 600 160" role="img" aria-label="${e(tile.title)} chart"><path d="M20 80H580" stroke="currentColor" opacity=".2" fill="none"/><polyline fill="none" stroke="currentColor" stroke-width="3" points="${points.map(pair=>pair.join(',')).join(' ')}"/>${points.map(([x,y])=>`<circle cx="${x}" cy="${y}" r="4" fill="currentColor"/>`).join('')}</svg>`;
      return line+cellsTable(cells,tileId,false);
    }
    if (tile.chart === 'donut' && cells.every(c=>c.amount>=0)) {
      const total=cells.reduce((sum,c)=>sum+c.amount,0) || 1;
      const colors=['#367a66','#c88f5b','#6b8cac','#a3789b','#899763','#147577'];
      let p=0;
      const ring=cells.map((c,i)=>{const start=p;p+=c.amount/total*100;return `${colors[i%colors.length]} ${start}% ${p}%`;}).join(',');
      return `<div class="report-donut" aria-hidden="true" style="--segments:${ring}"></div>`+cellsTable(cells,tileId,false);
    }
    if (tile.chart === 'stacked bar' && cells.some(c=>c.column)) {
      const rows=[...new Set(cells.map(c=>c.row))];
      const colors=['#367a66','#c88f5b','#6b8cac','#a3789b'];
      const columns=[...new Set(cells.map(c=>c.column))];
      const largest=Math.max(1,...rows.map(row=>cells.filter(c=>c.row===row).reduce((sum,c)=>sum+Math.abs(c.amount),0)));
      return rows.map(row=>`<div class="stacked-row"><span>${e(pickName(row))}</span><div class="stacked-track">${cells.map((cell,i)=>cell.row===row ? `<button aria-label="${e(pickName(cell.column)+' '+money(cell.amount))}" data-action="v1-drill" data-id="${e(tileId)}" data-cell="${i}" style="width:${Math.abs(cell.amount)/largest*100}%;background:${colors[columns.indexOf(cell.column)%colors.length]}"></button>` : '').join('')}</div></div>`).join('')+cellsTable(cells,tileId,true);
    }
    return cells.map((cell,index)=>`<button class="report-bar" data-action="v1-drill" data-id="${e(tileId)}" data-cell="${index}"><span>${e(pickName(cell.row))}</span><i style="width:${Math.abs(cell.amount)/max*100}%"></i>${amountCell(cell.amount)}</button>`).join('');
  }
  function reportsPage() {
    const saved = get().reports.find(report=>report.id===active);
    const query = currentFilter();
    const tiles = saved?.tiles ?? builtins[active] ?? builtins['Cash flow'];
    const tabs = Object.keys(builtins).map(key=>act(key,'v1-report',key)).join('');
    const custom = get().reports.map(r=>act(r.name,'v1-report',r.id)).join('');
    const controls = `<form class="report-filters" id="v1-filter">${date('From',query.from,'from')}${date('Through',query.through,'through')}${picker('account','Account',selected(accounts()),query.account)}${picker('category','Category',selected(categories()),query.category)}${picker('project','Project',selected(names(get().projects)),query.project)}<button class="primary" type="submit">Apply filters</button></form>`;
    const cards = tiles.map((tile,index)=>{
      try {
        const id=tile.id || String(index);
        return `<div class="${tile.width===2 ? 'report-wide' : ''}">${panel(tile.title,chart(rowsFor(tile,query),tile,id),saved ? act('Edit tile','v1-edit-tile',id) : '')}</div>`;
      } catch(error) {return panel(tile.title,empty(String(error)));}
    }).join('');
    return heading('Reports',act('New report','v1-add-report'))+`<div class="page-stack"><div class="inline-actions">${tabs}${custom}</div>${controls}
      <div class="inline-actions">${act('Export filtered CSV','v1-report-csv')}${saved ? act('Add tile','v1-add-tile',saved.id)+act('Save view','v1-save-view',saved.id) : ''}</div><div class="split-grid report-grid">${cards}</div></div>`;
  }
  function planning() {
    const ledger=get();
    const points=calc({op:'forecast',date:today(),scenario:scenarioId});
    const low=points.reduce((low,p)=>!low || p.scenario<low.scenario?p:low,null);
    const highest=Math.max(...points.flatMap(p=>[p.baseline,p.scenario]));
    const lowest=Math.min(...points.flatMap(p=>[p.baseline,p.scenario]));
    const projection = key=>points.map((p,i)=>`${20+i*560/90},${128-(p[key]-lowest)*108/Math.max(1,highest-lowest)}`).join(' ');
    const forecast = `<div class="inline-actions">${picker('scenario','Scenario',[[ '','Baseline' ],...names(ledger.scenarios)],scenarioId)}${act('Add scenario','v1-scenario')}</div>
      ${low ? line('Lowest projected cash balance',amountCell(low.scenario)+` · ${e(low.date)}`) : ''}
      ${points.length && !ledger.settings.hide ? `<svg class="report-line" viewBox="0 0 600 150" role="img" aria-label="Baseline and scenario cash forecast"><polyline points="${projection('baseline')}" fill="none" stroke="#9eaa9d" stroke-width="2"/><polyline points="${projection('scenario')}" fill="none" stroke="currentColor" stroke-width="3"/></svg>` : ''}`;
    const assets=ledger.assets.map(asset=>line(asset.name,amountCell(asset.valuations.filter(v=>v.date<=today()).sort((a,b)=>b.date.localeCompare(a.date))[0]?.amount ?? 0),act('Revalue','v1-value',asset.id)));
    const debt=ledger.debtPlans.map(plan=>line(plan.name,amountCell(plan.amount),act('Remove','v1-delete',plan.id,'data-section="debtPlans"')));
    const close=ledger.monthCloses.map(snapshot=>line(snapshot.period,amountCell(snapshot.income-snapshot.expense),act('Excel','v1-month-xlsx',snapshot.id)+act('PDF','v1-month-pdf',snapshot.id)));
    const statements=ledger.reconciliations.map(r=>line(`${pickName(r.account)} · ${r.date}`,amountCell(r.balance),act('Reopen','v1-delete',r.id,'data-section="reconciliations"')));
    return heading('Planning workspace')+`<div class="page-stack">${panel('90-day cash forecast',forecast)}<div class="split-grid">${panel('Assets',list(assets),act('Add asset','v1-asset'))}${panel('Debt plans',list(debt),act('Add plan','v1-debt'))}
      ${panel('Statements',list(statements),act('Reconcile','v1-reconcile'))}${panel('Month close',list(close),act('Close month','v1-month'))}</div></div>`;
  }
  function editTile(report, previous) {
    const title=previous?.title ?? '';
    const body=field('name',report ? 'Tile name' : 'Report name',title)
      +`<div class="form-grid">${picker('chart','Chart or table',option(charts),previous?.chart ?? 'bar')}${picker('measure','Measure',option(measures),previous?.measure ?? 'spending')}${picker('group','Rows',option(groups),previous?.group ?? 'category')}${picker('column','Columns',option(groups),previous?.column ?? 'none')}${picker('width','Width',[['1','Half'],['2','Full']],String(previous?.width ?? 1))}</div>`;
    const actions=previous ? act('Move up','v1-move-tile',previous.id,'data-step="-1"')+act('Move down','v1-move-tile',previous.id,'data-step="1"')+act('Remove tile','v1-remove-tile',previous.id) : '';
    showDialog(report ? 'Report tile' : 'New report',body,async data=>{
      const tile = {id:previous?.id ?? uid(),title:name(data.get('name')),chart:data.get('chart'),measure:data.get('measure'),group:data.get('group'),column:data.get('column'),width:Number(data.get('width'))};
      rowsFor(tile,currentFilter());
      if (report) await update(next=>put(next.reports.find(r=>r.id===report.id).tiles,tile),'Tile saved.');
      else {
        const id=uid();
        await update(next=>next.reports.push({id,name:tile.title,filter:currentFilter(),tiles:[tile]}),'Report saved.');
        active=id;render();
      }
      dialog.close();
    },{actions});
  }
  function editAsset(asset) {
    saveForm(asset ? 'Asset valuation' : 'Add asset',(asset ? `<p>${e(asset.name)}</p>` : field('name','Asset name'))+date('Valuation date')+amount('amount','Value in ledger currency'),async data=>{
      const valuation={date:data.get('date'),amount:number(data.get('amount'))};
      await update(next=>{
        if (!asset) next.assets.push({id:uid(),name:name(data.get('name')),valuations:[valuation]});
        else {
          const record=next.assets.find(a=>a.id===asset.id);
          record.valuations=record.valuations.filter(v=>v.date!==valuation.date);
          record.valuations.push(valuation);
        }
      },'Valuation saved.');
    });
  }
  function editScenario() {
    const body=field('name','Scenario name')+picker('kind','Change',[['purchase','Purchase'],['delay','Late paycheck'],['debt','Extra debt payment'],['income','Extra income']],'purchase')
      +date('Date of the change')+amount('amount','Amount')+date('New date if delayed',addDays(today(),7),'delayed');
    saveForm('What-if scenario',body,async data=>{
      const kind=data.get('kind');const amount=positive(data.get('amount'));const start=data.get('date');
      const title=name(data.get('name'));
      const changes=[{date:start,amount:kind==='income' ? amount : -amount,name:title}];
      if (kind==='delay') {
        const end=data.get('delayed');
        if (end<=start) throw new Error('The new payday must be after the original date.');
        changes.push({date:end,amount,name:title});
      }
      const id=uid();
      await update(next=>next.scenarios.push({id,name:title,changes}),'Scenario saved.');
      scenarioId=id; render();
    });
  }
  function editDebt() {
    const ledger=get();
    const kinds = (...types)=>names(ledger.accounts.filter(a=>types.includes(a.type)));
    const body=field('name','Plan name')+picker('account','Debt account',kinds('card','loan'))
      +picker('from','Payment account',kinds('cash','checking','savings'))+date('First due date')+amount()
      +picker('interval','Repeats',option(['weekly','biweekly','monthly','quarterly','yearly']),'monthly');
    saveForm('Debt payment plan',body,async data=>update(next=>next.debtPlans.push({id:uid(),name:name(data.get('name')),account:data.get('account'),from:data.get('from'),amount:positive(data.get('amount')),start:data.get('date'),interval:data.get('interval')}),'Payment plan saved.'));
  }
  function reconcile() {
    saveForm('Reconcile statement',picker('account','Account',accounts())+date('Statement closing date')+amount('amount','Closing balance (negative for debt owed)'),async data=>{
      const account=data.get('account');const date=data.get('date');const balance=number(data.get('amount'));
      const actual=calc({op:'balance',account,date});
      if (actual!==balance) throw new Error(`Statement differs from the ledger by ${money(balance-actual)}.`);
      const entries=calc({op:'statement-ids',account,date});
      await update(next=>next.reconciliations.push({id:uid(),account,date,balance,entries}),'Statement reconciled.');
    });
  }
  function monthClose() {
    const ledger=get();const month=cycleKey(today(),ledger.settings.startDay);
    const end=addDays(`${month}-${String(ledger.settings.startDay).padStart(2,'0')}`,-1);
    const checks = ['Reviewed account and statement balances','Reviewed uncategorized or Other entries','Reviewed unpaid scheduled items'];
    const checklist = checks.map((item,index)=>`<label class="check"><input type="checkbox" name="review" value="${index}"> ${e(item)}</label>`).join('');
    saveForm('Close month',date('Closing date',end)+checklist+label('Review notes',textArea('notes','')),async data=>{
      const date=data.get('date');
      if (date>today()) throw new Error('Choose a closing date on or before today.');
      const period=cycleKey(date,ledger.settings.startDay);
      const from=`${period}-${String(ledger.settings.startDay).padStart(2,'0')}`;
      const {income,expense}=calc({op:'summary',filter:{from,through:date}});
      const accounts=Object.fromEntries(ledger.accounts.map(a=>[a.name,calc({op:'balance',account:a.id,date})]));
      const net_worth=calc({op:'net-worth',date});
      const notes=[data.get('notes').trim(),...data.getAll('review').map(index=>checks[Number(index)])].filter(Boolean).join('\n');
      await update(next=>next.monthCloses.push({id:uid(),period,date,income,expense,net_worth,notes,accounts}),'Month-close snapshot saved.');
    });
  }
  function readStatement() {
    showDialog('Import statement',picker('account','Account',accounts())+label('CSV statement',textInput('statement','','type="file" accept=".csv,text/csv" required')),async data=>{
      const file=data.get('statement');
      if (!file.size || file.size>8*1024*1024) throw new Error('Choose a CSV statement up to 8 MiB.');
      const statement=await file.text();
      const account=data.get('account');
      const choices=calc({op:'csv-headers',statement}).map((header,i)=>[String(i),header]);
      showDialog('Map columns',picker('date','Date column',choices)+picker('description','Description column',choices)+picker('amount','Signed amount column',choices)+`<label class="check"><input type="checkbox" name="day_first"> Day before month</label><label class="check"><input type="checkbox" name="invert"> Reverse statement signs</label>`,async map=>{
        const mapping={date:Number(map.get('date')),description:Number(map.get('description')),amount:Number(map.get('amount')),day_first:map.has('day_first'),invert:map.has('invert')};
        const rows=calc({op:'csv-preview',account,statement,mapping});
        const existing = new Set(get().categories.filter(c=>!c.archived).map(c=>c.id));
        const preview=rows.map(r=>{
          const locked=r.matches.length || r.repeated_in_file;
          return `<div class="statement-row"><label class="check"><input type="checkbox" name="include" value="${r.row}" ${locked ? '' : 'checked'}> ${e(r.date)} · ${e(r.name)} · ${e(money(r.amount))}</label>
            ${locked ? '<p class="small muted">Possible match. Review before including.</p>' : ''}${picker('category-'+r.row,'Category',categories(),existing.has(r.suggestion) ? r.suggestion : categories()[0]?.[0])}</div>`;
        }).join('');
        saveForm('Review statement',preview || empty('No eligible rows.'),async checked=>{
          const ids=new Set(checked.getAll('include').map(Number));
          if (!ids.size) throw new Error('Choose rows to import.');
          await update(next=>{
            for (const row of rows.filter(r=>ids.has(r.row))) {
              next.transactions.push({id:uid(),name:row.name,type:row.amount<0?'expense':'income',amount:Math.abs(row.amount),account,category:checked.get('category-'+row.row),date:row.date,note:'',project:'',created:Date.now()});
            }
          },`${ids.size} statement rows imported.`);
        },'Import selected');
      },{submit:'Preview statement'});
    },{submit:'Map columns'});
  }
  function fileMerge() {
    if (!personal()) throw new Error('Open your personal ledger before merging a backup.');
    const expected=snapshot();
    function review(incoming) {
      const json=JSON.stringify(incoming);
      const result=calc({op:'merge-preview',incoming:json});
      const description=row=>row===null?'Remove':typeof row==='string'?row:row.name ?? row.title ?? row.date ?? 'Record';
      const fields=result.conflicts.map((c,i)=>picker('conflict-'+i,`${c.section} · ${description(c.local)} / ${description(c.incoming)}`,
        [['','Choose a version'],['local','Keep local'],['file','Use imported file']],''));
      saveForm('Review file merge',`<p>${result.additions} additions · ${result.conflicts.length} conflicts</p>`+fields.join(''),async data=>{
        const choices=result.conflicts.map((_,i)=>{
          const selected=data.get('conflict-'+i);
          if (!selected) throw new Error('Choose a version for each conflict.');
          return selected==='file';
        });
        const ledger=calc({op:'merge',incoming:json,choices});
        await replace(ledger,'Ledger merged.',expected);
      },'Merge ledger');
    }
    showDialog('Merge backup',label('Mizan backup',textInput('backup','','type="file" accept=".json,application/json" required')),async data=>{
      const parsed=await readBackup(data.get('backup'));
      if (!isEncryptedBackup(parsed)) {review(parsed);return;}
      showDialog('Unlock backup',field('password','Backup password','','type="password" required'),async credentials=>review(await decryptBackup(parsed,credentials.get('password'))),{submit:'Review merge'});
    },{submit:'Review file'});
  }
  const report = () => get().reports.find(r=>r.id===active);
  const commands = {
    'v1-report': t=>{active=t.dataset.id;filter=report()?.filter ?? {};render();},
    'v1-add-report': ()=>editTile(),
    'v1-add-tile': ()=>editTile(report()),
    'v1-edit-tile': t=>editTile(report(),report()?.tiles.find(tile=>tile.id===t.dataset.id)),
    'v1-save-view': ()=>saveForm('Save a filtered view',field('name','View name'),async data=>update(next=>next.reports.push({...structuredClone(report()),id:uid(),name:name(data.get('name')),filter:currentFilter()}),'View saved.')),
    'v1-move-tile': async t=>{
      await update(next=>{
        const rows=next.reports.find(r=>r.id===active).tiles;
        const index=rows.findIndex(r=>r.id===t.dataset.id);const to=index+Number(t.dataset.step);
        if (index>=0 && to>=0 && to<rows.length) rows.splice(to,0,rows.splice(index,1)[0]);
      },'Tile moved.');
      dialog.close();
    },
    'v1-remove-tile': async t=>{
      await update(next=>{
        const tiles=next.reports.find(r=>r.id===active).tiles;
        if (tiles.length<=1) throw new Error('Keep at least one tile in a report.');
        drop(tiles,t.dataset.id);
      },'Tile removed.');
      dialog.close();
    },
    'v1-drill': t=>{
      const tiles=report()?.tiles ?? builtins[active];
      const tile=tiles.find((tile,index)=>(tile.id || String(index))===t.dataset.id);
      detail=rowsFor(tile,currentFilter())[Number(t.dataset.cell)]?.ids;
      if (detail) drill(detail);
    },
    'v1-report-csv': ()=>download('mizan-filtered.csv','text/csv;charset=utf-8',calc({op:'csv-export',filter:currentFilter()})),
    'v1-asset': ()=>editAsset(),
    'v1-value': t=>editAsset(get().assets.find(a=>a.id===t.dataset.id)),
    'v1-debt': editDebt,
    'v1-scenario': editScenario,
    'v1-reconcile': reconcile,
    'v1-month': monthClose,
    'v1-delete': t=>saveForm('Confirm change','<p>Apply this change to the ledger?</p>',async ()=>update(next=>drop(next[t.dataset.section],t.dataset.id),'Ledger updated.'),'Confirm'),
    'v1-statement': readStatement,
    'v1-rule': ()=>saveForm('Statement rule',field('text','Description contains')+picker('category','Suggest category',categories()),async data=>update(next=>next.rules.push({id:uid(),contains:name(data.get('text')),category:data.get('category')}),'Rule saved.')),
    'v1-merge':fileMerge,
    'v1-month-xlsx': t=>download('mizan-month.xlsx','application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',Uint8Array.from(calc({op:'month-export',id:t.dataset.id,format:'xlsx'}))),
    'v1-month-pdf': t=>download('mizan-month.pdf','application/pdf',Uint8Array.from(calc({op:'month-export',id:t.dataset.id,format:'pdf'}))),
  };
  return {reportsPage,planning,commands,
    filter(data) {filter=Object.fromEntries(data);render();},
    setScenario(id) {scenarioId=id;render();},
    settings() {return [act('Import statement','v1-statement'),act('Add import rule','v1-rule'),act('Merge backup','v1-merge')].join('');}
  };
}
