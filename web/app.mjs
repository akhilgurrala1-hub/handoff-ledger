import init, {sample, reconcile} from './pkg/ledger_wasm.js'
const $ = selector => document.querySelector(selector)
const tabs = [...document.querySelectorAll('#tabs button')]
const money = cents => '$' + Math.floor(cents/100).toLocaleString('en-US') + '.' + String(cents%100).padStart(2,'0')
const names = ['Form','CRM','Calendar','Stripe']
let input, report, filter=0
const filters = [()=>true, f=>f.risk_cents>0, f=>!['Duplicate','Sync drift','Clock skew'].includes(f.issue),
  f=>f.issue==='Duplicate', f=>['Sync drift','Clock skew'].includes(f.issue)]

function flow({counts,gaps}) {
  const max = Math.max(...counts)
  const height = counts.map(n=>n/max*76)
  let paths=''
  for(let i=0;i<3;i++){
    const start=90+i*180, end=start+180
    for(let j=0;j<=12;j++){
      const y=8+height[i]*j/12, z=8+height[i+1]*j/12
      paths+='<path d="M'+start+' '+y+' C'+(start+86)+' '+y+' '+(end-86)+' '+z+' '+end+' '+z+'"/>'
    }
    if(gaps[i]) paths+='<path stroke-dasharray="3 3" d="M'+start+' '+(8+height[i])+' q90 0 90 '+(107-height[i])+'"/>'
  }
  const bars=height.map((h,i)=>'<rect x="'+(86+i*180)+'" y="7" width="8" height="'+(h+2)+'"/>').join('')
  $('#chart').innerHTML='<div class="labels">'+names.map((s,i)=>'<span>'+s+' <b>'+counts[i]+'</b></span>').join('')+
    '</div><svg role="img" aria-label="Event stages and IDs missing at the next stage" viewBox="0 0 720 120" preserveAspectRatio="none"><g stroke="currentColor" stroke-width="1.4" fill="none">'+paths+'</g><g fill="currentColor">'+bars+'</g></svg><div class="gaps">'+
    gaps.map(n=>'<span>'+n+' missing</span>').join('')+'</div>'
}
function table(){
  tabs.forEach((b,i)=>b.setAttribute('aria-pressed',String(i===filter)))
  const q=$('#query').value.trim().toLowerCase()
  const rows=report.findings.filter(f=>filters[filter](f)&&f.id.toLowerCase().includes(q))
  $('tbody').replaceChildren()
  for(const f of rows){
    const tr=$('tbody').insertRow()
    for(const value of [f.id,f.issue,f.stage,f.detail,f.risk_cents?money(f.risk_cents):'—']){
      tr.insertCell().textContent=value
    }
    tr.classList.toggle('risk',!!f.risk_cents)
  }
  $('#empty').hidden=!!rows.length
}
function run(data,label){
  const start=performance.now()
  const json=reconcile(data,false)
  const elapsed=performance.now()-start
  report=JSON.parse(json)
  input=data
  $('#source').textContent=label||'Demo  /  Valley HVAC'
  $('#reset').hidden=!label
  $('#timing').textContent='Local audit · '+elapsed.toFixed(2)+' ms'
  $('#amount').textContent=money(report.risk_cents)
  $('#unpaid').textContent=report.findings.filter(filters[1]).length+' unpaid quotes'
  $('#events').textContent=report.rows
  $('#issues').textContent=report.findings.length
  $('#query').value=''
  filter=0
  $('#error').hidden=true
  flow(report)
  table()
}
async function load(files){
  if(!files.length)return
  try{
    const parts=await Promise.all(Array.from(files,f=>f.text()))
    if(parts.some(p=>p.includes('\0')))throw Error('Expected UTF-8 text')
    run(parts.join('\0'),files.length+' imported file'+(files.length===1?'':'s'))
  }catch(e){
    $('#error').textContent='Import failed. Previous audit retained. '+String(e)
    $('#error').hidden=false
    $('#error').scrollIntoView({block:'nearest'})
  }
}
function download(ext,data){
  const a=document.createElement('a')
  a.href=URL.createObjectURL(new Blob([data],{type:'text/plain;charset=utf-8'}))
  a.download='handoff-ledger.'+ext
  a.click()
  setTimeout(()=>URL.revokeObjectURL(a.href),1000)
  menu(false)
}
function menu(open){
  $('#menu').hidden=!open
  $('#export').setAttribute('aria-expanded',String(open))
}
try{
  await init()
  run(sample())
}catch(e){
  $('#error').textContent='Could not start the local audit. Reload this page. '+String(e)
  $('#error').hidden=false
  throw e
}
$('#reset').onclick=()=>run(sample())
$('#help').onclick=()=>$('dialog').showModal()
$('#example').onclick=()=>download('csv',sample())
$('#upload').onclick=()=>$('#files').click()
$('#files').onchange=async e=>{await load(e.target.files);e.target.value=''}
document.ondragover=e=>{e.preventDefault();$('#drop').hidden=false}
document.ondragleave=e=>{if(!e.relatedTarget)$('#drop').hidden=true}
document.ondrop=e=>{e.preventDefault();$('#drop').hidden=true;load(e.dataTransfer.files)}
tabs.forEach((b,i)=>b.onclick=()=>{filter=i;table()})
$('#query').oninput=table
$('#export').onclick=()=>menu($('#menu').hidden)
document.addEventListener('click',e=>{if(!e.target.closest('.toolbar .actions'))menu(false)})
document.onkeydown=e=>{if(e.key==='Escape'&&!$('#menu').hidden){menu(false);$('#export').focus()}}
$('#md').onclick=()=>download('md',reconcile(input,true))
$('#json').onclick=()=>download('json',JSON.stringify(report,null,2))
