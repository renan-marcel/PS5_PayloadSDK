# Exemplos Rust para PS5

Esta pasta acompanha os 24 diretórios de [samples](../../samples). O projeto Cargo é independente da suíte e usa as crates locais `ps5-platform` e `ps5-sys`. As aplicações para o console usam `no_std`, recebem argumentos do CRT e devolvem um código de saída.

## Validação no PS5

Renan confirmou que os **25 executáveis funcionaram no PS5**, incluindo os seis exemplos adaptados no escopo descrito abaixo. O conjunto corresponde aos [fontes dos exemplos em 8f58cae](https://github.com/renan-marcel/PS5_PayloadSDK/tree/8f58cae/rust/samples). O firmware e os registros individuais de execução não foram informados.

Esta validação manual é independente das 135 etapas da suíte. Os testes no Docker usam serviços simulados. Ao repetir os testes no console, registre o firmware, o nome do ELF, o resultado observado e o hash do arquivo em `SHA256SUMS`.

## Compilar no Windows

Com Docker Desktop em execução, abra o PowerShell na raiz do repositório e execute

```powershell
.\rust\samples\build.ps1
```

A saída padrão é `C:\Dev\output\rust-samples`. Para mudar a pasta, passe `-OutputDir`. O script verifica os hashes em `SHA256SUMS` após copiar 25 ELFs e três bibliotecas compartilhadas. O exemplo CMake corresponde a dois programas. O arquivo `suite.elf` permanece separado.

O Docker usa o SDK C da revisão Git atual e os arquivos Rust da árvore de trabalho. A primeira execução requer acesso à Internet para obter a imagem e o SDK. O comando não envia nada ao console.

## Qual exemplo executar

Comece por [hello_world](hello_world/main.rs). A notificação esperada é **Hello, world!**. A maioria dos outros exemplos usa a saída padrão. Para esses exemplos, acompanhe o terminal do carregador. Uma tela sem aviso, por si só, não indica erro.

| Exemplo | Comportamento no console |
| --- | --- |
| [hello_world](hello_world/main.rs) | Envia uma notificação simples por `ps5_platform::notify`. |
| [hello_argv](hello_argv/main.rs) | Imprime um argumento por linha, ignorando o nome do programa. |
| [hello_stdio](hello_stdio/main.rs) | Lê até 254 bytes da entrada padrão e responde com uma saudação. Usa anonymous se o fluxo já acabou. |
| [notify_debug](notify_debug/main.rs) | Mostra o nome do programa e o primeiro argumento. Rejeita UTF-8 inválido e mensagens acima de 3074 bytes. |
| [notify](notify/main.rs) | Envia um toast JSON com ícone predefinido e mensagem. Omite o atalho de configuração do exemplo nativo. |
| [hello_cxx](hello_cxx/main.rs) | Ordena cinco inteiros em uma thread e trata o erro 42 com Result. |
| [hello_cxx23](hello_cxx23/main.rs) | Usa iteradores e trata o erro 1337. Os dois exemplos usam arrays e aguardam a thread com join. |
| [hello_cmake](hello_cmake/main.rs) | Mostra o PID. O [projeto CMake](hello_cmake/CMakeLists.txt) gera dois executáveis. |
| [hello_cmake_cpp](hello_cmake/cpp.rs) | Reutiliza a tarefa de ordenação e tratamento de erro de hello_cxx. |
| [hello_meson](hello_meson/meson.build) | Imprime a saudação da versão Meson. |
| [hello_sprx](hello_sprx/main.rs) | Obtém 64 bytes de libSceRandom e os exibe em quatro linhas. |
| [hello_dlfcn](hello_dlfcn/main.rs) | Abre libSceRandom dinamicamente, consulta a função de números aleatórios, fecha o módulo e confere os símbolos do próprio programa. |
| [hello_so](hello_so/main.rs) | Demonstra dependências entre bibliotecas Rust. Espera `librustA.so`, `librustB.so` e `librusttest.so` em `/data`. O ELF isolado depende desses arquivos. |
| [relocatable_linking](relocatable_linking/main.rs) | Combina dois objetos Rust com `ld.lld -r` antes da ligação final. |
| [browser](browser/main.rs) | Abre a URL HTTP ou HTTPS do primeiro argumento. Por padrão usa `https://example.org/`. |
| [http2_get](http2_get/main.rs) | Faz GET na URL do primeiro argumento, com o mesmo padrão de browser. Imprime o corpo em HTTP 200 e retorna zero. Libera os recursos na ordem inversa em caso de erro. |
| [hwinfo](hwinfo/main.rs) | Mostra modelo, temperaturas e frequência. Solicite explicitamente `--serial` para exibir o número de série. |
| [mntinfo](mntinfo/main.rs) | Mostra origem, ponto de montagem, tipo e flags retornados por getmntinfo. |
| [microphone_stream](microphone_stream/main.rs) | Usa o microfone do usuário conectado. Calcula pico, média dos quadrados e descartes durante 30 segundos de áudio. Encerra após um segundo sem dados. Não armazena nem transmite gravações. |

## Adaptações com escopo reduzido

Estes seis programas mantêm os nomes de origem para facilitar a comparação. Não reproduzem as operações privilegiadas dos originais.

| Exemplo | Escopo do porte |
| --- | --- |
| [arbitrary_syscall](arbitrary_syscall/main.rs) | Obtém o próprio PID pela função getpid da libc. |
| [hello_kenv](hello_kenv/main.rs) | Incrementa payload.counter no ambiente do processo. A alteração vale apenas durante a execução. |
| [list_files](list_files/main.rs) | Percorre o diretório atual até 32 níveis, sem seguir links simbólicos. Falha se um caminho ultrapassar 1023 bytes. |
| [ps](ps/main.rs) | Exibe PID, PID do pai, UID e nome do próprio processo. |
| [test_privileges](test_privileges/main.rs) | Verifica se a aplicação consegue criar e fechar um arquivo temporário. |
| [install_app](install_app/main.rs) | Reproduz apenas a saudação do aplicativo. Não gera pacote nem instala títulos. |

## Arquitetura e testes

[O suporte comum](src/lib.rs) concentra o ponto de entrada, a vida útil de argv, a saída textual e as verificações de URL. O [build Linux](build.sh) gera as bibliotecas estáticas para `x86_64-unknown-freebsd` e usa `prospero-clang` na ligação. Os adaptadores C de [list_files](list_files/abi.c) e [mntinfo](mntinfo/abi.c) mantêm os layouts de dirent, stat e statfs nos cabeçalhos nativos.

Quando disponíveis, CMake e Meson com Ninja fazem a ligação dos exemplos correspondentes. A imagem mínima usa a ligação direta dos mesmos arquivos Rust. Para compilar só uma biblioteca estática, execute nesta pasta

```bash
cargo build --locked --release --target x86_64-unknown-freebsd --example hello_world
```

Os testes unitários rodam com `cargo test --locked`. Os [testes de host](tests/host.sh) exercitam os programas no Linux com serviços simulados. A verificação final lê os cabeçalhos ELF e confere o símbolo main. Esses testes não confirmam o comportamento dos serviços reais do PS5.

Os portes têm como base os exemplos deste repositório de John Törnblom, cragson e LightningMods e a camada de áudio de Mihawk. Consulte os avisos de autoria e licença nos [fontes originais](../../samples).
