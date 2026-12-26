# Uso do PS5_PayloadSDK em projetos Rust

## Rust SDK v1.7.2

A [v1.7.2](releases/v1.7.2.md) estende `crt/kernel.c` para os firmwares **14.23**, **14.40** e **14.42** (cobrindo FW 1.00–14.42) e distribui o título nativo `PPSA99516.zip` junto à release. A [v1.7.1](releases/v1.7.1.md) adiciona uma consulta de memória que serve a títulos e a payloads. A [v1.7.0](releases/v1.7.0.md) executa as 195 etapas em um título nativo. Veja também os [perfis, a memória flexível e o título nativo da v1.6.0](Rust-v1.6.0.md). A versão inclui as [correções da v1.2.1](Rust-v1.2.1.md), os [modos, relatórios e monitor do PS5Launcher](Rust-v1.3.0.md), as [otimizações de memória e concorrência da v1.4.0](Rust-v1.4.0.md) e o [diagnóstico e a comparação de relatórios da v1.5.0](Rust-v1.5.0.md).

Os [exemplos Rust](../rust/samples/README.md) acompanham as 24 pastas de exemplos nativos. O comando `.\rust\samples\build.ps1` gera os executáveis em uma pasta separada da suíte. Comece por `hello_world.elf` para verificar as notificações.

Consulte as [notas da versão estável](releases/v1.7.2.md) para instalação, migração e compatibilidade. O usuário confirmou que as 135 etapas da v1.0.0-rc.1 passaram no PS5.

### Estabilidade e API pública

A [verificação das assinaturas públicas](../rust/ps5-platform/tests/candidate.rs) cobre notificações, arquivos, heap, threads, canais e relógios. O Docker compila esse contrato de uso com e sem a feature alloc. As assinaturas verificadas são a referência para a série 1.x. A verificação não cobre todas as propriedades da ABI nem garante compatibilidade de comportamento.

A v1.2.0 amplia a suíte de 135 para 180 etapas. O build padrão executa dez processos Linux independentes e compara os avisos de cada etapa com os esperados. Para uma regressão mais longa, execute na raiz do repositório

```powershell
.\docker\rust-test\test.ps1 -Runs 100
```

O parâmetro aceita de 1 a 500 execuções no Docker. O console executa uma única vez. O modo -Quick cobre 181–195. Os resultados completos ficam em artifacts/rust/&lt;id&gt;.

| Arquivo | Conteúdo |
| --- | --- |
| runs.csv | Número da execução, duração em milissegundos e pico de bytes do heap Rust |
| stability.txt | Versão, número de execuções, modo do ELF, tamanho em bytes, mínimo, mediana, máximo, maior pico de heap e ambiente Linux |
| sdk-revision.txt e toolchain.txt | Commit exportado e versões do compilador e das ferramentas |
| suite.linked-symbols e suite.map | Símbolos locais e mapa de ligação para diagnóstico |

As pausas de exibição são aceleradas no Linux. Os tempos do Docker não estimam a duração no console. Cada processo inicia com estado limpo. O ensaio não mede uso contínuo durante horas nem vazamentos entre execuções no mesmo processo.

O campo HEAP representa o pico da soma dos tamanhos solicitados pelas alocações Rust simultaneamente ativas no alocador da suíte. A contagem exclui pilha, alocações C diretas, metadados e arredondamentos do alocador. O lote rápido pode registrar zero, pois usa buffers fixos.

A suíte completa cobre 195 etapas. O modo rápido executa 181 a 195. Consulte o [roadmap](Roadmap.md).

### Aplicação de referência

O [exemplo Rust](../rust/reference/src/lib.rs) usa quatro amostras simuladas. Uma thread dobra os valores 3, 7, 11 e 15 e os envia para uma fila de quatro posições. Após aguardar o término da thread, o programa grava 6, 14, 22 e 30 em um arquivo temporário. O registro de 12 bytes contém a assinatura RS, a versão 1, a contagem 4 e quatro valores u16 em little-endian. A leitura confere cada valor e o fim do arquivo.

A aplicação calcula a soma e conta os valores iguais ou superiores ao limite configurado. Para o limite 20, a mensagem é `Rust | N 4 | SUM 72 | >= 20 | HITS 2`. A [suíte](../rust/suite/src/reference.rs) compara essa mensagem internamente e mostra apenas o aviso da etapa. O Docker executa a aplicação separadamente no Linux e confere a mensagem. A compilação cruzada também gera uma cópia temporária dentro do contêiner. Apenas suite.elf é exportado.

### Etapas 121 a 135 — integração

| Etapas | Verificação |
| --- | --- |
| 121–122 | Processamento na thread, ordem das mensagens e reutilização da fila |
| 123–124 | Formato binário, ordem de bytes e valores extremos |
| 125–128 | Rejeição de tamanho, assinatura, versão e contagem inválidos |
| 129 | Escrita, releitura, fim do arquivo, fechamento e igualdade dos valores |
| 130–132 | Limite inclusivo, nenhuma ocorrência e soma máxima sem estouro |
| 133–135 | Falha na entrega, troca de configuração e execução completa |

O Docker também simula falhas ao criar a thread na etapa 121 e ao criar o arquivo na 129. A suíte verifica se os testes seguintes ainda passam.

### Etapas 136 a 180 da v1.2.0

Em 23/12/2026, o PS5Launcher 0.2.0 registrou 12 min e 2 s entre o início e o fim da compilação de desenvolvimento de `suite.elf` (commit `2c9737b`) no PS5 com firmware 13.60. O usuário confirmou na TV o resumo de 180 aprovações, zero falhas e zero etapas puladas. O Docker usa contadores simulados para memória e diagnóstico. No console, a suíte consulta o SDK diretamente.

| Etapas | Validação |
| --- | --- |
| 136–150 | Memória direta, intervalos livres, layout da estrutura C e limites do relatório em UTF-8 |
| 151–165 | Criação exclusiva, reabertura, dados binários, truncamento, renomeação e remoção em diretórios privados de teste |
| 166–180 | Exclusão mútua, leitores e escritor, permissões, notificações, barreira, inicialização única e compartilhamento com outra thread |

Use `diagnostics::memory()` para obter uma leitura instantânea. Uma consulta indisponível retorna erro. Em um payload, onde o total é zero, use `diagnostics::memory_info()`, que informa as faixas livres e a memória flexível separadamente. O maior intervalo livre pode mudar antes da alocação. Para o relatório, passe um buffer a `diagnostics::report` e trate `TooSmall` incluindo espaço para o NUL.

Para manter os dados após fechar, use `fs::File::create_new` e reabra com `fs::File::open`. Os caminhos são `&CStr`. Use diretórios pais confiáveis. A suíte limpa o diretório criado por cada teste. O fechamento não garante persistência após queda de energia.

As primitivas de `sync` não bloqueiam a thread no sistema operacional. O descarte da guarda libera o acesso ou a permissão. `Condvar` usa espera ativa limitada e exige conferir a condição novamente sob o mutex. Crie outra `Barrier` para cada rodada. Para `Once`, consulte `is_completed` antes de depender de uma inicialização feita por outra thread.

### Criar um projeto fora do repositório

Com Git, PowerShell e Docker configurado para Linux x86-64, use esta revisão do SDK. Escolha uma pasta nova para a aplicação.

```powershell
$sdk = 'C:\Dev\PS5_PayloadSDK'
$app = 'C:\Dev\MeuProjetoRust'
if (Test-Path -LiteralPath $app) { throw 'Escolha uma pasta nova' }
Copy-Item -LiteralPath "$sdk\rust\template" -Destination $app -Recurse
Set-Location -LiteralPath $app
.\build.ps1 -SdkRoot $sdk
.\build.ps1 -SdkRoot $sdk -Alloc
```

O primeiro build usa um buffer na pilha. O segundo habilita o alocador do SDK e substitui o mesmo `output/app.elf` no projeto externo. O parâmetro `-OutputDir` muda o destino. A suíte do SDK continua em `C:\Dev\output\suite.elf`.

O [modelo](../rust/template/src/lib.rs) tem workspace e lockfile próprios. O script copia Cargo.toml, Cargo.lock e src para o contêiner. A pasta sdk com as duas bibliotecas Rust é criada durante o build a partir do commit HEAD do clone indicado. Mantenha esse clone disponível e compatível com o lockfile. O Cargo executado diretamente na cópia externa precisa dessas dependências. O Docker prepara o SDK C e o Cargo roda offline com as dependências disponíveis na imagem.

Edite src/app.rs para alterar o processamento e src/lib.rs para definir os dados e a notificação. O exemplo soma três números e envia `Rust App | N 3 | SUM 60`. O teste automatizado do SDK compila as duas configurações, confere a mensagem em Linux e lista os segmentos do ELF. A aplicação externa ainda não foi executada no PS5.

### Etapas 106 a 120 — lógica compartilhada com o aplicativo externo

| Etapas | Verificação |
| --- | --- |
| 106–110 | Mensagem padrão, lista vazia, zero, valor máximo e estouro da soma |
| 111–114 | Nome UTF-8 válido e rejeição de nomes em branco, com NUL ou com quebra de linha |
| 115–117 | Buffer exato, curto e vazio, sem entrega de saída parcial |
| 118–120 | Falha na entrega, reutilização do buffer e igualdade entre pilha e heap |

Essas etapas usam o código do modelo incluído no SDK. Alterações feitas na cópia externa afetam apenas a aplicação externa.

### Etapas 91 a 105 — concorrência

| Etapas | Verificação |
| --- | --- |
| 91–94 | Fila vazia, mensagem zero, capacidade máxima e 128 ciclos de envio e leitura na fila circular |
| 95–96 | Prazo de recebimento sem dados e de envio sem espaço |
| 97–99 | Fechamento repetido, leitura de dados pendentes e tentativa sem espera |
| 100 | Duas threads incrementam o mesmo contador atômico até 2.048 |
| 101–103 | Envio, consumo e encerramento do receptor por fechamento do canal |
| 104 | Dois produtores entregam um valor cada, em qualquer ordem |
| 105 | Recepção de 256 valores na ordem de envio com oito posições na fila |

A biblioteca oferece [Channel<N>](../rust/ps5-platform/src/channel.rs), uma fila FIFO de valores usize com capacidade fixa positiva e sem heap. As operações try_send, try_recv e try_close retornam Busy se outra operação estiver em andamento. Após o fechamento, as mensagens pendentes continuam disponíveis. Os métodos send_timeout e recv_timeout tentam imediatamente e usam o relógio monotônico para limitar as novas tentativas, com pausas de até 1 ms. O escalonamento pode prolongar a espera real. A fila não garante prioridade entre concorrentes.

No Docker, a suíte completa roda dez vezes por padrão. Um teste separado força a falha de criação do segundo produtor na etapa 104 e verifica se a etapa 105 ainda passa. O usuário confirmou no PS5 o lote rápido 76–90 da v0.5.0-dev (6f73121).

### Etapas 76 a 90 — arquivos e diretórios

| Etapas | Verificação |
| --- | --- |
| 76–77 | Rejeição de componentes inválidos e limite de bytes em UTF-8 |
| 78–80 | Diretório temporário exclusivo, arquivo inexistente e criação sem sobrescrita |
| 81–83 | Subdiretório, movimentação com conferência do conteúdo e limpeza de dentro para fora |
| 84–85 | Posição do cursor e cópia de arquivo vazio |
| 86–87 | Cópia em blocos de 64 bytes com e sem bloco final incompleto |
| 88–89 | Preservação do prefixo e sufixo no destino e rejeição de buffer vazio |
| 90 | Cópia de 16.448 bytes em blocos de 53 bytes com leitura e comparação integral |

Em ps5_platform::fs, valid_component valida um nome isolado segundo o limite de bytes informado. TempFile::position consulta o cursor. TempFile::copy_to lê até o fim a partir dos cursores atuais, usando o buffer fornecido. Uma falha pode deixar dados parciais no destino.

O teste de diretórios usa uma pasta exclusiva criada com mkdtemp e remove somente os itens que criou. Uma falha simulada na etapa 81 pula a 82 e mantém a limpeza na 83. Os testes de cópia usam arquivos temporários sem nome após a abertura. O Docker confere que o arquivo preexistente permanece intacto.

### Etapas 61 a 75 — diagnóstico e recuperação

| Etapas | Verificação |
| --- | --- |
| 61 | Versões da suíte e da biblioteca ps5-platform coincidem |
| 62–63 | Limite do relatório e rejeição de texto UTF-8 sem gravação parcial |
| 64–65 | Avisos longos demais ou com byte nulo são recusados antes do envio |
| 66–67 | Reserva impossível e liberação de buffer inicializado com zeros |
| 68–70 | Posição e tamanho fora da faixa, leitura parcial seguida de EOF |
| 71–72 | Duração inválida e medição de espera com relógio monotônico |
| 73 | Apenas os cinco primeiros IDs aparecem quando há seis falhas |
| 74 | Escrita e leitura após EOF no mesmo arquivo temporário |
| 75 | Resumo simulado com sucesso, falha, etapa pulada, versão e tempo |

O Docker aprovou os dois modos e simulou falhas de notificação, alocação e envio do resumo. O usuário confirmou no PS5 as 75 etapas da v0.4.0-dev (4edd0a0), incluindo a etapa 60 ampliada.

## Compilação e bibliotecas

Para começar, use um clone Git do fork com Git, PowerShell e Docker Compose para Linux x86-64. Execute `.\docker\rust-test\test.ps1` na raiz. O script exporta os fontes C de HEAD com Git, baixa o SDK base e verifica seu hash. O Docker baixa as dependências Rust fixadas no lockfile durante a construção da imagem. O Cargo trabalha offline durante os testes.

O build mantém a descrição da ferramenta em `toolchain.txt`, as dependências em `features.txt` e a documentação em `rust-api.tar.gz` dentro de `artifacts/rust/<id>`. Extraia a documentação e abra `ps5_platform/index.html`. Consulte as [notas da v1.2.0](releases/v1.2.0.md).

### Interfaces disponíveis desde a v0.3.0

| Interface | Uso e limites |
| --- | --- |
| `heap::try_buffer` | Vetor inicializado com zeros. Ative a feature `alloc` e escolha o alocador global da aplicação. |
| `TempFile::read_exact` | Trata leituras parciais e retorna `Error::UnexpectedEof` se faltarem bytes. Adicione essa variante aos matches exaustivos. |
| `thread::spawn` | Recebe uma referência estática a uma função ou closure compartilhável. `join()` informa erros. Descartar o handle espera pelo término e ignora erros. |
| `time::Instant` | `now()` e `elapsed()` usam o relógio monotônico e retornam `Result`. |

A etapa 60 agora executa uma verificação adicional com [três crates](../rust/suite/src/ecosystem.rs). Um worker armazena as coordenadas em ArrayVec e calcula a hipotenusa com libm. A aplicação codifica o valor 5 em little-endian, grava em arquivo temporário e lê de volta com byteorder. Os avisos CRATES FAIL identificam o ponto de falha. Essa extensão passou no Docker e no PS5 na v0.4.0-dev.

## Teste único no console

No modo detalhado, o build padrão gera apenas **`C:\Dev\output\suite.elf`**. O [programa em Rust](../rust/suite/src/lib.rs) executa as 195 etapas em sequência. O mesmo main e o mesmo alocador permanecem ativos durante todo o teste. As etapas 1 e 2 usam a ponte C, a 4 chama diretamente a função de notificação do SDK, a 5 verifica a API segura e a 6 compara o endereço do main Rust com o símbolo visto pelo C.

Há uma pausa programada de quatro segundos entre avisos. A suíte completa tem 780 segundos de pausas até o resumo. O modo rápido tem 60 segundos de pausas até o resumo e executa somente as etapas 181 a 195. O tempo das operações é adicional. O tempo e o pico de memória do resumo abaixo são ilustrativos.

```text
[01/195] SUM OK
[02/195] BUFFER OK
[03/195] HEAP OK
[04/195] PS5-SYS OK
[05/195] PS5-PLATFORM OK
[06/195] APP OK
[07/195] APP HEAP OK
[08/195] FILESYSTEM OK
[09/195] THREADS OK
[10/195] TIMER OK
[11/195] CHANNEL OK
[12/195] DIRECTORY OK
[13/195] FILES OK
[14/195] LIST OK
[15/195] RENAME OK
[16/195] CLEANUP OK
[17/195] SEEK OK
[18/195] OVERWRITE OK
[19/195] APPEND OK
[20/195] TRUNCATE OK
[21/195] EOF OK
[22/195] ALIGN OK
[23/195] REALLOC OK
[24/195] FRAGMENT OK
[25/195] CROSS FREE OK
[26/195] HEAP STATS OK
[27/195] UTF8 OK
[28/195] INVALID UTF8 OK
[29/195] UTF16 OK
[30/195] PARSE OK
[31/195] FORMAT OK
[32/195] MUTEX OK
[33/195] TRYLOCK OK
[34/195] SEM COUNT OK
[35/195] SEM POST OK
[36/195] SEM THREAD OK
[37/195] F32 OK
[38/195] F64 OK
[39/195] IEEE OK
[40/195] CONVERT OK
[41/195] DOT PRODUCT OK
[42/195] ENDIAN OK
[43/195] PACK OK
[44/195] UNPACK OK
[45/195] BOUNDS OK
[46/195] BINARY FILE OK
[47/195] REALTIME OK
[48/195] RESOLUTION OK
[49/195] LEAP YEAR OK
[50/195] DURATION OK
[51/195] DEADLINE OK
[52/195] ABI LAYOUT OK
[53/195] STRUCT OK
[54/195] CALLBACK OK
[55/195] C STRING OK
[56/195] QSORT OK
[57/195] HEAP STRESS OK
[58/195] THREAD STRESS OK
[59/195] FILE STRESS OK
[60/195] INTEGRATION OK
[61/195] VERSION OK
[62/195] REPORT LIMIT OK
[63/195] REPORT UTF8 OK
[64/195] NOTIFY LIMIT OK
[65/195] NOTIFY NUL OK
[66/195] ALLOC LIMIT OK
[67/195] HEAP CLEANUP OK
[68/195] SEEK RANGE OK
[69/195] SIZE RANGE OK
[70/195] SHORT READ OK
[71/195] TIME RANGE OK
[72/195] ELAPSED OK
[73/195] FAILURE IDS OK
[74/195] RECOVERY OK
[75/195] SUMMARY OK
[76/195] PATH COMPONENT OK
[77/195] PATH BYTES OK
[78/195] PRIVATE DIR OK
[79/195] MISSING FILE OK
[80/195] EXCLUSIVE OK
[81/195] SUBDIR OK
[82/195] MOVE OK
[83/195] TREE CLEANUP OK
[84/195] CURSOR OK
[85/195] EMPTY COPY OK
[86/195] BLOCK COPY OK
[87/195] PARTIAL COPY OK
[88/195] COPY OFFSET OK
[89/195] COPY LIMIT OK
[90/195] COPY INTEGRITY OK
[91/195] QUEUE EMPTY OK
[92/195] ZERO VALUE OK
[93/195] QUEUE FULL OK
[94/195] FIFO WRAP OK
[95/195] RECV TIMEOUT OK
[96/195] SEND TIMEOUT OK
[97/195] CHANNEL CLOSE OK
[98/195] DRAIN OK
[99/195] ZERO WAIT OK
[100/195] ATOMIC COUNT OK
[101/195] PRODUCER OK
[102/195] CONSUMER OK
[103/195] SHUTDOWN OK
[104/195] TWO PRODUCERS OK
[105/195] FIFO STRESS OK
[106/195] APP STACK OK
[107/195] NO SAMPLES OK
[108/195] ZERO SAMPLE OK
[109/195] MAX SAMPLE OK
[110/195] SUM OVERFLOW OK
[111/195] UTF8 NAME OK
[112/195] BLANK NAME OK
[113/195] NUL NAME OK
[114/195] CONTROL NAME OK
[115/195] EXACT FIT OK
[116/195] SHORT OUTPUT OK
[117/195] EMPTY OUTPUT OK
[118/195] DELIVERY ERROR OK
[119/195] REUSE BUFFER OK
[120/195] HEAP PARITY OK
[121/195] REF WORKER OK
[122/195] REF RESTART OK
[123/195] FRAME ENCODE OK
[124/195] FRAME EDGES OK
[125/195] SHORT FRAME OK
[126/195] FRAME MAGIC OK
[127/195] FRAME VERSION OK
[128/195] FRAME COUNT OK
[129/195] FRAME FILE OK
[130/195] THRESHOLD OK
[131/195] NO HITS OK
[132/195] MAX SUM OK
[133/195] REF DELIVERY OK
[134/195] REF CONFIG OK
[135/195] REFERENCE APP OK
[136/195] MEMORY QUERY OK
[137/195] DIRECT TOTAL OK
[138/195] DIRECT FREE OK
[139/195] LARGEST RANGE OK
[140/195] RANGE COUNT OK
[141/195] MEMORY ABI OK
[142/195] REPORT SIZE OK
[143/195] REPORT SHORT OK
[144/195] REPORT PREFIX OK
[145/195] REPORT SHM OK
[146/195] REPORT VIEWS OK
[147/195] REPORT RANGES OK
[148/195] REPORT COMMITTED OK
[149/195] REPORT NUL OK
[150/195] REPORT BOUNDS OK
[151/195] CREATE DIR OK
[152/195] DUPLICATE DIR OK
[153/195] CREATE FILE OK
[154/195] EXCLUSIVE FILE OK
[155/195] REOPEN FILE OK
[156/195] PERSIST BINARY OK
[157/195] PERSIST SEEK OK
[158/195] PERSIST APPEND OK
[159/195] PERSIST RESIZE OK
[160/195] RENAME FILE OK
[161/195] REMOVE FILE OK
[162/195] MISSING FILE OK
[163/195] NONEMPTY DIR OK
[164/195] RENAME DIR OK
[165/195] REMOVE DIR OK
[166/195] LOCK WRITE OK
[167/195] LOCK BUSY OK
[168/195] LOCK RELEASE OK
[169/195] SHARED READ OK
[170/195] WRITER BUSY OK
[171/195] WRITER EXCLUSIVE OK
[172/195] PERMIT LIMIT OK
[173/195] PERMIT RELEASE OK
[174/195] COND TIMEOUT OK
[175/195] COND SIGNAL OK
[176/195] BARRIER ARRIVE OK
[177/195] BARRIER READY OK
[178/195] ONCE INIT OK
[179/195] ONCE REENTRY OK
[180/195] SYNC WORKER OK
[181/195] BUILD PROFILE OK
[182/195] DIRECT CAPABILITY OK
[183/195] FLEX CONFIGURED OK
[184/195] FLEX AVAILABLE OK
[185/195] FLEX CONSISTENCY OK
[186/195] FLEX MAP OK
[187/195] FLEX UNMAP OK
[188/195] FLEX ALIGNMENT OK
[189/195] FLEX GROW OK
[190/195] FLEX REUSE OK
[191/195] FLEX INTEGRITY OK
[192/195] FLEX CONCURRENT OK
[193/195] CAPABILITY POLICY OK
[194/195] MEMORY DIAGNOSTIC OK
[195/195] CAPABILITY REPORT OK
TOTAL 195 | OK 195 | FALHAS 0 | PULADAS 0 | v1.7.2 | 780350ms | HEAP 65536B | REF Ab3xY7
```

### Resumo final

Os dois modos acrescentam a versão e o tempo decorrido em milissegundos, incluindo as pausas. O tempo e o pico de heap acima são ilustrativos. Se o relógio estiver indisponível, o relatório mostra N/D.

O aviso de cada etapa mostra o resultado individual. A última notificação soma sucessos, falhas e etapas puladas. O relatório inclui os números das primeiras cinco falhas e indica com reticências se houver mais. A contagem cobre todas as etapas do modo escolhido.

A execução continua após falhas recuperáveis. Uma etapa dependente de outra que falhou recebe PULADA. A limpeza do diretório ainda é tentada se a criação passou. Uma falha de join impede que os próximos testes usem estado de threads incerto. Os avisos continuam até o resumo. Se a API de notificação falhar, a aplicação tenta reenviar o aviso e conta a etapa como falha. Uma interrupção do processo ou indisponibilidade do serviço pode impedir o resumo.

O retorno é zero quando todos os testes passam, o número da primeira etapa com falha ou 136 se apenas o envio do resumo falhar nas duas tentativas.

Na suíte original, o usuário confirmou que as 60 etapas receberam OK em uma única execução no PS5, sem falhas nem etapas puladas. Na revisão com 135 etapas, o Docker validou a suíte completa e o resumo com pausas aceleradas. Com falhas simuladas nas etapas 14, 20 e 52, as etapas 15, 21 e 53 foram puladas e o resultado foi `TOTAL 135 | OK 129 | FALHAS 3 | PULADAS 3 | IDs 14 20 52`.

### Modos de execução

Execute `.\docker\rust-test\test.ps1 -Quick` para gerar somente as etapas 181 a 195 ou `.\docker\rust-test\test.ps1` para a suíte completa. Ambos atualizam o mesmo arquivo. O Docker testa os dois fluxos, independentemente da opção escolhida. A opção reduz o tempo de teste no console.

Com todos os testes aprovados, o modo rápido termina com `LOTE 15 | OK 15 | FALHAS 0 | PULADAS 0`. O completo termina com `TOTAL 195 | OK 195 | FALHAS 0 | PULADAS 0`.

### Etapas 57 a 60 — estresse e integração

O [lote final](../rust/suite/src/stress.rs) usa cargas limitadas para detectar falhas de integridade, alocação e sincronização. A aprovação vale para essas cargas. A estabilidade de longa duração requer testes adicionais.

| Etapa | Carga e critério |
| --- | --- |
| 57 | 128 rodadas de fragmentação e realocação, verificando o conteúdo e o contador de blocos Rust ativos após cada rodada |
| 58 | Oito rodadas de quatro threads, com 256 formatações por thread. Confere 8.192 operações no total, sincronização de partida e término das threads |
| 59 | Quatro arquivos temporários de 256 KiB, um por vez. Grava 1 MiB no total e confere cada byte relendo os blocos em ordem inversa |
| 60 | Quatro threads com quatro ciclos cada. Combina UTF-8, formatação com heap, produto escalar, arquivo binário, relógio, callback e ordenação via C. Confere o total de ciclos e a liberação dos blocos Rust |

O Docker também testa falhas na reserva de memória (57), criação da terceira thread (58), criação de arquivo (59) e abertura de arquivo durante a integração (60). Cada cenário deve registrar uma falha no resumo do lote. A simulação usa threads e arquivos Linux e substitui as chamadas de heap e notificação do console.

### Etapas 42 a 56 — dados binários, tempo e interoperabilidade

O [módulo Rust](../rust/suite/src/interop.rs) verifica o formato binário de sete bytes separadamente da representação em memória de uma estrutura C. O [adaptador C](../rust/suite/interop.c) confere tamanho, alinhamento e deslocamentos antes do teste de passagem por valor.

| Etapas | Operações verificadas |
| --- | --- |
| 42–46 | Ordem dos bytes, codificação e decodificação little-endian, rejeição de tamanhos incorretos e leitura de um registro gravado em arquivo temporário |
| 47–51 | Relógio de sistema com valor positivo, resolução do relógio monotônico, anos bissextos, aritmética de durações e espera até um prazo de 20 ms |
| 52–56 | Layout C/Rust, passagem e retorno de estrutura por valor, callback, comprimento em bytes de texto UTF-8 e qsort com comparador Rust |

O teste do relógio não verifica a exatidão da hora local. A etapa 49 testa a regra gregoriana em Rust. No Docker, uma incompatibilidade simulada de layout na etapa 52 gerou ABI LAYOUT FAIL e a etapa 53 foi pulada.

### Etapas 27 a 41 — lote de 15

O [módulo Rust](../rust/suite/src/batch.rs) executa os testes de texto e matemática. O [adaptador C](../rust/suite/sync.c) usa as estruturas opacas de sincronização dos headers do destino.

| Etapas | Operações verificadas |
| --- | --- |
| 27–31 | Decodificação UTF-8, rejeição de sequências inválidas e incompletas, pares substitutos UTF-16, limites inteiros e formatação hexadecimal |
| 32–36 | Bloqueio de mutex, tentativa de adquirir mutex ocupado, contagem e esgotamento de semáforo, sinalização local e sinalização por outra thread |
| 37–41 | Aritmética f32, precisão f64, NaN, infinito, zero negativo, conversões e produto escalar |

O Docker simula falha de criação da thread na etapa 36. Em caso de erro de sincronização, INIT indica inicialização, OP indica operação inesperada, CREATE ou JOIN identifica a operação com a thread e DESTROY indica falha na liberação do recurso.

### Etapas 22 a 26 — gerenciamento de memória

O [lote de memória](../rust/suite/src/memory.rs) chama o alocador da aplicação diretamente para tornar as operações observáveis no build otimizado. O Docker usa o heap do Linux para simular as estatísticas. O console usa o heap do SDK.

| Etapa | Verificação |
| --- | --- |
| 22 | Blocos de 513 bytes com alinhamentos de 8, 16, 64, 256, 4096 e 16384 bytes |
| 23 | Crescimento de 257 para 8192 bytes e redução para 97, preservando conteúdo e alinhamento de 256 bytes |
| 24 | Liberação alternada de 16 entre 32 blocos, novas alocações e conferência dos dados de todos os blocos |
| 25 | A thread principal entrega 4096 bytes a outra thread, que verifica o conteúdo e libera o bloco antes do retorno de pthread_join |
| 26 | Comparação de in_use_bytes antes, durante e após uma alocação de 64 KiB, liberação e trim |

A etapa 24 não exige reutilização dos mesmos endereços. A etapa 26 exige aumento e queda de pelo menos 64 KiB em uso. O alocador pode manter páginas mapeadas. No Docker foram injetadas falhas na realocação, criação da thread e leitura das estatísticas, com erros nas etapas 23, 25 e 26 respectivamente.

### Etapas 17 a 21 — operações em arquivo temporário

O [novo lote](../rust/suite/src/file_ops.rs) usa um único arquivo temporário com a entrada de diretório já removida. A [API de arquivos](../rust/ps5-platform/src/fs.rs) fecha o descritor ao sair, inclusive em caso de erro.

| Etapa | Verificação |
| --- | --- |
| 17 | Grava abcdefgh e lê def a partir do deslocamento 3 |
| 18 | Substitui dois bytes e confere abXYefgh |
| 19 | Busca o fim do arquivo, acrescenta 12 e confere abXYefgh12 |
| 20 | Reduz o tamanho para quatro bytes e verifica abXY |
| 21 | Verifica fim de arquivo, leitura parcial do último byte e fechamento |

O Docker simula uma falha de ftruncate e exige TRUNCATE FAIL RESIZE na etapa 20. O teste de acréscimo usa busca explícita até o fim e não avalia escritas concorrentes.

### Etapas 12 a 16 — diretórios

O [código Rust](../rust/suite/src/directory.rs) e o [adaptador C](../rust/suite/directory.c) usam um diretório temporário exclusivo em `/user/temp` no payload e em `/app0` no título. O teste abre arquivos com criação exclusiva e usa ps5_opendir e ps5_readdir na plataforma.

| Etapa | Verificação |
| --- | --- |
| 12 | Cria o diretório com mkdtemp |
| 13 | Grava dois arquivos com conteúdos diferentes |
| 14 | Confere os dois nomes sem depender da ordem |
| 15 | Renomeia um arquivo, confere a nova listagem e relê os dois conteúdos |
| 16 | Remove os arquivos criados pelo teste e depois o diretório vazio |

Se uma etapa falhar, o teste tenta limpar os itens que criou. O Docker também simula uma falha na listagem e confere se o arquivo de controle permanece intacto.

## Histórico dos testes individuais

Os nomes de ELF individuais neste histórico identificam versões anteriores.

**As 60 etapas passaram no PS5 em lotes e na execução completa**, segundo as confirmações do usuário. Com o SDK da revisão `88d6e41`, a aplicação [hello-rust](../rust/hello-rust/src/lib.rs) fornece o próprio `main` em Rust `no_std`. O CRT do SDK continua responsável pela inicialização.

| Etapa | Resultado confirmado no console |
| --- | --- |
| 1 | Soma e notificação |
| 2 | Chamadas C → Rust → C com buffer |
| 3 | Alocação de `Vec` e `String` pelo heap do SDK |
| 4 | Chamada de notificação por `ps5-sys` |
| 5 | Notificação pela API segura de `ps5-platform` |
| 6 | `Rust - APP OK` com a segunda versão de `app.elf` |
| 7 | `Rust - APP HEAP OK` com o alocador integrado em `starter.elf` |
| 8 | `Rust - FILESYSTEM OK` com arquivos temporários em `filesystem.elf` |
| 9 | `Rust - THREADS OK` com duas threads em `threads.elf` |
| 10 | TIMER OK na suíte de dez etapas |
| 11 | CHANNEL OK - ALL OK na suíte de onze etapas |
| 12 a 16 | Diretório, arquivos, listagem, renomeação e limpeza confirmados com BATCH OK |
| 17 a 21 | Posicionamento, sobrescrita, acréscimo, truncamento e fim de arquivo confirmados com BATCH OK |
| 22 a 26 | Alinhamento, realocação, fragmentação, liberação entre threads e estatísticas do heap confirmados no PS5 |
| 27 a 41 | Texto e conversões, mutex, semáforos, ponto flutuante e produto escalar confirmados no PS5 |
| 42 a 56 | Dados binários, relógios, calendário e interoperabilidade C/Rust confirmados no PS5 |
| 57 a 60 | Estresse de memória, threads, arquivos e integração confirmados no PS5 |

Os testes cobrem as funções exercitadas. O suporte à biblioteca padrão Rust e a outras APIs continua em aberto.

## Fase 2 — workspace e aplicação com heap

O [workspace Cargo](../rust/Cargo.toml) inclui `suite`, `ps5-sys`, `ps5-platform`, `hello-rust`, [filesystem](../rust/filesystem/src/lib.rs), [threads](../rust/threads/src/lib.rs), [timer](../rust/timer/src/lib.rs) e [starter](../rust/starter/src/lib.rs). Na fase 2, starter era a base para projetos no workspace. A versão atual também inclui [reference](../rust/reference) e o [modelo para projetos externos](../rust/template). O primeiro teste da segunda fase reúne o main Rust, o alocador, as estatísticas do heap e a notificação no mesmo executável. O usuário confirmou **Rust - APP HEAP OK** no PS5 na etapa 7.

### Como compilar e testar

Na raiz do repositório, com Git, PowerShell e Docker Compose para contêineres Linux, execute o teste completo. O SDK vem de uma exportação de HEAD para preservar os links simbólicos. As alterações locais em Rust e nos scripts entram na imagem a cada build. É preciso acesso à internet para baixar a release do SDK.

```powershell
.\docker\rust-test\test.ps1
```

No Windows, cada build concluído atualiza apenas `suite.elf` em `C:\Dev\output` após verificar os hashes SHA-256. Os demais arquivos da pasta são preservados. Para escolher outro destino, use `.\docker\rust-test\test.ps1 -OutputDir D:\builds`. No Linux, o destino padrão é `artifacts/rust/output`.

O script também mantém a pasta `artifacts/rust/<id>` da execução. Ela contém `suite.elf`, o mapa, os relatórios de símbolos, os avisos simulados, a revisão do SDK e o arquivo `SHA256SUMS`. O histórico fica separado por execução. Para executar somente os testes unitários no Linux, inclusive após editar o código local, use o [serviço Compose](../compose.yaml).

```powershell
docker compose run --rm --build rust
```

### Como adaptar o starter no workspace

1. Comece pelo [manifesto](../rust/starter/Cargo.toml) e pela função `message()` do starter. Edite o teste `builds_message` e a expectativa do [simulador C](../docker/rust-test/host.c) quando mudar a mensagem.
2. Para manter o exemplo intacto, copie a pasta starter ao lado das outras crates, escolha um nome de pacote próprio e inclua a nova pasta em `members`. Para incluir outro teste no arquivo único, integre a verificação à suite e atualize a sequência esperada no [script](../docker/rust-test/build.sh). Atualize o lockfile do workspace com Cargo antes do build bloqueado.
3. Mantenha apenas um `#[global_allocator]` por aplicação. O [Ps5Heap](../rust/ps5-platform/src/heap.rs) usa o heap do SDK sem fallback para libc. A realocação padrão reserva, copia e libera. Use `try_reserve_exact` para tratar falta de memória. A aplicação mínima hello-rust continua sem alocador.
4. Use `heap::stats()` como fotografia aproximada do uso de memória. `heap::trim()` pede a devolução de espaço ocioso. O simulador verifica que não há blocos ativos ao chamar trim. A notificação no console ocorre antes de trim e não confirma a conclusão dessa chamada.

### Resultado esperado da etapa 7

**Rust - APP HEAP OK** indica que o vetor cresceu, a soma resultou em 42, a String foi construída e o heap relatou memória mapeada. As mensagens VEC FAIL, GROW FAIL e STRING FAIL identificam qual reserva falhou. HEAP STATS FAIL indica que o SDK relatou zero bytes mapeados com a String ativa.

O build local passou nos testes unitários, no teste integrado com o simulador Linux e nas três falhas de reserva injetadas. O cabeçalho C e as declarações Rust verificam tamanho e offsets da estrutura de estatísticas na compilação. O script verifica os segmentos LOAD de cada ELF. O [workflow do GitHub Actions](../.github/workflows/rust.yml) executa o mesmo script em Ubuntu. O resultado remoto ainda não foi verificado.

### Etapa 8 — arquivos temporários

O [exemplo filesystem](../rust/filesystem/src/lib.rs) usa [TempFile](../rust/ps5-platform/src/fs.rs) para criar um arquivo exclusivo `rust-sdk-XXXXXX` em `/user/temp`. Em um título, onde essa pasta não existe, a API usa `/download0` ou `/app0`. Como em [tmpfile.c](../libc/tmpfile.c), o teste remove a entrada do diretório assim que obtém o descritor. Grava nove bytes binários pelo descritor aberto, volta ao início, compara o conteúdo, verifica o fim do arquivo e fecha o descritor. O teste não cobre persistência após reabertura.

No Docker, a aplicação usou arquivos reais do Linux e simulou a notificação. O teste confirmou a falha esperada sem o diretório e o sucesso com ele presente, sem deixar um arquivo novo nem alterar o arquivo de controle. O ELF passou na verificação de alinhamento de 16 KiB. O usuário confirmou **Rust - FILESYSTEM OK** no PS5.

Em caso de erro, o sufixo de `FS FAIL` identifica a operação.

| Sufixo | Significado |
| --- | --- |
| CREATE | Não foi possível criar o arquivo em nenhuma das pastas temporárias |
| UNLINK | Falha ao remover a entrada do diretório. Pode ter restado um arquivo vazio com prefixo rust-sdk- |
| WRITE | Falha de escrita |
| SEEK | Falha ao voltar ao início |
| READ | Falha de leitura |
| DATA | Conteúdo ou tamanho diferente do esperado |
| CLOSE | Falha ao fechar o descritor |

### Etapa 9 — threads, sincronização e heap

O [exemplo threads](../rust/threads/src/lib.rs) cria duas threads com pthread_create. Cada uma reserva um vetor de 1.024 elementos pelo alocador do SDK. A thread principal aguarda as duas reservas por até 3.000 pausas de 1 ms, libera as tarefas e chama pthread_join para cada thread criada. Esse limite vale somente para a espera inicial. O teste verifica concorrência sem exigir execução simultânea em núcleos distintos.

Cada thread grava no próprio vetor os valores anteriores aos incrementos de um contador atômico. Para obter **Rust - THREADS OK**, as duas devem terminar, o contador deve chegar a 2.048 e a soma deve ser 2.096.128.

O [teste Docker](../docker/rust-test/threads.c) usa threads Linux reais e simula o heap e a notificação. Passaram os cenários normal, falha na segunda criação e falha na segunda reserva. O teste conferiu os joins e a ausência de blocos ativos antes do aviso. O usuário confirmou **Rust - THREADS OK** no PS5.

| Sufixo de THREADS FAIL | Operação |
| --- | --- |
| CREATE | Criação de uma das threads |
| HEAP | Reserva do vetor de uma thread |
| READY | As duas threads não ficaram prontas dentro da espera inicial |
| JOIN | Espera pelo término de uma thread |
| COUNT | Contador ou soma incorreta |

### Etapa 10 — relógio monotônico e espera

O [exemplo timer](../rust/timer/src/lib.rs) usa a [API de tempo](../rust/ps5-platform/src/time.rs) para medir três esperas de 50 ms com clock_gettime e nanosleep. O teste aceita até 1 ms de tolerância por intervalo e permite atrasos do escalonador. Ele não mede a precisão de um limitador de quadros.

O [teste Docker](../docker/rust-test/timer.c) confere a estrutura timespec e o identificador CLOCK_MONOTONIC nos headers de cada destino. A execução Linux passou com o relógio real e com falhas injetadas de leitura, espera e intervalo curto. Os testes unitários também verificaram entradas inválidas.

O usuário confirmou o TIMER OK na versão com dez etapas.

| Sufixo de TIMER FAIL | Significado |
| --- | --- |
| CLOCK | Erro ao consultar o relógio |
| RANGE | Relógio retornou um valor inválido |
| SLEEP | A espera falhou ou foi interrompida |
| BACKWARD | O relógio retrocedeu |
| SHORT | Algum intervalo foi inferior a 49 ms |

### Etapa 11 — comunicação entre threads

O [teste de canal](../rust/suite/src/channel.rs) usa uma posição compartilhada para transmitir os números de 1 a 64. A thread produtora só escreve quando a posição está vazia. A principal retira cada valor e verifica a sequência. Cada lado tem um orçamento total de 3.000 pausas de 1 ms. Esse limite não inclui o tempo de pthread_join.

A mensagem **[11/195] CHANNEL OK** confirma a entrega dos 64 valores em ordem e o término da produtora. Em caso de falha, CHANNEL FAIL indica CREATE (criação), TIMEOUT (espera), ORDER (sequência) ou JOIN (término). O Docker verificou a sequência completa e o diagnóstico de falha simulada de criação.

## O que vale portar

| Objetivo | Viabilidade e custo relativo | Trabalho necessário |
| --- | --- | --- |
| Incluir lógica Rust em um projeto C/C++ | Melhor ponto de partida, custo baixo para o experimento | Compilar uma biblioteca estática, exportar funções com ABI C e validar o ELF |
| Escrever a aplicação com main em Rust | Viável para o exemplo mínimo, custo médio para ampliar a cobertura | Declarar funções do SDK, encapsular operações inseguras e integrar Cargo ao build |
| Usar crates que exigem `std` | Incerto, custo alto | Validar ou implementar suporte a arquivos, tempo, rede, threads, TLS, erros e sincronização conforme as dependências |
| Reescrever o SDK em Rust | Custo muito alto e sem benefício demonstrado para consumir suas APIs | Manter compatibilidade binária com consumidores C, substituir o runtime por etapas e repetir os testes de cada componente |

Não encontrei crates Rust versionados nesta revisão. Os projetos que já consomem o SDK podem adotar Rust por módulo e continuar fixando a mesma revisão do fork.

## Restrições encontradas no código

* [Instalação](../platform/tools/setup-sdk.sh) — o fork combina os binários da release v0.45 com headers, ferramentas e a camada de plataforma desta árvore. Usar uma exportação da revisão fixada conforme o [guia da plataforma](../platform/README.md). Registrar a revisão de `.ps5-sdk-revision` junto às versões de Rust e LLVM.
* [Inicialização](../crt/crt.c) — o CRT chama `main(argc, argv, environ)`. Um pequeno `main` C pode chamar a aplicação Rust e devolver seu resultado. Isso preserva a inicialização e a finalização existentes.
* [Compilador](../host/bin/prospero-clang) — usa `x86_64-sie-ps5`, headers próprios, TLS emulado e semântica IEEE para subnormais. Também seleciona bibliotecas e trata diferenças do Clang 20 em diante. Essas opções de compilação não se propagam aos objetos gerados pelo rustc.
* [Linker](../host/bin/prospero-lld) — configura ELF x86-64, PIE por padrão, script de link e tamanho máximo de página de 16 KiB. Fazer a ligação final com `prospero-clang` e comparar com uma aplicação C equivalente.

## Histórico da primeira fase

A [lista de plataformas do rustc](https://doc.rust-lang.org/rustc/platform-support.html) inclui `x86_64-unknown-freebsd` e não lista PS5. Usar FreeBSD para gerar objetos ELF dos exemplos validados. A seleção ativa configurações de FreeBSD nas dependências. Não assumir compatibilidade de libc, estruturas do sistema, TLS ou chamadas de sistema.

### Resultado do teste no Docker Desktop

Na raiz do repositório, executar no PowerShell

```powershell
.\docker\rust-test\test.ps1
```

O [script](../docker/rust-test/test.ps1) usa Git e Docker no Windows, com acesso à internet. Ele cria a [imagem](../docker/rust-test/Dockerfile), exporta o SDK de HEAD sem alterações locais e compila as fontes locais em [rust/](../rust/). Os testes mistos ficam em [probe](../rust/probe/) com manifesto e lockfile próprios para isolar as combinações de features. A montagem direta da pasta temporária travou neste ambiente. O script usa `docker cp` e imprime a pasta de resultados em `artifacts/rust/<id>`. O contêiner é descartado e a imagem fica disponível localmente.

Teste da revisão `88d6e41` em Docker Desktop 4.103.0, LinuxKit x86-64, Rust/Cargo 1.91.1 e Clang 19.1.7. A compilação e a ligação passaram sem WSL2. O arquivo C puro tinha 111.208 bytes e o misto 111.376 bytes. O mapa confirmou a origem de `rust_sum` em `librust_probe.a`. Ambos apresentaram tipo DYN, três segmentos LOAD alinhados a 16 KiB e as mesmas três bibliotecas dinâmicas. Esses tamanhos correspondem à primeira versão do teste de soma.

### Segunda etapa — chamadas C → Rust → C

O teste passou no Docker e o usuário confirmou `BUFFER OK` no PS5. O mapa de ligação de `buffer.elf` contém `rust_buffer_test` e `c_fill`.

A notificação esperada é **C + Rust - BUFFER OK**. Primeiro o programa repete a soma. Em seguida, Rust reserva quatro bytes entre dois marcadores e chama C. O sufixo de falha indica a verificação que parou o teste.

| Mensagem | Verificação |
| --- | --- |
| SUM FAIL | A soma inicial falhou |
| BUFFER FAIL ZERO | Uma solicitação de zero bytes deve preservar todo o buffer e retornar zero |
| BUFFER FAIL LIMIT | Uma solicitação de cinco bytes deve ser recusada sem alterar a memória |
| BUFFER FAIL DATA | Uma solicitação de quatro bytes deve gravar 0, 1, 2 e 3 e preservar os marcadores |

### Terceira etapa — alocação dinâmica

O [módulo heap](../rust/probe/src/heap.rs) habilita `alloc` com a feature `heap`. A otimização `CARGO_PROFILE_RELEASE_LTO=fat` removeu a referência a `rust_eh_personality` que impedia a ligação com a biblioteca pré-compilada.

O Docker retornou `HEAP OK` usando memalign e free da libc do Linux. O arquivo `heap.elf` usa `ps5_heap_memalign` e `ps5_heap_free` da biblioteca do SDK. O usuário confirmou **HEAP OK** no PS5 após os testes de soma e buffer.

| Sufixo de HEAP FAIL | Verificação |
| --- | --- |
| VEC | Reserva inicial do vetor |
| GROW | Crescimento para 64 entradas preservando o valor 42 |
| ALIGN | Alinhamento de 64 bytes após crescimento |
| STRING | Reserva, conteúdo de String e dois blocos ativos |
| FREE | Contador de blocos volta a zero após descarte |

O contador supõe um teste isolado em uma thread. Ele verifica chamadas ao alocador e não mede a devolução de memória física ao sistema.

### Quarta etapa — ps5-sys

A [crate ps5-sys](../rust/ps5-sys/src/lib.rs) declara duas funções de [heap.h](../platform/include/ps5platform/heap.h) e a notificação do exemplo [hello_world](../samples/hello_world/main.c). O teste `sys.elf` repete as etapas anteriores e chama a notificação diretamente em Rust. A mensagem esperada é **Rust - PS5-SYS OK**. No Linux, uma função C simula a notificação e verifica os argumentos e o conteúdo do pedido. Essa simulação e a compilação cruzada passaram no Docker. O usuário confirmou a mensagem PS5-SYS OK no PS5.

### Quinta etapa — ps5-platform

A [API de notificação](../rust/ps5-platform/src/lib.rs) permite chamar `ps5_platform::notify("Olá")` sem usar `unsafe` na aplicação. A função aceita até 3074 bytes UTF-8 e reserva um byte para o terminador. Retorna `Result<(), NotifyError>` e distingue texto longo, byte nulo interno e erro do sistema. O sucesso informa que o sistema aceitou a chamada.

No Docker passaram os três testes unitários e a simulação em C que confere a estrutura inteira. O teste `platform.elf` repete soma, buffer e heap antes de pedir a notificação **Rust - PS5-PLATFORM OK**. O usuário confirmou PS5-PLATFORM OK no console.

### Sexta etapa — aplicação Rust com main próprio

O [projeto hello-rust](../rust/hello-rust/Cargo.toml) é uma aplicação mínima sem fonte C própria. O [main em Rust](../rust/hello-rust/src/lib.rs) usa a ABI C que o CRT espera e chama a API segura de notificação. O SDK continua responsável pela inicialização, pela ligação e pelas bibliotecas de sistema. A aplicação usa `no_std` e não requer heap.

A versão anterior do script gerava `app.elf` separadamente dos testes mistos. O mapa `app.map` confirma que a implementação de main veio de `libhello_rust.a`. O teste Linux com a notificação simulada confirmou retorno 0 em caso de sucesso e 1 em caso de erro. A compilação cruzada passou. O usuário confirmou **Rust - APP OK** no console com a segunda versão. Este exemplo não repete as etapas de buffer ou heap.

#### Diagnóstico da primeira versão de app.elf

O usuário não recebeu aviso no console com a primeira versão (94.504 bytes). Sem `.eh_frame_hdr`, o segundo segmento LOAD começava em `0x8e40`, na página de 16 KiB onde terminava o código. O script de ligação da release v0.45 aplica o alinhamento dessa região em `.eh_frame_hdr`.

O teste Docker agora usa `-Cforce-unwind-tables=yes` para a aplicação e verifica os deslocamentos e endereços de LOAD. A segunda versão (110.896 bytes) contém a seção e separa os segmentos em `0x0`, `0xc000` e `0x14000`. A notificação apareceu nessa versão. A causa exata da falha inicial não foi isolada.

### Como decidir se o teste passou

1. Confirmar que a referência C compila e funciona no ambiente de teste. Se falhar, resolver a instalação antes de avaliar Rust.
2. Conferir no mapa que `rust_sum` veio do arquivo Rust. Comparar classe ELF, máquina, tipo, alinhamento dos segmentos LOAD, dependências dinâmicas e realocações. Endereços e tamanhos podem variar. Investigar qualquer importação nova, símbolos de unwind, dependências do host ou TLS nativo antes de executar.
3. No mesmo ambiente de console, registrar para ambos a mensagem `SUM OK` e retorno zero quando observável. A compilação sozinha não basta. Repetir com uma chamada Rust → C que receba um buffer e tamanho, verificando também tamanho zero e limites.
4. Se houver incompatibilidade de geração de código, extrair o triple e o data layout do IR de um arquivo C compilado com `prospero-clang -S -emit-llvm`. Comparar com o IR Rust. Avaliar um [alvo personalizado](https://doc.rust-lang.org/rustc/targets/custom.html) com nightly fixado, `rust-src` e [Cargo build-std](https://doc.rust-lang.org/cargo/reference/unstable.html#build-std) para reconstruir `core`. Verificar se o backend LLVM aceita o alvo e produz as realocações necessárias. Um JSON por si só não garante esse suporte.
