# Referência do SDK

Use esta referência para escolher uma interface, conferir parâmetros e saber quem libera cada recurso. Na busca do site, digite o nome de uma função, método ou campo, como `ps5_heap_stats`, `read_exact` ou `dropped_frames`.

## Escolha a interface

| Tarefa | Onde consultar | Decisão importante |
| --- | --- | --- |
| Enviar avisos, alocar ou gravar arquivos em Rust | [Aplicação](API/rust.md) | `notify` confirma o aceite da mensagem. `TempFile::close` permite observar falhas de fechamento. |
| Coordenar threads e prazos | [Tempo e concorrência](API/concorrencia.md) | `Worker::join` aguarda a tarefa. `Channel` permite esvaziar a fila após fechar. |
| Integrar Rust com a ABI C | [ps5-sys](API/ffi.md) | Verifique layout, tamanho, alinhamento e alvo de compilação. |
| Usar C++ | [Três exemplos](API/cpp.md) | Os programas combinam funções livres e tipos da biblioteca padrão. |
| Entender consumo de memória | [Heap e reservas](API/memoria.md) | O pico mapeado difere dos bytes ocupados. |
| Capturar áudio | [Microfone e AudioIn](API/audio.md) | Dimensione a fila em quadros. Confira descartes antes de fechar. |
| Gerenciar arquivos e transferências | [Descritores e fluxos](API/io.md) | Separe o enfileiramento da confirmação final de escrita. |
| Consultar as interfaces de apresentação | [VideoOut e AGC](API/video.md) | Verifique se a função é uma declaração de serviço externo. |
| Obter diagnósticos | [Sistema e CPU](API/sistema.md) | A CPU atual pode mudar após a consulta. |
| Portar chamadas da libc | [Compatibilidade POSIX](API/libc.md) e [texto e runtime](API/texto.md) | Há respostas simuladas para espaço em disco e operações sem suporte. |
| Ler o código de UFS | [libufs](API/ufs.md) | Os dados de inode dependem do contexto do disco. |
| Investigar o funcionamento interno | [Estruturas C](API/internos.md) e [suíte e template Rust](API/suite.md) | Esses tipos pertencem à implementação e aos exemplos. |

## Da aplicação à plataforma

Em Rust, `ps5_platform::heap::stats()` cria uma estrutura inicializada e passa seu endereço a `ps5_sys::ps5_heap_stats`. Na implementação C, `ps5_heap_stats` escreve os contadores das arenas. O wrapper devolve uma cópia. C e C++ podem chamar a função diretamente pelo mesmo cabeçalho, que usa `extern "C"` ao compilar em C++.

### Consultar o heap em C

```c
#include <ps5platform/heap.h>

size_t pico_mapeado(void) {
    struct ps5_heap_stats dados = {0};
    ps5_heap_stats(&dados);
    return dados.peak_bytes;
}
```

### Consultar o heap em C++

```cpp
#include <ps5platform/heap.h>

size_t bytes_em_uso() {
    struct ps5_heap_stats dados{};
    ps5_heap_stats(&dados);
    return dados.in_use_bytes;
}
```

A palavra `struct` distingue o tipo da função homônima. Os dois trechos precisam da biblioteca de plataforma na ligação. O heap pode apresentar valores zerados antes da primeira alocação. Para medir a disponibilidade de memória direta, consulte `ps5_memory_query` e verifique seu retorno.

### Ler e fechar um arquivo temporário em Rust

```rust
use ps5_platform::fs::{Error, TempFile};

pub fn conferir() -> Result<bool, Error> {
    let mut arquivo = TempFile::new()?;
    arquivo.write_all(b"SDK")?;
    arquivo.rewind()?;
    let mut dados = [0_u8; 3];
    arquivo.read_exact(&mut dados)?;
    arquivo.close()?;
    Ok(&dados == b"SDK")
}
```

Após a escrita, o cursor está no fim. Sem `rewind`, a leitura dos três bytes produziria `UnexpectedEof`. O operador `?` propaga o primeiro erro. Se o arquivo ainda existir ao sair da função, `Drop` tenta fechá-lo. O fechamento explícito no caminho de sucesso permite propagar `Error::Close`.

## Como interpretar a cobertura

As assinaturas acompanham os fontes do repositório. Os links de implementação distinguem o código local das declarações de serviços externos. Os tipos Rust mostram também campos privados para explicar o estado interno. Use os métodos públicos para acessar esse estado. O Rustdoc do site acompanha a versão publicada.

A referência cobre os módulos de aplicação de `ps5-platform` e `ps5-sys`, os três programas C++, a camada de plataforma C indicada no índice e libufs. Os exemplos C++ usam `std::thread`, `std::vector`, `std::string` e `std::string_view`. O projeto não define uma hierarquia própria de classes C++.

O catálogo não inclui as bibliotecas importadas do FreeBSD e Khronos, stubs gerados, macros em geral, rotinas de sondagem, descoberta de serviços, elevação de privilégios ou acesso privilegiado ao sistema. A seção interna é complementar e não constitui uma API estável. A presença de uma assinatura não comprova execução no console.

Consulte também [compilação em C e C++](Plataforma.md), [projetos Rust](Rust.md) e [manutenção da referência](Pages.md).
