import {readFileSync,mkdirSync,writeFileSync} from 'node:fs'
import {cHeaders as c,cppFiles,internalC,internalRust,rustModules as rust} from './symbols.mjs'

const notes=new Map()
for(const file of ['rust','platform','compat','internal']) {
  for(const line of readFileSync(file+'.txt','utf8').trim().split(/\r?\n/)) {
    const [key,...words]=line.split(' ')
    if(notes.has(key)||!words.length) throw Error('Contrato inválido ou repetido: '+key)
    notes.set(key,words.join(' '))
  }
}
const used=new Set()
function contract(mod,n) {
  const key=n.name==='HeapStats'||(n.name==='ps5_heap_stats'&&n.kind==='struct')?'struct.ps5_heap_stats':
    (n.name==='Error'||(mod==='fs'&&n.name==='rename'))?mod+'.'+n.name:n.name
  if(!notes.has(key)) throw Error('Contrato ausente: '+key)
  used.add(key)
  return notes.get(key)
}
const link=n=>'https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/'+n.file+'#L'+n.line
const pages=[]
const update=process.argv.includes('--write')
function page(id,title,body) {
  const file='Docs/API/'+id+'.md'
  const data='# '+title+'\n\n[Referência do SDK](../Referencia.md)\n\n'+body.trim()+'\n'
  if(update) {
    mkdirSync('../Docs/API',{recursive:true})
    writeFileSync('../'+file,data)
  } else if(readFileSync('../'+file,'utf8').replaceAll('\r\n','\n')!==data) {
    throw Error('Atualize '+file+' com npm --prefix website run reference')
  }
  pages.push(['Referência','api-'+id,title,file])
}
function describe(n,lang,title,description) {
  const source=n.impl?' · [Implementação]('+link(n.impl)+')':
    lang==='c'&&n.kind==='fn'?' · Declaração sem corpo local identificado':''
  const attr=n.trait?' · Trait `'+n.trait+'`':''
  const code=(n.condition?n.condition+'\n':'')+n.signature
  // Format field and argument references without interpreting them as Markdown.
  const identifiers=new Set(code.match(/[a-zA-Z_][a-zA-Z_0-9]+/g))
  const prose=description.replace(/\b[a-zA-Z_][a-zA-Z_0-9]+\b/g,
    word=>word.length>1 && identifiers.has(word)?'`'+word+'`':word)
  return '### `'+title+'`\n\n```'+lang+'\n'+code+'\n```\n\n'+prose+
    '\n\n[Fonte · '+n.file+' L'+n.line+']('+link(n)+')'+source+attr+'\n\n'
}
function section(mod,items,label,isRust=false) {
  if(!items?.length) throw Error('Módulo vazio: '+mod)
  let s='## '+label+'\n\n'
  for(const n of items) {
    const prefix=n.kind==='struct'&&!n.signature.startsWith('typedef')?'struct ':isRust && !['lib','sys'].includes(mod)?mod+'::':''
    s+=describe(n,isRust?'rust':'c',prefix+n.name,contract(mod,n))
  }
  return s
}
const cs=(...mods)=>mods.map(m=>section(m,c[m],m+'.h')).join('')
const rs=(...mods)=>mods.map(m=>section(m,rust[m],m==='lib'?'ps5_platform':m==='sys'?'ps5_sys':'ps5_platform::'+m,true)).join('')
page('rust','Rust · Aplicação','A crate `ps5-platform` funciona em `no_std`. O módulo heap reexporta [HeapStats](ffi.md).\n\n'+rs('lib','heap','fs','diagnostics'))
page('concorrencia','Rust · Tempo e concorrência','As filas armazenam valores por cópia. O prazo começa com a leitura do relógio. A primeira tentativa ocorre mesmo com prazo zero. As novas tentativas pedem pausas de até 1 ms.\n\n'+rs('time','thread','channel','sync'))
page('ffi','Rust · Interface C','Em `ps5-sys`, as funções externas pertencem a blocos `extern "C"` e exigem `unsafe`. Garanta ponteiros válidos, tamanhos compatíveis e tempo de vida suficiente. Confira o alvo em `cfg` antes de comparar layouts.\n\n'+rs('sys'))
let cpp='Os três programas usam funções livres. `std::vector` possui os elementos e oferece os iteradores `begin()` e `end()`. `std::thread` representa a execução concorrente. `join()` espera o fim da tarefa. Depois da espera, `joinable()` retorna `false`.\n\n'
for(const sample of cppFiles) {
  if(sample.classes.length||sample.functions.map(n=>n.name).join()!=='task,main') throw Error('Revise '+sample.file)
  cpp+='## '+sample.dir+'\n\n'
  const task=sample.dir==='hello_cxx23'?
    'Recebe uma visão emprestada std::string_view. O exemplo ignora prefix, ordena o vetor com std::ranges::sort e imprime 1 2 3 4 5 com for_each e print. Captura o inteiro 1337.':
    'Recebe uma cópia de std::string em prefix. Ordena o vetor entre begin() e end(), imprime o prefixo e 1 2 3 4 5 com cout. Captura o inteiro 42.'
  cpp+=describe(sample.functions[0],'cpp','task',task)
  cpp+=describe(sample.functions[1],'cpp','main','Imprime a saudação, inicia std::thread com task e o nome do arquivo, chama join() e retorna zero.')
}
page('cpp','C++ · Exemplos',cpp)
page('memoria','C · Memória','As funções diretas do heap podem retornar NULL. Não misture alocadores. As operações de memória compartilhada com retorno inteiro usam zero para sucesso.\n\n'+cs('heap','memory','shm','exec'))
page('audio','C · Captura de áudio','Use a interface de microfone para gerenciar fila, sincronização e descarte. AudioIn declara as chamadas do serviço externo.\n\n'+cs('microphone','audioin'))
page('io','C · Arquivos e fluxos','FDV suspende arquivos ociosos para reduzir o uso de descritores. O fluxo de escrita assíncrona tem fila própria. O aceite na fila antecede a confirmação de gravação.\n\n'+cs('fdv','offload','ftp'))
page('video','C · Vídeo e AGC','Os cabeçalhos descrevem interfaces externas. Verifique o código de retorno do serviço antes de consultar os parâmetros de saída.\n\n'+cs('videoout','agc'))
page('sistema','C · Diagnóstico e CPU',cs('platform','klog','fp','kernel'))
const split=c.libc.findIndex(n=>n.name==='ps5_newlocale')
page('libc','C · Compatibilidade POSIX','As substituições têm limites próprios. Verifique em especial as respostas simuladas de espaço em disco e os serviços indisponíveis.\n\n'+section('libc',c.libc.slice(0,split),'libc.h · Sistema e arquivos'))
page('texto','C · Texto e runtime','As variantes de localidade usam as convenções de C. As capacidades de cadeias largas são dadas em elementos quando indicado pela função.\n\n'+section('libc',c.libc.slice(split),'libc.h · Localidade e suporte'))
page('ufs','C · libufs','O primeiro argumento das operações de disco é o contexto uufsd. Os nomes de parâmetros omitidos no cabeçalho vêm das definições locais. Escritas modificam a imagem. Teste com cópias descartáveis.\n\n'+cs('libufs'))
for(const [id,title,items,lang] of [
  ['internos','C · Estruturas internas',internalC,'c'],
  ['suite','Rust · Suíte e template',internalRust,'rust']
]) {
  let body='Tipos auxiliares da implementação ou dos exemplos. Podem mudar sem aviso.\n\n'
  let file
  for(const n of items) {
    if(n.file!==file) body+='## '+(file=n.file)+'\n\n'
    body+=describe(n,lang,n.name,contract('app',n))
  }
  page(id,title,body)
}
for(const key of notes.keys()) if(!used.has(key)) throw Error('Contrato sem símbolo: '+key)
console.log('Declarações C, Rust e funções C++ por exemplo:',Object.values(c).flat().length,Object.values(rust).flat().length,cppFiles.map(s=>s.functions.length))
export default pages
