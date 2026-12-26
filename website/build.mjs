import reference from './reference.mjs'
import { readFileSync, writeFileSync, copyFileSync, existsSync, mkdirSync, statSync, readdirSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { posix as path } from 'node:path'
import MarkdownIt from 'markdown-it'
import { layout, home } from './layout.mjs'

const repo = 'https://github.com/renan-marcel/PS5_PayloadSDK'
const version = 'v1.7.2'
const digest = '8fe8bfd9bcee476e4a17fbb7d678a14f94690b4ad3bc04436351f58682a2d094'
const cache = '.cache/' + version + '.tar.gz'
const read = f => readFileSync('../' + f, 'utf8').replaceAll('\r\n','\n')
const write = (f,data) => writeFileSync('dist/'+f, data)
mkdirSync('.cache',{recursive:true})
mkdirSync('dist/api',{recursive:true})
if (!existsSync(cache)) {
  const response = await fetch(repo+'/releases/download/'+version+'/rust-api.tar.gz')
  if (!response.ok) throw Error('Rustdoc HTTP '+response.status)
  const data = Buffer.from(await response.arrayBuffer())
  if (createHash('sha256').update(data).digest('hex') !== digest) throw Error('Rustdoc SHA-256')
  writeFileSync(cache,data)
}
if (createHash('sha256').update(readFileSync(cache)).digest('hex') !== digest) throw Error('Cache Rustdoc inválido')
execFileSync('tar',['-xzf',cache,'-C','dist/api'])
for (const file of ['style.css','app.js','layers.svg','mark.svg']) copyFileSync(file,'dist/'+file)

const rust = read('Docs/Rust.md')
const section = (start,end) => {
  const from = rust.indexOf('\n'+start)
  const to = end ? rust.indexOf('\n'+end,from+1) : rust.length
  if (from < 0 || to <= from) throw Error('Seção ausente: '+start)
  return rust.slice(from,to)+'\n'
}
const intro = section('## Rust SDK','### Aplicação de referência')
const guide = section('### Criar um projeto','### Etapas 106') +
  section('### Aplicação de referência','### Etapas 121') +
  section('## Compilação e bibliotecas','## Teste único') + intro.replace(/^## Rust SDK.*$/m,'')
const tests = section('## Teste único','## Histórico dos testes') +
  section('### Etapas 61','## Compilação') + section('### Etapas 76','### Etapas 61') +
  section('### Etapas 91','### Etapas 76') + section('### Etapas 106','### Etapas 91') +
  section('### Etapas 121','### Criar um projeto')
const historical = section('## Histórico dos testes')
const readme = read('README.md')
const sdk = readme.slice(readme.indexOf('## Prerequisites'),readme.indexOf('## Adding new SCE')) +
  readme.slice(readme.indexOf('## License'))
const pages = [
  ['Introdução','index','Visão geral','README.md',''],
  ['Introdução','inicio','Primeiros passos','Docs/Inicio.md'],
  ['Introdução','plataforma','SDK C e C++','Docs/Plataforma.md'],
  ['Rust','rust','Projetos em Rust','Docs/Rust.md',guide],
  ['Rust','exemplos','25 exemplos Rust','rust/samples/README.md'],
  ['Rust','confiabilidade','Correções da v1.2.1','Docs/Rust-v1.2.1.md'],
  ['Rust','capacidades','Perfis e memória da v1.6.0','Docs/Rust-v1.6.0.md'],
  ['Rust','diagnosticos','Diagnósticos da v1.5.0','Docs/Rust-v1.5.0.md'],
  ['Rust','desempenho','Desempenho da v1.4.0','Docs/Rust-v1.4.0.md'],
  ['Rust','relatorios','Modos e relatórios da v1.3.0','Docs/Rust-v1.3.0.md'],
  ['Rust','testes','Suíte de 195 testes','Docs/Rust.md',tests],
  ['Rust','roadmap','Roadmap','Docs/Roadmap.md'],
  ['Rust','historico','Histórico de testes','Docs/Rust.md',historical],
  ['Referência','referencia','Referência do SDK','Docs/Referencia.md'],
  ...reference,
  ['Plataforma','arquitetura','Arquitetura do SDK','BASE_CONHECIMENTO.md'],
  ['Plataforma','c-build','Build do SDK C','README.md',sdk],
  ['Plataforma','biblioteca','Biblioteca de plataforma','platform/README.md'],
  ['Plataforma','medicoes','Medições no console','platform/docs/PROBE.md'],
  ['Plataforma','audio','Áudio do DualSense','platform/docs/DUALSENSE_MICROPHONE.md'],
  ['Plataforma','microfone','Exemplo de captura','samples/microphone_stream/README.md'],
  ['Versões','v172','v1.7.2 · Estável','Docs/releases/v1.7.2.md'],
  ['Versões','v171','v1.7.1','Docs/releases/v1.7.1.md'],
  ['Versões','v17','v1.7.0','Docs/releases/v1.7.0.md'],
  ['Versões','v12','v1.2.0','Docs/releases/v1.2.0.md'],
  ['Versões','v11','v1.1.0','Docs/releases/v1.1.0.md'],
  ['Versões','v1','v1.0.0','Docs/releases/v1.0.0.md'],
  ['Versões','rc','v1.0.0-rc.1','Docs/releases/v1.0.0-rc.1.md'],
  ['Versões','v03','v0.3.0','Docs/releases/v0.3.0.md'],
  ['Contribuição','gitflow','GitFlow','GITFLOW.md'],
  ['Contribuição','upstream','Contribuições anteriores','UPSTREAM_CONTRIBUTIONS.md'],
  ['Contribuição','pages','Manutenção do site','Docs/Pages.md']
].map(([group,id,title,file,content])=>({group,id,title,file,
  en:['c-build','biblioteca','medicoes','audio','microfone','upstream'].includes(id),
  content:content ?? read(file).replace(/^# .*\n/,'')}))
const examples = pages.find(p=>p.id==='exemplos')
const names = [...examples.content.matchAll(/^\| \[(\w+)\]\(/gm)].map(m=>m[1])
const targets = [...read('rust/samples/Cargo.toml').matchAll(/^\[\[example\]\]\nname = "(\w+)"/gm)].map(m=>m[1])
if(names.length!==25 || new Set(names).size!==names.length ||
   names.sort().join()!==targets.sort().join()) throw Error('Revise o catálogo de exemplos Rust')
const api = [
  ['ps5-platform','api/ps5_platform/index.html'], ['ps5-sys','api/ps5_sys/index.html']
]
const routes = new Map(pages.map(p=>[p.file,p.id+'.html']))
routes.set('Docs/Rust.md','rust.html')
const md = new MarkdownIt({html:false})
const esc = md.utils.escapeHtml
const slug = s => s.toLowerCase().normalize('NFD').replace(/\p{M}/gu,'')
  .replace(/[^\p{L}\d\s-]/gu,'').trim().replace(/\s+/g,'-')
const search = []
const links = []
function resolveLink(href,p) {
  if (href.startsWith('#')) return p.id+'.html'+href
  if (/^[a-z]+:|^\/\//i.test(href)) return href
  const [local,fragment] = decodeURIComponent(href).split('#')
  const file = path.join(path.dirname(p.file),local)
  if (file.startsWith('../') || !existsSync('../'+file)) throw Error(p.file+': '+href)
  const suffix = fragment ? '#'+fragment : ''
  if (routes.has(file)) return routes.get(file)+suffix
  const kind = statSync('../'+file).isDirectory() ? 'tree' : 'blob'
  return repo+'/'+kind+'/main/'+file+suffix
}
md.renderer.rules.link_open = (tokens,i,opts,env,renderer) => {
  const href = resolveLink(tokens[i].attrGet('href'),env.page)
  tokens[i].attrSet('href',href)
  return renderer.renderToken(tokens,i,opts)
}
const labels = [...tests.matchAll(/^\[(\d+)\/195\] (.+) OK$/gm)]
if (labels.length!==195 || labels.some((m,i)=>Number(m[1])!==i+1)) throw Error('Lista de testes incompleta')
const expected = read('docker/rust-test/build.sh')
for (const [line] of labels) if (!expected.includes('\n'+line+'\n')) throw Error(line)
const fence = md.renderer.rules.fence
md.renderer.rules.fence = (tokens,i,o,e,r) => {
  if(e.page.id.startsWith('api-')) return '<pre class="signature"><code>'+esc(tokens[i].content.trimEnd())+'</code></pre>'
  if (tokens[i].content.startsWith('[01/195]')) {
    return '<div class="cases"><label>Localizar etapa<input id="filter" type="search" placeholder="Número ou nome do teste"></label><output aria-live="polite">195 etapas</output><ol>'+
      labels.map(([line,n,name])=>`<li id="etapa-${Number(n)}"><b>${n}</b> ${esc(name)} <span>OK</span></li>`).join('')+
      '</ol><pre><code>'+esc(tokens[i].content.trim().split('\n').at(-1))+'</code></pre></div>'
  }
  return fence(tokens,i,o,e,r)
}
for (const [i,p] of pages.entries()) {
  const toc = []
  const tokens = md.parse(p.content,{})
  let item = {title:p.title,url:p.id+'.html',group:p.group,body:''}
  search.push(item)
  for (const [j,t] of tokens.entries()) {
    if (p===examples && t.type==='tr_open' && tokens[j+1].type==='td_open') {
      const name=tokens[j+2].children.find(c=>c.type==='text')?.content
      if(!names.includes(name)) throw Error('Exemplo desconhecido: '+name)
      t.attrSet('id','elf-'+name)
      search.push({title:name+'.elf',url:'exemplos.html#elf-'+name,group:p.title,body:''})
    }
    if (t.type==='heading_open') {
      const title=tokens[j+1].content.replaceAll('`','')
      let id=slug(title)
      while(toc.some(a=>a.id===id)) id+='-2'
      t.attrSet('id',id)
      toc.push({id,title})
      item={title,url:p.id+'.html#'+id,group:p.title,body:''}
      search.push(item)
    } else if(t.type==='fence'&&p.id.startsWith('api-')) item.body+=' '+t.content
    else if(t.type==='inline') item.body+=' '+t.content
  }
  const article = md.renderer.render(tokens,md.options,{page:p})
    .replaceAll('<table>','<div class="scroll"><table>').replaceAll('</table>','</table></div>')
  const html=layout({p,pages,toc,repo,version,api,esc,next:pages[i+1],
    article:p.id==='index'?home(repo,version):article})
  write(p.id+'.html',html)
  for(const [,href] of html.matchAll(/(?:href|src)="([^"]+)"/g)) {
    if (!/^(?:[a-z]+:|\/\/)/i.test(href)) links.push([p.id,href])
  }
}
for(const [name,url] of api) search.push({title:name,url,group:'Referência da API',body:'Rustdoc'})
for(const [,n,name] of labels) search.push({title:n+' · '+name,url:'testes.html#etapa-'+Number(n),group:'Etapas',body:''})
for (const mod of ['fs','channel','time','heap','thread']) {
  const parent='api/ps5_platform/'+mod+'/'
  for(const file of readdirSync('dist/'+parent).filter(f=>/^(struct|fn|enum)\..+\.html$/.test(f))) {
    const url=parent+file
    const title=mod+'::'+file.split('.')[1]
    search.push({title,url,group:'ps5-platform',body:''})
    const source=readFileSync('dist/'+url,'utf8')
    for(const [,method] of source.matchAll(/id="method\.([\w]+)" class="method"/g)) {
      search.push({title:title+'::'+method,url:url+'#method.'+method,group:'ps5-platform',body:''})
    }
  }
}
write('search.json',JSON.stringify(search))
for(const [id,href] of links) {
  const [dest,hash]=href.split('#')
  const file='dist/'+(dest || id+'.html')
  if(!existsSync(file) || (hash && !readFileSync(file,'utf8').includes('id="'+hash+'"'))) throw Error(id+' → '+href)
}
console.log(pages.length+' páginas, '+links.length+' referências internas, '+search.length+' itens de busca.')
