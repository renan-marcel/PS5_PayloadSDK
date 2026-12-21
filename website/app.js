const $ = selector => document.querySelector(selector)
const fold = s => s.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase()
const menu=$('.menu'), nav=$('#nav')
function toggleMenu(show) {
  menu.setAttribute('aria-expanded',show)
  menu.setAttribute('aria-label',show?'Fechar navegação':'Abrir navegação')
  nav.classList.toggle('expanded',show)
}
menu.onclick=()=>toggleMenu(!nav.classList.contains('expanded'))
document.addEventListener('click',e=>{
  if(!menu.contains(e.target) && !nav.contains(e.target)) toggleMenu(false)
})
const dialog=$('dialog'), input=$('dialog input'), results=$('.results')
let index
function search() {
  const query=fold(input.value.trim())
  const matches=index.map(item=>{
    const title=fold(item.title)
    const score=!query ? 1 : title===query ? 5 : title.startsWith(query) ? 4 :
      title.includes(query) ? 3 : fold(item.body).includes(query) ? 2 : 0
    return {item,score}
  }).filter(x=>x.score).sort((a,b)=>b.score-a.score).slice(0,18)
  results.replaceChildren()
  if (!matches.length) results.textContent='Nenhum resultado. Tente outra palavra ou um número de etapa.'
  for (const {item} of matches) {
    const a=document.createElement('a'), sub=document.createElement('small')
    a.href=item.url
    sub.textContent=item.group
    a.append(sub, item.title)
    a.onclick=()=>dialog.close()
    results.append(a)
  }
}
$('.open').onclick=async()=>{
  toggleMenu(false)
  dialog.showModal()
  input.select()
  try {
    results.textContent='Carregando índice…'
    index ??= await (await fetch('search.json')).json()
    search()
  } catch { results.textContent='Não foi possível carregar a busca. Use o menu de navegação.' }
}
input.oninput=()=>{ if(index) search() }
input.onkeydown=e=>{
  if (e.key==='Enter'||e.key==='ArrowDown') {
    e.preventDefault()
    if(e.key==='Enter') results.firstChild?.click?.()
    else results.firstChild?.focus?.()
  }
}
results.onkeydown=e=>{
  if(e.key==='ArrowDown'||e.key==='ArrowUp'){
    e.preventDefault()
    const target=e.key==='ArrowDown'?e.target.nextElementSibling:e.target.previousElementSibling||input
    target?.focus()
  }
}
document.addEventListener('keydown',e=>{
  if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k') {
    e.preventDefault()
    if(dialog.open) dialog.close()
    else $('.open').click()
  }
  if(e.key==='Escape') toggleMenu(false)
})
for(const pre of document.querySelectorAll('pre:not(.signature)')) {
  const button=document.createElement('button')
  button.className='copy'
  button.textContent='Copiar'
  button.onclick=async()=>{
    try {
      await navigator.clipboard.writeText(pre.textContent)
      button.textContent='Copiado'
    } catch {
      window.getSelection().selectAllChildren(pre)
      button.textContent='Texto selecionado'
    }
    setTimeout(()=>{button.textContent='Copiar'},1800)
  }
  pre.before(button)
}
const filter=$('#filter')
if(filter) {
  filter.oninput=()=>{
    let n=0
    for (const row of document.querySelectorAll('.cases li')) {
      row.hidden=!fold(row.textContent).includes(fold(filter.value.trim()))
      if(!row.hidden) n++
    }
    $('.cases output').textContent=n+(n===1?' etapa':' etapas')
  }
  function showStep() {
    if(!location.hash.startsWith('#etapa-')) return
    filter.value=''
    filter.oninput()
    document.getElementById(location.hash.slice(1))?.scrollIntoView({block:'center'})
  }
  window.addEventListener('hashchange',showStep)
  showStep()
}
const sections=[...document.querySelectorAll('aside a')]
function highlight(){
  const active=sections.filter(a=>document.getElementById(a.hash.slice(1)).getBoundingClientRect().top<150).at(-1)
  for(const a of sections) {
    if(a===active) a.setAttribute('aria-current','location')
    else a.removeAttribute('aria-current')
  }
}
if(sections.length){ highlight(); window.addEventListener('scroll',highlight,{passive:true}) }
