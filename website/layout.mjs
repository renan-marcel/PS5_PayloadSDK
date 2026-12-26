const arrow='<span aria-hidden="true">↗</span>'
const logo='<a class="brand" href="index.html"><img src="mark.svg" width="36" alt="">PS5 Payload SDK</a>'
export function home(repo,version) {
  const cards=[
    ['rust','Rust','Crie um projeto externo com Cargo e escolha entre pilha e heap.','{ }'],
    ['plataforma','C e C++','Configure o ambiente de compilação e explore os exemplos nativos.','C++'],
    ['testes','Suíte de testes','Busque uma etapa pelo nome ou número e interprete o resumo.','✓'],
    ['arquitetura','Arquitetura','Localize as bibliotecas, os headers e as ferramentas do SDK.','◇'],
    ['audio','Áudio e microfone','Consulte a API de captura e os limites verificados no console.','≋'],
    ['v172','Versões e migração','Veja como atualizar para a v1.7.2, baixar PPSA99516.zip e verificar os pacotes.','↗']
  ]
  const fwGroups=[
    ['14.xx','14.00 · 14.10 · 14.20 · 14.22 · 14.23 · 14.40 · 14.42','Novo na v1.7.2',true],
    ['13.xx','13.00 · 13.20 · 13.40 · 13.42 · 13.60','Validado em console',false],
    ['10.xx – 12.xx','10.00–10.60 · 11.00–11.60 · 12.00–12.70','16 builds',false],
    ['7.xx – 9.xx','7.00–7.61 · 8.00–8.60 · 9.00–9.60','15 builds',false],
    ['4.xx – 6.xx','4.00–4.51 · 5.00–5.50 · 6.00–6.50','12 builds',false],
    ['1.xx – 3.xx','1.00–1.14 · 2.00–2.70 · 3.00–3.21','20 builds',false]
  ]
  return `<section class="hero"><div class="wrap intro"><div>
    <a class="badge" href="v172.html"><i></i> Rust SDK ${version} <span>·</span> FW 1.00–14.42</a>
    <h1>PS5 Payload SDK</h1>
    <p>Desenvolva aplicações homebrew para PS5 (FW 1.00–14.42, incluindo toda a linha 14.x) em Rust, C e C++. Compile com Docker, consulte as APIs e valide seu projeto com a suíte de 195 testes.</p>
    <div class="actions"><a class="primary" href="inicio.html">Primeiros passos <span>→</span></a><a href="${repo}/releases/tag/${version}">Baixar ${version} ${arrow}</a><a href="#firmwares">Firmwares 14.x ↓</a></div>
  </div><img src="layers.svg" alt="Camadas do SDK, da aplicação Rust à plataforma C" width="420" height="304"></div></section>
  <div class="wrap portal"><h2>Guias e referências</h2><div class="cards">
    ${cards.map(([id,title,body,icon])=>`<a href="${id}.html"><div class="symbol">${icon}</div><h3>${title}<span>→</span></h3><p>${body}</p></a>`).join('')}
  </div>
  <section class="fw-compat" id="firmwares">
    <div class="fw-head">
      <div>
        <h2>Firmwares compatíveis (1.00 – 14.42)</h2>
        <p>Os offsets de kernel em <a href="${repo}/blob/main/crt/kernel.c"><code>crt/kernel.c</code></a> cobrem <strong>75 versões oficiais</strong> do PS5 — incluindo os novos firmwares <strong>14.23</strong>, <strong>14.40</strong> e <strong>14.42</strong> da <a href="v172.html">${version}</a>.</p>
      </div>
      <a class="fw-cta" href="${repo}/releases/tag/${version}">Baixar suite.elf + PPSA99516.zip ${arrow}</a>
    </div>
    <div class="fw-grid">
      ${fwGroups.map(([family,list,tag,isNew])=>`<div class="fw-card${isNew?' fw-card-new':''}"><div class="fw-card-top"><strong>${family}</strong><span class="fw-tag">${tag}</span></div><code>${list}</code></div>`).join('')}
    </div>
  </section>
  <section class="api"><div><h2><a href="referencia.html">Referência do SDK →</a></h2><p>Consulte as interfaces C, C++ e Rust ou abra o Rustdoc ${version}.</p></div>
  <a href="api/ps5_platform/index.html">ps5-platform ${arrow}</a><a href="api/ps5_sys/index.html">ps5-sys ${arrow}</a></section>
  <section class="status"><h2>Validação no console</h2><p>A <a href="v172.html">v1.7.2</a> estende o SDK para FW 1.00–14.42 (adicionando 14.23, 14.40 e 14.42) e inclui o título nativo <code>PPSA99516.zip</code> na release. Na <a href="v171.html">v1.7.1</a>, a suíte passou nas 195 etapas como título nativo no firmware 13.60 (e 189 como payload, com seis indisponíveis). As 135 etapas da <a href="rc.html">v1.0.0-rc.1</a> passaram no PS5, e os <a href="exemplos.html">25 exemplos Rust</a> também foram validados. <a href="roadmap.html">Ver histórico →</a></p></section></div>`
}
export function layout({p,pages,toc,repo,version,api,esc,next,article}) {
  const isHome=p.id==='index'
  const nav=pages.map((q,i)=>(q.group!==pages[i-1]?.group?'<strong>'+q.group+'</strong>':'')+
    `<a href="${q.id}.html" ${q===p?'aria-current="page"':''}>${q.title}${q.en?'<small>EN</small>':''}</a>`).join('')+
    '<strong>API Rust</strong>'+api.map(([name,url])=>`<a href="${url}">${name} ${arrow}</a>`).join('')
  const source=repo+'/blob/main/'+p.file
  const tocItems=toc.map(({id,title})=>`<a href="#${id}">${esc(title)}</a>`).join('')
  return `<!doctype html><html lang="pt-BR"><head>
  <meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
  <title>${esc(p.title)} · PS5 Payload SDK</title><meta name="description" content="${esc(p.title)} — documentação do PS5 Payload SDK para Rust, C e C++.">
  <link rel="icon" href="mark.svg"><link rel="stylesheet" href="style.css"><script defer src="app.js"></script></head>
  <body class="${isHome?'home':'doc'}"><a class="skip" href="#main">Ir para o conteúdo</a>
  <header><div class="wrap bar">${logo}<nav><a href="inicio.html">Guias</a><a href="referencia.html">Referência</a><a href="v172.html">Versões</a></nav>
  <button class="open" aria-label="Buscar na documentação"><svg viewBox="0 0 24 24" width="18" aria-hidden="true"><circle cx="10" cy="10" r="7"/><path d="M15 15l6 6"/></svg><span>Buscar</span><kbd>Ctrl K</kbd></button>
  <a href="${repo}" class="github">GitHub ${arrow}</a><button class="menu" aria-label="Abrir navegação" aria-controls="nav" aria-expanded="false">☰</button></div></header>
  <div class="${isHome?'':'wrap grid'}"><nav id="nav" aria-label="Documentação">${nav}</nav><main id="main">
  ${isHome?article:`<div class="crumb"><a href="index.html">Início</a> / ${p.group}</div><h1>${esc(p.title)}</h1>
  <div class="meta"><a href="${source}">Ver fonte ${arrow}</a>${p.en?' · Original em inglês':''}</div>
  ${tocItems?`<details class="mobileToc"><summary>Nesta página</summary>${tocItems}</details>`:''}
  <article lang="${p.en?'en':'pt-BR'}">${article}</article>
  ${next?`<a class="next" href="${next.id}.html">Próxima página <b>${next.title} →</b></a>`:''}`}
  </main>${!isHome && tocItems?`<aside><strong>Nesta página</strong>${tocItems}</aside>`:''}</div>
  <footer><div class="wrap"><span>PS5 Payload SDK · Projeto independente de homebrew</span>
  <a href="pages.html">Manutenção</a><a href="gitflow.html">Contribuir</a><a href="${repo}/blob/main/LICENSE">Licença</a></div></footer>
  <dialog aria-label="Buscar na documentação"><form method="dialog"><input type="search" aria-label="Busca" autofocus placeholder="Busque por assunto, função ou etapa"><button>Fechar</button></form><div class="results" aria-live="polite"></div></dialog>
  </body></html>`
}
