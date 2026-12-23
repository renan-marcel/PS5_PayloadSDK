# Investigação — memória direta com total zero no payload

Revisão analisada: `c8ad50d`. Data: 2026-12-23.

> **Atualização, v1.7.0.** Os testes T3 e T4 foram executados no console em 23/12/2026, firmware 13.60, e confirmaram a conclusão principal.
>
> - **Total direto em um título:** 12.884.901.888 bytes, com 12.882.804.736 livres em uma faixa.
> - **`/user/temp` no título:** não existe (errno 2). `/app0` e `/download0` aceitam escrita.
> - **Suíte nativa:** 195 de 195 (`JKrGYq`). **Payload:** 189 aprovadas e seis N/A (`HOVcuk`).
> - **Problemas 1 e 2 da seção 5:** corrigidos. Os demais e os testes T2 e T5 continuam em aberto.
>
> **Depois da v1.7.0.** O T1 rodou no console em 23/12/2026, firmware 13.60, sem aplicação aberta. O resultado bruto está em [`payload.txt`](../platform/evidence/probe-2026-12-23-payload/payload.txt).
>
> - **Total:** 0. **Maior faixa livre, consultada sem limite de busca:** 54 MiB.
> - **Alocação comum:** funciona com blocos de 64 KiB e 2 MiB, com fim da busca 0 ou `INT64_MAX`. É ela que atende a suíte em payload.
> - **`ForApp`:** recusada com `0x80020002`.
> - **Problema 3 da seção 5:** corrigido. O simulador separa título, payload e processo auxiliar. O problema 5 não exige mudança: fim da busca 0 não limita a alocação.
> - **Decisão do projeto:** manter esse comportamento. O payload usa a memória direta pequena que o sistema oferece. Quem precisa da memória direta completa roda como título (`eboot.bin`).
> - **API da seção 6:** implementada na v1.7.1 como `ps5_memory_info_query` em C e `diagnostics::memory_info()` em Rust. Ela difere do esboço em dois pontos. O total e as faixas são respostas separadas, porque o payload tem faixas livres mesmo com total 0. O campo `struct_size` saiu, porque a biblioteca é estática e acompanha os cabeçalhos.
> - **Medição da API no 13.60:** em payload, total 0 e 58.556.416 bytes livres em duas faixas. Em título, total de 12.884.901.888 e 12.882.804.736 livres. Os resultados brutos estão em [`memory-info-2026-12-23`](../platform/evidence/memory-info-2026-12-23/). Os problemas 6 e 7 da seção 5 ficam resolvidos na API nova. As funções antigas mantêm o contrato.
>
> O texto abaixo é o original, escrito antes dessas medições.

Nada foi executado no console durante esta investigação e nenhum código do SDK foi alterado. As afirmações se dividem em **[fato]** (observado em código, CSV ou teste), **[relato]** (medição de terceiros, em outro console) e **[hipótese]**.

## 1. Conclusão

1. **O zero é uma resposta do sistema para um processo que não foi iniciado como aplicação.** Não encontrei erro de assinatura, ABI ou conversão no SDK que o explique.
2. **Total zero não significa que não há memória direta.** No próprio relatório `RSJMiO`, a suíte alocou e mapeou memória direta no mesmo processo em que o total era zero (seção 3). O rótulo `UNSUPPORTED DIRECT MEMORY` está errado: o que falta é o *tamanho do pool*, não a alocação.
3. **As etapas 136–140 só podem ser validadas em um título nativo.** Em um payload não há total positivo para validar.
4. **O título atual provavelmente não chega a 195/195 nem grava o CSV.** A suíte escreve em `/user/temp`, e a documentação do SDK diz que um título só enxerga `/app0` e `/download0`. Isso precisa ser corrigido antes da execução nativa.

## 2. Causa raiz

### Cadeia observada

| Passo | Evidência | Tipo |
| --- | --- | --- |
| O PS5Launcher envia `suite.elf` à porta 9021 | `ps5launcher/src/platform_ps5.c:51` | fato |
| O elfldr cria um processo novo, chama `sys_budget_set(0)` (syscall `0x23b`) e executa `SceSpZeroConf` | [elfldr.c](https://github.com/ps5-payload-dev/elfldr/blob/569a642092ede64a5fc15f5f859d810bc20fe6e3/elfldr.c#L564-L600) em `569a642` | fato (código público; a versão instalada no console não foi identificada) |
| A consulta devolve exatamente 0, não um erro negativo | 6 relatórios completos, da v1.3.0 à v1.6.0 | fato |
| Outro payload, firmware 11.60, também recebe 0 | [AnyPS5 #31101](https://github.com/boykopovar/AnyPS5/pull/31101) | relato |
| Títulos recebem 12 GiB | tabela da seção 4 | relato |

### Hipóteses

| Hipótese | A favor | Contra | Confiança |
| --- | --- | --- | --- |
| **H1.** O total é uma configuração da aplicação, e um payload não tem uma | Payloads dão 0 e títulos dão 12 GiB. O valor muda com o `param.json`. Uma [análise do libkernel 13.42](https://github.com/boykopovar/AnyPS5/pull/10809#issuecomment-6420166824) descreve um ioctl do dispositivo dmem precedido da leitura de `kern.app.memconf` | Não foi medido no nosso console em um título | Alta |
| **H2.** `sys_budget_set(0)` é, sozinho, a causa | É a explicação do [PS5LM](https://github.com/KaneQuah/PS5LM/blob/6729b4acbaf65e23b2e8bc8708b2acba524a7aa8/docs/CONSOLE.md). A chamada existe | O PS5LM leu no orçamento 0 um recurso de 688 MiB que atribui à memória direta do sistema. Se o total viesse desse limite, não seria 0 | Média: contribui para o contexto, mas não está isolada de H1 |
| **H3.** Defeito no SDK (tipo, sinal, ABI) | — | `int64_t` ↔ `i64`; estrutura de 40 bytes conferida em C e Rust; o mesmo zero aparece em sondas independentes | Descartada na prática |
| **H4.** Pool esgotado | — | Esgotamento daria total positivo com zero livre | Descartada para o total |
| **H5.** Particularidade do firmware 13.60 | — | Também ocorre no 11.60 | Baixa |

H1 e H2 levam à mesma decisão prática: o SDK não deve tentar mudar o orçamento do processo. Isso exigiria alterar privilégios, o que está fora dos requisitos.

## 3. O payload aloca memória direta mesmo com total zero

Prova a partir do código e do CSV local, que foi lido:

1. O alocador global da suíte usa `Ps5Heap`, que chama `ps5_heap_memalign` (`rust/ps5-platform/src/heap.rs`). Esse caminho devolve `NULL` em caso de falha e **não recorre à libc**.
2. O heap só obtém páginas por `ps5p_heap_map` → `ps5p_allocate_direct` → `sceKernelMapDirectMemory` (`platform/src/heap.c`).
3. A etapa 7 falha se `mapped_bytes == 0` (`rust/suite/src/lib.rs:108`), e esse contador só cresce depois de um mapeamento direto bem-sucedido.
4. Em `RSJMiO`, a etapa 7 e as etapas de heap 3, 22–26, 57, 66 e 67 estão `ok`, enquanto a 136 registra total zero.

Logo, pelo menos um segmento de 2 MiB foi alocado e mapeado. **Não se sabe** se quem atendeu foi `sceKernelAllocateDirectMemory` ou `sceKernelAllocateDirectMemoryForApp`: o SDK não registra isso.

### As fontes parecem se contradizer

| Fonte | Pedido | Resultado |
| --- | --- | --- |
| Suíte, 13.60 | segmento de 2 MiB, fim da busca = 0 | sucesso (fato) |
| AnyPS5 #31101, 11.60 | 2 MiB, fim = `INT64_MAX`, tipo 3 | chamada comum: 0 (sucesso). `ForApp`: `0x80020002` |
| PS5LM, 13.60 | **256 MiB**, fim = 0, tipos 12 e 0 | `0x80020023` |
| Commit [c32d2be](https://github.com/mihawk-99/PS5_PayloadSDK/commit/c32d2be70ce5f9d299b4d9488842ed47e6060abe), PS5 Pro 10.01 | processo auxiliar do Wine, tratado como payload | comum recusada, `ForApp` atende |

**[hipótese, confiança média]** O tamanho explica a diferença. O PS5LM leu 688 MiB de limite e 632 MiB em uso, o que deixa cerca de 56 MiB: 2 MiB cabem e 256 MiB não. A conclusão "none" do PS5LM vale para blocos grandes. `ForApp` provavelmente depende de haver uma aplicação aberta, o que explicaria o `ENOENT`.

Por isso, o sucesso ou a falha da alocação **não permite concluir nada** sobre a consulta de tamanho, e vice-versa. Se a hipótese estiver certa, a memória obtida assim vem de um pool pequeno do sistema e não serve para recursos de GPU.

## 4. Valores medidos por terceiros

| Contexto | Console e firmware | Direta | Flexível | Origem |
| --- | --- | --- | --- | --- |
| Título RetroArch | 12.09 | 12 GiB; 11,94 livres | 448 MiB; 403 livres | `platform/evidence/probe-2026-09-25/base.txt` |
| Gran Turismo 7 | 13.40 | 12 GiB | não informado | [AnyPS5 #10809](https://github.com/boykopovar/AnyPS5/pull/10809) |
| Título PS5LM | Slim 13.60 | 12,00 GiB; 11,44 com flexível de 1 GiB | 448 MiB (padrão) ou 1 GiB | PS5LM |
| Título PS5_Proton | Pro 10.01 | cai de `0x300000000` para `0x2dc000000` com flexível de 1 GiB | 1 GiB | `PS5_VulkanTemplate`, `title-packaging.md` |
| Payload PS5LM | Slim 13.60 | 0 | 8,00 GiB; 7,97 livres | PS5LM |

No PS5LM, os valores do payload e de 12 GiB são apresentados como medidos. "4 a 5 GiB utilizáveis" é recomendação. Os 12,44 GiB são a soma de direta e flexível, coerente com 12 GiB + 448 MiB.

**Do nosso console só há a medição do zero.** O CSV não guarda os valores da memória flexível, que aparecem apenas na notificação. O log `check-driver-cache.log`, que mostra 12 GiB, vem de execução no PC e não é evidência.

## 5. Revisão do código

### Correto

- Assinaturas coerentes com o uso em PS5_Vulkan, PS5_Mesa e nas sondas externas. Não encontrei documentação oficial pública para confirmá-las.
- `ps5_memory_stats` e `MemoryStats`: 40 bytes, `free_ranges` no deslocamento 32, 4 bytes finais de preenchimento.
- O percurso das faixas trata fragmentação, intervalo vazio (`0x8002000c`), resposta fora do intervalo e pilha limitada. `test_memory.c` passou nesta revisão.

### Problemas

| # | Local | Problema | Gravidade |
| --- | --- | --- | --- |
| 1 | `rust/suite/src/*.rs`, `/user/temp` | Caminho provavelmente ausente no título: falhariam as etapas de arquivo **e** a gravação do CSV | Bloqueia a validação nativa |
| 2 | `rust/suite/src/extension.rs:50` | A etapa 182 "DIRECT CAPABILITY" devolve `ok` quando o recurso está indisponível. No CSV ela aparece aprovada sem comprovar nada | Alta |
| 3 | `platform/tests/host_kernel.c:92` | O modo payload simulado informa 16 GiB, e o console informa 0 | Alta |
| 4 | `rust/suite/read_suite.py:243` | Relatório com N/A termina com código 0; o CSV não traz total bruto, flexível nem códigos de retorno | Média |
| 5 | `platform/src/placement.c:30-37` | Usa o total como fim da busca, que vira 0 no payload. Funciona no console, mas por comportamento não documentado. O erro de `ForApp` é descartado | Média |
| 6 | `platform/src/memory.c:20-25` | Com total zero, a memória flexível nem é consultada. Se essa consulta falhar, o campo fica 0, igual a "zero livre" | Média |
| 7 | `platform/src/memory.c:35-48` | Erro do kernel, resposta inválida e limite de 8192 consultas viram o mesmo `false` | Média |
| 8 | `rust/suite/directory.c`, `flex_probe` | Os testes 186–192 comprovam `mmap` anônimo, não o uso da memória flexível. Falta comparar o contador antes, durante e depois | Média |
| 9 | `platform/src/memory.c:38` | Conta faixas em 16 KiB, mas a camada aloca em 64 KiB: `free_bytes` pode incluir espaço não alocável | Baixa |

**Experimento do problema 3**, em cópia temporária no Docker: ao fazer o simulador devolver total 0 em modo payload, "a payload's refused plain allocation is served through ForApp" e "with ForApp refused as well, libc serves it" deixam de passar. O resultado cai de 322 para 320 em 323. A falha que já existia sem a mudança parece ser a de `sysconf`, ligada ao número de CPUs do contêiner. Não confirmei essa atribuição.

### A política atual pode ocultar uma regressão?

Sim. Ela aceita qualquer zero em um payload. Um stub que devolvesse 0 passaria como N/A, e a etapa 182 ficaria verde. O perfil vem da compilação, então um título compilado sem `SUITE_NATIVE` também seria aceito.

## 6. Proposta

### Alternativas

| Alternativa | Avaliação |
| --- | --- |
| Validar 136–140 em título nativo e corrigir a semântica no payload | **Recomendada** |
| Estimar o total no payload (12 GiB, 688 MiB ou soma de alocações) | Rejeitada: apresentaria estimativa como medição |
| Descobrir o total alocando até falhar | Rejeitada: disputa memória com o sistema |
| Alterar o orçamento do processo | Rejeitada: fora dos requisitos |
| Manter só a reclassificação da v1.6.0 | Insuficiente: não resolve e rotula errado |

### API aditiva em C, C++ e Rust

As funções existentes permanecem iguais. O esboço abaixo não foi compilado.

```c
enum ps5_memory_status {
   PS5_MEMORY_OK = 0,          /* total > 0 e faixas lidas; zero livre é válido */
   PS5_MEMORY_NO_POOL = 1,     /* total == 0: tamanho não atribuído ao processo */
   PS5_MEMORY_SIZE_ERROR = 2,  /* total < 0 */
   PS5_MEMORY_RANGE_ERROR = 3, /* o kernel recusou a consulta de faixas */
   PS5_MEMORY_INCOMPLETE = 4,  /* limite de consultas atingido */
   PS5_MEMORY_INVALID = 5      /* resposta incoerente */
};

struct ps5_memory_info {
   uint64_t struct_size;       /* preenchido por quem chama */
   int64_t  direct_total;      /* valor bruto */
   uint64_t direct_free, direct_largest;
   uint64_t flexible_configured, flexible_available;
   uint32_t direct_ranges;
   int32_t  direct_status;     /* enum ps5_memory_status */
   int32_t  range_result;      /* código bruto do kernel */
   int32_t  flexible_configured_result, flexible_available_result;
   uint32_t reserved;
};

bool ps5_memory_info_query(struct ps5_memory_info *info);
```

Em Rust, `memory_info()` devolveria essa leitura com `direct: Result<DirectStats, DirectError>` e `flexible: Result<FlexibleMemory, Error>` independentes. `DirectError::NoPool` documentaria que a alocação ainda pode funcionar.

### Mudanças na suíte (IDs preservados)

1. Escolher a raiz de arquivos por perfil: `/user/temp` no payload e `/app0` no título, como já fazem os títulos Rust do PS5_Vulkan. Ajustar as permissões para leitura por FTP, porque `mkdtemp` cria o diretório com 0700.
2. Trocar o motivo para `DIRECT POOL SIZE N/A`. A etapa 182 passa a `unsupported` nesse caso. O leitor deve continuar aceitando relatórios antigos.
3. Gravar em arquivo separado, `memory.csv`, os valores e códigos brutos, sem alterar o cabeçalho de `report.csv`.
4. Adicionar `--require-profile native` e `--strict` ao leitor, para que N/A reprove quando a validação nativa for exigida.
5. Fazer o simulador devolver total 0 em modo payload.

O problema 5 da tabela (`placement.c`) **não deve ser alterado ainda**. O fim de busca 0 funciona no console, e só a sonda T1 dirá se `INT64_MAX` é melhor.

## 7. Plano de testes

### Simulados e inspeção

| Caso | Payload | Nativo |
| --- | --- | --- |
| Total zero, flexível válida | 136–140 e 182 N/A | 136 falha, 137–140 puladas |
| Total positivo, zero livre | 136–140 `ok` | 136–140 `ok` |
| Total negativo | 136 falha | 136 falha |
| Erro na consulta de faixas | 136 falha, com código bruto | 136 falha, com código bruto |
| Limite de consultas | 136 falha, `INCOMPLETE` | 136 falha, `INCOMPLETE` |
| Flexível inválida, total zero | 136 e 183 falham | 136 e 183 falham |
| Flexível inválida, total positivo | 136–140 `ok`, 183 falha | 136–140 `ok`, 183 falha |
| Leitura válida | `ok` | `ok` |

### Hardware

| Teste | O que faz | Resultado esperado | Interromper se |
| --- | --- | --- | --- |
| **T1.** Sonda payload | Lê total e flexível. Depois, um bloco de **64 KiB** por vez, sempre liberado: comum com fim 0, comum com `INT64_MAX`, `ForApp` com cada fim | Total 0 e ao menos uma alocação com sucesso | Falhar uma liberação, ou surgir retorno não previsto |
| **T2.** T1 com uma aplicação aberta | Repete com aplicação em execução | `ForApp` muda de `ENOENT` para sucesso, se a hipótese estiver certa | A aplicação apresentar instabilidade |
| **T3.** Título mínimo | Só lê os contadores e grava em `/app0` | Total próximo de 12.884.901.888 | O título não iniciar ou não gravar: não executar T4 |
| **T4.** Suíte nativa | 195 etapas, modo agrupado | Ver seção 8 | 136 falhar: guardar os códigos e não repetir sem mudança |
| **T5.** Controle do título | Só muda `kernel.flexibleMemorySize` para 1 GiB | Direta cai cerca de 576 MiB | O sistema recusar o `param.json` |

T5 é a verificação independente: se o total acompanhar a mudança, o contador reflete a configuração real, e não uma constante. O registro `DMEM size` do klog serve de segunda fonte.

T1 confirma diretamente que tamanho e alocação são respostas independentes. **T3 é o teste de menor risco que resolve a pergunta principal**, sobre as etapas 136–140: apenas lê contadores.

## 8. Critérios de aceitação

**195/195 no perfil nativo é plausível, mas não está demonstrado.** Total positivo em título é bem sustentado. O que falta é corrigir o caminho de arquivos e executar. `PPSA99516` não aparece na lista de títulos do PS5Launcher, portanto ainda precisa ser instalado.

| Perfil | Critério |
| --- | --- |
| `native` | 195 `ok`, zero N/A, `memory.csv` com total positivo e `range_result` 0, revisão igual à compilada, firmware registrado |
| `payload` | 189 `ok`, 6 N/A (136–140 e 182), zero falhas, total bruto 0 registrado, flexível válida |
| `host` | 195 `ok`, mais todos os cenários simulados acima |

Com a correção da etapa 182, o payload passa de 190 para 189 aprovações. É uma correção do relatório, não uma regressão.

## 9. Impacto nos outros projetos

- **PS5_Vulkan.** Em payload, `ps5vk_physical_device.c:319` informaria um heap de tamanho 0 e `ps5vk_memory.c:50` recusaria toda alocação. Recusar é adequado. Convém falhar já na criação do dispositivo, com mensagem clara, e manter o título como único contexto suportado.
- **PS5_Mesa.** `radv_ps5_memory_pool_bytes()` e `radv_ps5_memory_available_bytes()` devolvem 0. A contagem por blocos de 2 MiB do Mesa atende melhor à GPU que `largest_bytes` e deve continuar no driver.
- **Compartilhar** a consulta (`ps5_memory_info_query`) e a alocação com posse explícita (endereço físico, tamanho, origem). **Não compartilhar** a política de GPU: tipos, alinhamento e janela de endereços.
- **Manter alocadores separados.** Para GPU e saída de vídeo, só memória direta, sem recorrer à flexível em silêncio. Para CPU em título, o heap direto atual. Para CPU em payload, direta em blocos pequenos e flexível para volumes grandes.

O `Ps5Heap` do Rust depende do pool descrito na seção 3 e não tem alternativa. Se esse pool for pequeno como a hipótese indica, um programa Rust em payload que precise de centenas de MiB falhará. Oferecer um alocador opcional sobre `mmap` é o ganho mais concreto para payloads.

## 10. Roadmap sugerido (v1.7.0)

1. Raiz de arquivos por perfil e `memory.csv`.
2. Simulador com total zero, rótulo novo e etapa 182 corrigida.
3. T3 e T1 no console.
4. `ps5_memory_info_query` e `memory_info()`.
5. T4 e T5, com CSV nativo arquivado.
6. Alocador flexível opcional em Rust.
7. Adoção da consulta por PS5_Vulkan e PS5_Mesa.

## 11. Respostas diretas

| # | Resposta |
| ---: | --- |
| 1 | Direta: blocos físicos alocados e mapeados explicitamente. Flexível: páginas do sistema para `mmap` anônimo e libc |
| 2 | Título: total fixo dividido pelo `param.json`. Payload: orçamento 0, definido pelo elfldr |
| 3 | Observado apenas em processos iniciados como payload |
| 4 | Nenhuma diferença reproduzível nas fontes: zero em payload no 11.60 e no 13.60; 12 GiB em títulos do 10.01 ao 13.60 |
| 5 | Decisiva: é o que separa os dois grupos de medições |
| 6 | Configurada: total. Disponível: soma das faixas. Alocável: só uma alocação real responde |
| 7–10 | Sem defeito encontrado (seção 5) |
| 11 | Sim, com as ressalvas 7 e 9 da seção 5 |
| 12 | Só em parte: não separa erro, resposta inválida e limite de consultas |
| 13 | Registrar valores brutos, exigir o perfil esperado e reprovar N/A no modo estrito |
| 14 | Sim |
| 15 | `kernel.flexibleMemorySize`, de 2 MiB a 1 GiB. O PS5LM relata também os blocos `amm` e `kernel` de tabelas de páginas |
| 16–18 | T1 a T5. Mesmo console, firmware, revisão e modo; muda só o contexto |
| 19–23 | Seção 9 |

## 12. Questões abertas

| Questão | Teste |
| --- | --- |
| Qual total o nosso console informa a um título? | T3 |
| `/user/temp` existe no sandbox do título? | T3, tentando abrir o caminho |
| Qual das duas funções atende o heap no payload? | T1 |
| `ForApp` depende de uma aplicação aberta? | T1 e T2 |
| O pool do payload tem mesmo cerca de 56 MiB livres? | Não testar por esgotamento. Registrar como desconhecido |

## 13. Verificações e limites desta investigação

- Lidos: os CSVs locais, o código das camadas citadas, elfldr, a documentação e a sonda do PS5LM e os relatos do AnyPS5.
- Executados: `test_memory.c` (passou), testes de plataforma no Docker (322 de 323) e o leitor sobre `RSJMiO` (válido, 190 `ok`, 5 N/A).
- Não executados: a suíte Rust completa no Docker e `test_reports.py`, cujos 6 testes foram pulados por dependerem de relatórios gerados por ela.
- AnyPS5 e PS5LM são projetos da comunidade, e parte dos relatos do AnyPS5 foi produzida com auxílio de IA.
