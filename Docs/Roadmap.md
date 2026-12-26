# Roadmap do SDK Rust para PS5

A [v1.7.2](releases/v1.7.2.md) permite criar um projeto Rust `no_std`, compilar com Docker e validar o aplicativo no console (FW 1.00–14.42). A numeração acompanha o workspace Rust. O SDK C de base segue a versão upstream v0.45. Para começar, consulte os [primeiros passos](Inicio.md).

## Entregas até a v0.3.0

Nesta fase, apenas a [v0.3.0](https://github.com/renan-marcel/PS5_PayloadSDK/releases/tag/v0.3.0) foi publicada. As duas primeiras linhas descrevem marcos de desenvolvimento incorporados a ela.

| Marco | Entrega |
| --- | --- |
| v0.1.0 | Projeto inicial, Docker, bindings em ps5-sys, camada ps5-platform, exemplos e suíte única de 60 etapas |
| v0.2.0 | Reserva de buffers com tratamento de falhas, leitura exata, relógio monotônico e threads com espera pelo término |
| v0.3.0 | Integração de arrayvec, byteorder e libm, testes automatizados, documentação HTML e distribuição no GitHub |

## Cobertura das 180 etapas

| Etapas | O que verificam |
| --- | --- |
| 1–6 | Inicialização, buffers, heap, bindings, plataforma e aplicação Rust |
| 7–11 | Heap da aplicação, arquivos, threads, relógio e comunicação |
| 12–16 | Diretórios, listagem, renomeação e limpeza |
| 17–21 | Posição, sobrescrita, acréscimo, truncamento e fim do arquivo |
| 22–26 | Alinhamento, realocação, fragmentação, liberação entre linguagens e estatísticas |
| 27–41 | Texto, conversões, mutexes, semáforos e ponto flutuante |
| 42–56 | Dados binários, tempo e interoperabilidade com C |
| 57–60 | Estresse de memória, threads, arquivos e integração |
| 61–75 | Diagnóstico, recuperação e resumo com versão e tempo |
| 76–90 | Nomes, diretórios, movimentação, cópia em blocos e integridade |
| 91–105 | Canais limitados, prazos, encerramento e mensagens em ordem |
| 106–120 | Processamento e entrega de mensagens pelo modelo de aplicativo externo |
| 121–135 | Aplicação de referência, processamento em thread, dados binários e arquivo temporário |
| 136–150 | Consulta de memória e relatório da plataforma |
| 151–165 | Arquivos persistentes e diretórios privados |
| 166–180 | Sincronização em Rust e acesso compartilhado entre threads |
| 181–195 | Perfil de execução, memória flexível e diagnóstico de capacidades |

Os lotes 136–180 pertencem à v1.2.0-dev e o último à v1.6.0-dev. Em 23/12/2026, o usuário confirmou na TV a aprovação das 180 etapas no PS5 com firmware 13.60 (commit `2c9737b`).

O usuário confirmou 75/75 no PS5 com a v0.4.0-dev (4edd0a0), incluindo a integração ampliada da etapa 60. Consulte o [guia](Rust.md) e as [notas da versão estável](releases/v1.0.0.md).

## Validação e versão estável

A v0.9.0-dev passou em 100 execuções completas no Docker com pico de 65.536 bytes de alocações Rust. O usuário confirmou que as 135 etapas da [v1.0.0-rc.1](releases/v1.0.0-rc.1.md) passaram no PS5. A [v1.0.0](releases/v1.0.0.md) mantém os mesmos fontes Rust e C.

| Revisão | Evidência de validação |
| --- | --- |
| v0.5.0-dev | Etapas 76–90 confirmadas no PS5 no modo rápido (6f73121) |
| v0.6.0-dev | 15 testes unitários e 105 etapas no Docker |
| v0.7.0-dev | 120 etapas no Docker e modelo externo compilado com e sem alloc |
| v0.8.0-dev | Dez execuções das 135 etapas no Docker e 17 testes unitários |
| v1.0.0-rc.1 | 135 etapas confirmadas no PS5, incluindo os três lotes finais |
| v1.0.0 | 40 execuções completas no Docker e hashes reproduzidos em clone limpo |

Os testes funcionais foram organizados em lotes de 15. A partir da v0.9.0, o foco passou a ser a regressão completa e a estabilidade das interfaces.

| Versão | Etapas | Trabalho e critério de conclusão |
| --- | --- | --- |
| v0.4.0 | 61–75 | Diagnóstico e erros. Identificar versão e etapa no relatório, simular falhas e conferir contadores e limpeza. |
| v0.5.0 | 76–90 | Arquivos e diretórios. Testar caminhos inválidos, leituras parciais, gravação e remoção em diretório temporário isolado. |
| v0.6.0 | 91–105 | Concorrência. Validar canais limitados, prazos, encerramento coordenado e liberação de recursos. |
| v0.7.0 | 106–120 | Criar projetos externos. Compilar um aplicativo de exemplo fora da árvore do SDK e verificar configurações com e sem alloc. |
| v0.8.0 | 121–135 | Aplicação de referência. Combinar processamento em thread, dados binários e arquivos. Verificar o resultado também no PS5. |
| v0.9.0 | Regressão | [API candidata e ensaio de estabilidade](Rust.md). Conferir as 135 etapas no console, registrar versão, firmware, duração e pico do heap Rust. |
| v1.0.0-rc.1 | Aceitação | Build reproduzido a partir de um clone limpo, documentação validada e 135 etapas aprovadas no PS5. |
| v1.0.0 | Estável | Versão estável com API versionada, política de compatibilidade, guia de migração, exemplos, documentação e resultados de validação. |
| [v1.1.0](releases/v1.1.0.md) | Estável | Catálogo de 25 exemplos Rust, validação no host e pacote de exemplos com hashes. |
| [v1.2.0](releases/v1.2.0.md) | Estável | Diagnósticos, arquivos persistentes e sincronização. Suíte de 180 etapas. |
| [v1.7.0](releases/v1.7.0.md) | Estável | Suíte de 195 etapas aprovada em título nativo, relatórios CSV e perfis de execução. |
| [v1.7.1](releases/v1.7.1.md) | Estável | Consulta de memória para títulos e payloads em C, C++ e Rust. |
| [v1.7.2](releases/v1.7.2.md) | Estável | Offsets de kernel para FW 14.23, 14.40 e 14.42 (`crt/kernel.c`) e título nativo `PPSA99516.zip` nos assets da release. |

Para cada lote, manter um único `C:\Dev\output\suite.elf`, execução rápida do lote novo, execução completa para regressão e resumo com sucessos, falhas e etapas puladas. Registrar separadamente os resultados do Docker e do console. O suporte integral à biblioteca padrão Rust e a publicação no crates.io ficam fora deste plano.
