# Roadmap do SDK Rust para PS5

O objetivo da v1.0.0 é permitir que outro desenvolvedor crie um projeto Rust `no_std`, compile com Docker e valide o aplicativo no console usando uma API estável. A numeração acompanha o workspace Rust. O SDK C de base segue a versão upstream v0.45.

## Entregas até a v0.3.0

Somente a [v0.3.0](https://github.com/renan-marcel/PS5_PayloadSDK/releases/tag/v0.3.0) foi publicada. As duas primeiras linhas descrevem marcos de desenvolvimento incorporados a ela.

| Marco | Entrega |
| --- | --- |
| v0.1.0 | Projeto inicial, Docker, bindings em ps5-sys, camada ps5-platform, exemplos e suíte única de 60 etapas |
| v0.2.0 | Reserva de buffers com tratamento de falhas, leitura exata, relógio monotônico e threads com espera pelo término |
| v0.3.0 | Integração de arrayvec, byteorder e libm, testes automatizados, documentação HTML e distribuição no GitHub |

## Cobertura das 60 etapas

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

O PS5 passou nas 60 etapas antes da ampliação da etapa 60. A v0.3.0 passou nos 11 testes unitários e na simulação das 60 etapas no Docker. O próximo passo é executar a versão publicada no PS5, registrar firmware, revisão e resumo e investigar qualquer aviso `CRATES FAIL`. O resultado esperado é `TOTAL 60 | OK 60 | FALHAS 0 | PULADAS 0`. Na tag v0.3.0, o modo rápido cobre apenas 57–60. Consulte o [guia](Rust.md) e as [notas](releases/v0.3.0.md).

## Desenvolvimento e próximas versões

A v0.4.0-dev passou nas 75 etapas no Docker e nas 15 do lote rápido. A confirmação no PS5 segue pendente. Na branch de desenvolvimento, use a suíte completa para cobrir também a etapa 60 atualizada. O modo rápido desta branch cobre 61–75.

Os lotes de 15 são uma proposta para os testes de funcionalidade. A partir da v0.9.0, o foco passa a ser repetir a suíte em condições diferentes e estabilizar as interfaces.

| Versão | Etapas | Trabalho e critério de conclusão |
| --- | --- | --- |
| v0.4.0 | 61–75 | Diagnóstico e erros. Identificar versão e etapa no relatório, simular falhas e conferir contadores e limpeza. |
| v0.5.0 | 76–90 | Arquivos e diretórios. Testar caminhos inválidos, leituras parciais, gravação e remoção em diretório temporário isolado. |
| v0.6.0 | 91–105 | Concorrência. Validar canais limitados, prazos, encerramento coordenado e liberação de recursos. |
| v0.7.0 | 106–120 | Criar projetos externos. Compilar um aplicativo de exemplo fora da árvore do SDK e verificar configurações com e sem alloc. |
| v0.8.0 | 121–135 | Aplicação de referência. Combinar processamento em thread, dados binários e arquivos. Verificar o resultado também no PS5. |
| v0.9.0 | Regressão | Congelar a API candidata, medir tempo e memória em execuções repetidas e registrar ambientes e limitações. |
| v1.0.0-rc.1 | Aceitação | Reproduzir o build a partir de um clone limpo, validar documentação e suíte no console e corrigir bloqueios. |
| v1.0.0 | Estável | Publicar API versionada, política de compatibilidade, guia de migração, exemplos, documentação e resultados de validação. |

Para cada lote, manter um único `C:\Dev\output\suite.elf`, execução rápida do lote novo, execução completa para regressão e resumo com sucessos, falhas e etapas puladas. Registrar separadamente os resultados do Docker e do console. O suporte integral à biblioteca padrão Rust e a publicação no crates.io ficam fora deste plano.
