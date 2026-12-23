import c from '@ast-grep/lang-c'
import cpp from '@ast-grep/lang-cpp'
import rust from '@ast-grep/lang-rust'
import {parse, registerDynamicLanguage} from '@ast-grep/napi'
import {readFileSync, readdirSync} from 'node:fs'

registerDynamicLanguage({c,cpp,rust})
const find = (node,kind) => node.findAll({rule:{kind}})
const clean = s => s.replace(/\/\*[\s\S]*?\*\//g,'').replace(/\s+/g,' ').trim()
const lines = n => n.range().start.line+1
const text = f => readFileSync('../'+f,'utf8').replaceAll('\r\n','\n')
function tree(file,lang) {
  let src=text(file)
  if (lang==='c') {
    // Interpret the C branch, preserving line numbers for source links.
    src=src.replace(/#ifdef __cplusplus\s*extern "C" \{\s*#endif|#ifdef __cplusplus\s*\}\s*#endif/g,
      x=>x.replace(/[^\n]/g,' ')).replace(/^__(BEGIN|END)_DECLS.*$/gm,'')
  }
  return parse(lang,src).root()
}
function declarator(node) {
  let d=node.field('declarator')
  while(d?.field('declarator')) d=d.field('declarator')
  return d
}
function entry(file,n,name,kind,signature) {
  if(kind==='struct_item') {
    signature=n.text()
    for(let a=n.prev();a?.kind()==='attribute_item';a=a.prev()) {
      if(a.text().startsWith('#[repr(')) signature=a.text()+'\n'+signature
    }
  }
  return {file,line:lines(n),name,kind,signature:signature||n.text()}
}
export const cHeaders = {}
const impl = new Map()
for(const dir of ['platform/src','libufs']) {
  for(const file of readdirSync('../'+dir).sort().filter(f=>f.endsWith('.c'))) {
    const src=dir+'/'+file
    for(const fn of find(tree(src,'c'),'function_definition')) {
      if (fn.children().some(ch=>ch.text()==='static')) continue
      const key=declarator(fn)?.text()
      if(key) impl.set(key,{file:src,line:lines(fn),params:clean(fn.field("declarator").text())})
    }
  }
}
export const modules=['heap','memory','microphone','audioin','fdv','ftp','offload','shm','exec','fp','platform','klog','kernel','agc','videoout','libc','libufs']
for(const mod of modules) {
  const file=mod==='libufs'?'libufs/libufs.h':mod==='audioin'?'include/ps5/audioin.h':'platform/include/ps5platform/'+mod+'.h'
  const root=tree(file,'c')
  const items=cHeaders[mod]=[]
  for(const n of find(root,'struct_specifier')) {
    if(!n.field('body')||!n.field('name')) continue
    const type=n.parent().kind()==='type_definition'?n.parent():n
    const alias=type.field('declarator')?.text()
    const signature=type.text().replace(/\/\*[\s\S]*?\*\//g,'').replace(/[ \t]+\n/g,'\n').replace(/\n\s*\n/g,'\n')
    items.push(entry(file,type,alias||n.field('name').text(),'struct',signature.replace(/;?$/,';')))
  }
  for(const n of find(root,'type_definition')) {
    const name=n.field('declarator')?.text()
    if(name && !n.field('type')?.field('body')) {
      items.push(entry(file,n,name.match(/\(\*(\w+)\)/)?.[1]||name,'typedef',clean(n.text())))
    }
  }
  for (const n of find(root,'declaration')) {
    const d=declarator(n)
    if(!d || !n.find({rule:{kind:'function_declarator'}})) continue
    const name=d.text()
    if(!/^\w+$/.test(name)) throw Error('declarator: '+d.text())
    if (['ps5_ftp_find_local','ps5_syscall'].includes(name)) continue
    if (mod==='kernel' && !/^sce(Kernel(GetCurrentCpu|ReadTsc|GetTscFrequency|GetSystemSwVersion)|Pthread)/.test(name)) continue
    const fn=entry(file,n,name,'fn',clean(n.text()))
    fn.impl=impl.get(name)
    if(mod==='libufs'&&fn.impl) fn.signature=fn.signature.split(name+'(')[0]+fn.impl.params+';'
    items.push(fn)
  }
}
export const cppFiles=['hello_cxx','hello_cxx23','hello_cmake'].map(dir=>{
  const file='samples/'+dir+'/main.cpp'
  const root=tree(file,'cpp')
  return {file,dir,classes:find(root,'class_specifier').map(n=>n.field('name')?.text()),
    functions:find(root,'function_definition').map(n=>entry(file,n,declarator(n).text(),'fn',clean(n.text().split('{')[0])))}
})
export const rustModules={}
for(const mod of ['lib','fs','channel','thread','time','heap','diagnostics','sync','sys']) {
  const file=mod==='sys'?'rust/ps5-sys/src/lib.rs':'rust/ps5-platform/src/'+mod+'.rs'
  const root=tree(file,'rust')
  const items=rustModules[mod]=[]
  for(const kind of ['struct_item','enum_item','type_item','const_item','function_item','function_signature_item']) {
    for(const n of find(root,kind)) {
      const owner=n.ancestors().find(a=>a.kind()==='impl_item')
      const type=owner?.field('type')?.text().split('<')[0]
      const trait=owner?.field('trait')?.text()
      if(!n.text().startsWith('pub ')&&!trait) continue
      if(n.ancestors().some(a=>a.kind()==='mod_item'&&a.field('name')?.text()==='tests')) continue
      const name=(type?type+'::':'')+n.field('name').text()
      const sig=kind==='function_item'?clean(n.text().split('{')[0]):n.text()
      const item=entry(file,n,name,kind,sig)
      item.trait=trait
      if(['Mode','Pthread','CLOCK_MONOTONIC','try_buffer','try_resize_buffer'].includes(name)) item.condition=n.prev()?.text()
      items.push(item)
    }
  }
}

export const internalC=[], internalRust=[]
for(const f of readdirSync('../platform/src').sort().filter(f=>f.endsWith('.c')&&!f.startsWith('probe'))) {
  const file='platform/src/'+f
  for(const n of find(tree(file,'c'),'struct_specifier')) {
    const name=n.field('name')?.text()
    if(!name||!n.field('body')) continue
    internalC.push(entry(file,n,name,'struct',n.text().replace(/\/\*[\s\S]*?\*\//g,'').replace(/[ \t]+\n/g,'\n')+';'))
  }
}
for(const path of ['template/src/app','suite/src/lib','suite/src/directory','suite/src/file_ops',
    'suite/src/interop','suite/src/memory','probe/src/heap','probe/src/allocation']) {
  const file='rust/'+path+'.rs'
  const root=tree(file,'rust')
  for(const kind of ['struct_item','enum_item','function_item']) {
    for(const n of find(root,kind)) {
      const owner=n.ancestors().find(a=>a.kind()==='impl_item')
      const type=owner?.field('type')?.text().split('<')[0]
      const name=n.field('name').text()
      if(kind==='function_item'&&!type&&!(path==='template/src/app'&&name==='run')) continue
      const sig=kind==='function_item'?clean(n.text().split('{')[0]):n.text()
      internalRust.push(entry(file,n,type?type+'::'+name:name,kind,sig))
    }
  }
}
