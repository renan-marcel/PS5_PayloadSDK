# Rust SDK v1.3.0 — modos da suíte e relatórios

Esta implementação incorpora as [correções da v1.2.1](Rust-v1.2.1.md). A tag estável permanece na v1.2.0. No PS5 com firmware 13.60, o primeiro teste agrupado registrou 49,903 s, 175 aprovações e 5 falhas relacionadas à memória. A consulta de diagnóstico retornou zero para o total de memória direta. Quando isso acontece, a versão revisada informa MEMORY FAIL ZERO TOTAL na etapa 136 e pula 137–140. Não interprete indisponibilidade como memória livre igual a zero.

## Validação física no firmware 13.60

Em 23/12/2026, o PS5Launcher 0.2.0 executou os ELFs do commit `77a8834`. A coleta por FTP confirmou a revisão e os IDs no CSV.

| REF | Modo | Resultado |
| --- | --- | --- |
| CIIPle | Grouped, suíte completa | 175 OK, falha 136, puladas 137–140, 49.928 ms incluindo 48.000 ms de pausas |
| CSeam1 | Silent com -Quick | 15 OK nas etapas 166–180, sem falhas ou etapas puladas |

Os dois relatórios registraram entrega do resumo e nenhum aviso perdido. A etapa 136 continua pendente. O resultado zero refere-se à leitura do SDK nesse contexto. A causa subjacente permanece desconhecida. Nenhuma leitura foi substituída por estimativa.

O launcher pode classificar uma execução curta como aviso quando o processo termina antes da descoberta do PID. O leitor também reconhece essa mensagem e exige um novo CSV válido para concluir a validação.

## Escolher o modo

No PowerShell, a partir da raiz do projeto, escolha um comando. Cada compilação gera um único `C:\Dev\output\suite.elf`. O modo fica embutido no executável.

| Comando | Execução completa sem falhas | Pausas programadas |
| --- | --- | --- |
| `.\docker\rust-test\test.ps1` ou com `-Mode Detailed` | 180 avisos e resumo | 720 s |
| `.\docker\rust-test\test.ps1 -Mode Grouped` | 12 avisos de 15 etapas e resumo | 48 s |
| `.\docker\rust-test\test.ps1 -Mode Silent` | Resumo final | 0 s |

Acrescente `-Quick` a qualquer modo para executar somente as etapas 166–180. As pausas passam a 60, 4 ou 0 segundos, respectivamente. A duração total inclui o processamento e depende do console. O Docker simula as pausas.

Falhas funcionais são notificadas quando ocorrem. A tela pode agrupar avisos rápidos. Na suíte completa, a etapa 4 usa o aviso individual, o primeiro aviso de lote ou o resumo final para exercitar a chamada direta. No modo silencioso, a primeira tentativa de exibir o resumo pode falhar e o segundo envio já reflete a falha da etapa 4.

## Localizar o CSV

O resumo termina com `REF` e seis caracteres. Por exemplo, para `REF Ab3xY7`, procure `/user/temp/rust-suite-Ab3xY7/report.csv` no console. Cada execução usa um diretório privado novo. Após o resumo, a suíte fecha o arquivo provisório e o renomeia. Aguarde o encerramento antes de copiar. Se aparecer `REPORT FAIL SAVE`, o resumo continua disponível na tela e não há garantia de arquivo. Arquive os resultados importantes no computador. O console pode limpar sua área temporária.

As linhas incluem ID, nome esperado, resultado funcional, entrega da notificação, duração ativa em microssegundos, motivo e metadados da execução. O campo `label` identifica o teste, inclusive em falhas. Leia `result` e `delivery` para decidir a aprovação. `none` indica aviso individual omitido. `group` e `summary` identificam a etapa que enviou o aviso conjunto. O tempo total inclui as pausas até o resumo. A identificação da revisão corresponde ao HEAD informado pelo build. Compile com a árvore limpa para reproduzi-lo.

## Validar no computador

Use Python 3.10 ou mais recente, com a biblioteca padrão. Para um CSV já copiado, use a referência indicada na TV.

```powershell
python -B rust/suite/read_suite.py --file C:\Dev\output\report.csv --ref Ab3xY7
```

Para exigir um commit específico, acrescente `--revision` seguido do hash completo do build. O comando retorna JSON. Código 0 indica sucesso, 1 aponta falhas ou etapas puladas e 2 indica validação inconclusiva. O leitor confere a sequência, a contagem, os metadados e os estados. Um CSV não fornece autenticação da origem.

## Acompanhar pelo PS5Launcher

O PS5Launcher 0.2.0 disponibiliza o estado e os eventos por HTTP. Sem FTP, a leitura automática do CSV requer acesso separado a uma pasta local ou montada que espelhe `/user/temp` preservando os subdiretórios. Se a pasta não estiver disponível, use o modo de arquivo acima.

1. Antes de iniciar a suíte, abra o monitor em uma rede de confiança e substitua a pasta pela raiz do espelho.
2. Quando aparecer a mensagem de prontidão, envie e inicie `suite.elf` no PS5Launcher.
3. Aguarde o JSON. O monitor usa somente GET, não solicita PIN e não encerra processos.

```powershell
python -B rust/suite/read_suite.py --watch X:\user\temp --launcher 192.168.1.177:8744 --timeout 900
```

O monitor exige evidência de execução, estado final parado e um CSV novo. Use uma execução por vez. Ele correlaciona os eventos e o surgimento do arquivo, sem obter do launcher um vínculo entre PID e REF. Se houver dúvida, compare a referência com a TV. A falta de resultado, a ambiguidade ou um arquivo incompleto impedem a aprovação.

### Coleta opcional por FTP

Se o mesmo PS5 já oferecer FTP anônimo, o monitor pode baixar o CSV em uma pasta local. Use somente em rede de confiança, pois HTTP e FTP não criptografam o tráfego. Inicie o monitor antes da suíte. O exemplo usa a revisão do checkout que gerou o ELF. Se o checkout mudou após um merge, use o hash registrado em `sdk-revision.txt`.

```powershell
New-Item -ItemType Directory -Force C:\Dev\output\reports
python -B rust/suite/read_suite.py --watch C:\Dev\output\reports --launcher 192.168.1.177:8744 --ftp-port 2121 --revision (git rev-parse HEAD)
```

O monitor lista os diretórios da suíte em `/user/temp` antes e depois da execução, baixa somente o novo `report.csv` e preserva o arquivo remoto. Se houver mais de um diretório novo, nenhum download automático é feito. A opção exige uma pasta de destino existente. Uma REF já gravada não é sobrescrita.

## Verificação automatizada

O build grava exemplos de CSV e avisos do host em `artifacts/rust/<id>/reports`. O GitHub Actions também executa `python3 -B rust/suite/test_reports.py artifacts/rust/<id>/reports` com o diretório do build. Os testes cobrem os modos, erros de notificação, falha de join, permissão negada, falha ao salvar, arquivos antigos, truncados ou inconsistentes e eventos simulados do launcher.
