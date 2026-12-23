# Rust SDK v1.5.0 — diagnóstico e comparação de execuções

## Consultar a memória direta

A nova função C `ps5_memory_query_ex` registra em `raw_total` o resultado da mesma leitura usada para consultar as faixas. Passe uma estrutura válida e um ponteiro separado para o total, ou `NULL` para dispensar esse diagnóstico. Descarte a estrutura se a função retornar falso. O formato de `ps5_memory_stats` e a função `ps5_memory_query` permanecem disponíveis.

Em Rust, use `ps5_platform::diagnostics::memory_detailed()` para distinguir as causas. A função `memory()` preserva os erros da API anterior. Recompile a biblioteca nativa com o SDK correspondente antes de vincular o aplicativo.

| Erro de memória | Significado | Motivo da etapa 136 |
| --- | --- | --- |
| `ZeroTotal` | O sistema devolveu zero para o tamanho total | `MEMORY FAIL ZERO TOTAL` |
| `Size(n)` | O sistema devolveu o valor negativo n | `MEMORY FAIL SIZE` |
| `Ranges` | A leitura das faixas falhou após obter um total positivo | `MEMORY FAIL QUERY` |
| `Invalid` | Os contadores recebidos são inconsistentes | `MEMORY FAIL INVALID` |

Uma leitura válida com total positivo pode indicar zero bytes livres. Se a consulta falhar, a suíte registra a falha em 136 e pula as etapas dependentes 137–140. O diagnóstico não estima a capacidade do console.

## Comparar dois relatórios CSV

Execute na raiz do repositório com dois arquivos gerados no mesmo modo e com a mesma quantidade de etapas. Use o mesmo dispositivo e firmware para comparar tempos.

```powershell
python -B rust/suite/read_suite.py --file atual.csv --baseline anterior.csv
```

O campo `issues` detalha resultado, motivo e falha de entrega por ID. O objeto `comparison` agrupa as etapas com problemas. Uma etapa pulada também entra na comparação.

| Campo | Interpretação |
| --- | --- |
| `new` | Problemas que apareceram na execução atual |
| `persistent` | Mesmo resultado, motivo e estado de entrega nos dois arquivos |
| `changed` | Problema nos dois arquivos com alteração de estado ou motivo |
| `resolved` | Problemas anteriores ausentes na execução atual |
| `elapsed_delta_ms` | Tempo atual menos o anterior, em milissegundos, ou null sem medição |

O código de saída continua refletindo a execução atual. Zero indica sucesso, 1 sinaliza falha, etapa pulada ou resumo não entregue e 2 indica validação inconclusiva. Uma falha persistente mantém o código 1.

Consulte também o [monitor do PS5Launcher](Rust-v1.3.0.md) e a [referência Rust](API/rust.md).

## Validação

A revisão `9cc4338` completou dez execuções de 180 etapas no Docker. No PS5 com firmware 13.60, o modo agrupado registrou 175 aprovações, uma falha em 136 e quatro etapas puladas em 49.899 ms. A leitura original retornou zero. A comparação entre `GNeAJY` (v1.5.0) e `mZPWSm` (v1.4.0) confirmou que os cinco estados persistiram sem problemas novos. A causa do retorno zero no console ainda precisa ser determinada.
