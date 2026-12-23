# Rust SDK v1.6.0 — perfis, memória flexível e título nativo

> A [v1.7.0](releases/v1.7.0.md) corrige três pontos desta versão: os caminhos usados pelo título, o ícone exigido no registro e a etapa 182, que passa a indicar N/A no payload.

A suíte mantém os IDs 1–180 e adiciona 181–195. O modo agrupado exibe 13 grupos com 52 segundos de pausas. O modo rápido cobre apenas 181–195.

## Como interpretar o resultado

O ponto de entrada C identifica o perfil em tempo de compilação. O executável do PS5Launcher usa `payload`, o aplicativo PPSA99516 usa `native` e o simulador Linux usa `host`. O perfil descreve o artefato produzido. Ele não mede permissões do processo.

| Condição | Resultado |
| --- | --- |
| Total direto positivo | A suíte valida a consulta e as faixas livres |
| Perfil payload, total direto zero e leitura flexível válida | 136–140 recebem `unsupported`, indicado como N/A no resumo |
| Perfil nativo com total zero, retorno negativo, contadores inválidos ou erro na consulta de faixas | 136 falha e seus dependentes são pulados |
| Falha na consulta flexível | 183 falha e 184–185 são pulados. Total direto zero continua sendo falha em 136 |

A política de N/A vale para o contexto observado. Uma leitura flexível válida não prova a causa do total zero. Os itens indisponíveis não contam como aprovações. A v1.7.0 inclui também a etapa 182 nessa condição. A API pública de memória direta continua retornando `MemoryError::ZeroTotal`. No lote rápido, a etapa 182 faz a consulta de capacidade e pode indicar N/A.

## O que as etapas novas verificam

| IDs | Verificação |
| --- | --- |
| 181–182 | Perfil e resultado da leitura de capacidade direta |
| 183–185 | Limite configurado, bytes disponíveis e consistência da memória flexível |
| 186–188 | Mapeamento anônimo de 64 KiB, acesso, liberação e alinhamento mínimo de 4 KiB |
| 189–192 | Crescimento por novo mapeamento e cópia de uma amostra, reutilização, integridade e concorrência |
| 193–195 | Regras de classificação e formatação do diagnóstico |

A API Rust `ps5_platform::diagnostics::flexible_memory()` devolve valores em bytes. O espaço disponível pode mudar logo após a chamada. Os mapeamentos anônimos exercitam o caminho de memória do processo. Não há garantia de que uma variação do contador do sistema corresponda exclusivamente à suíte.

## Gerar os dois artefatos

Na raiz do SDK, com Docker em execução e as alterações commitadas, execute em PowerShell

```powershell
.\docker\rust-test\test.ps1 -Mode Grouped
.\docker\rust-test\title.ps1 -VulkanRoot C:\Dev\PS5_Vulkan
```

O primeiro comando gera `C:\Dev\output\suite.elf`. O segundo exporta a revisão atual do SDK e usa o commit `d54c747af2c644f237fed101b12f8bd3f2aa27c3` do PS5_Vulkan para obter o CRT, as ferramentas e o manifesto do runtime. O processo mantém os fontes externos intactos, verifica o runtime e os hashes e inspeciona as importações do título.

O diretório padrão é `C:\Dev\output\native\<revisão>\PPSA99516`. Mantenha juntos `eboot.bin`, `sce_module/libc.prx` e a pasta `sce_sys`. Se a saída já existir, use outro `-OutputDir`. A construção não instala a aplicação. O PS5Launcher só inicia um título que já esteja instalado.

## Conferir os resultados

O título executa a suíte completa no modo agrupado. O relatório fica em `/data/homebrew/PPSA99516/rust-suite-<REF>/report.csv`, pasta que o título enxerga como `/app0`. O monitor de `suite.elf` acompanha apenas o payload. Para comparar os dois CSVs locais, use

```powershell
python -B rust/suite/read_suite.py --file native.csv --baseline payload.csv
```

O leitor mantém compatibilidade com relatórios antigos de 180 etapas. A comparação requer o mesmo modo e conjunto de IDs. Confira os campos `profile`, `unsupported`, `failed` e `skipped`. A validação completa exige perfil native, 195 aprovações, entrega do resumo e nenhuma etapa indisponível.

## Evidência da versão de desenvolvimento

- Docker executou dez vezes a suíte de 195 etapas e verificou cenários simulados de falhas e de recursos indisponíveis.
- No firmware 13.60, o payload da revisão `dec317c` registrou 190 aprovações, zero falhas, zero puladas e cinco indisponíveis em 54.178 ms, com a referência `RSJMiO`.
- O título da revisão `c5211f4` passou pela compilação e inspeção local. A execução nativa foi concluída na v1.7.0, com 195 aprovações.
