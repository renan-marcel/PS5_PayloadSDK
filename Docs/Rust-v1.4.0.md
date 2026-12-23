# Rust SDK v1.4.0 — memória e concorrência

Esta versão de desenvolvimento mantém os 180 identificadores da [suíte e dos relatórios](Rust-v1.3.0.md). Os novos métodos são opcionais.

## Reutilizar memória

Com o recurso `alloc`, `heap::try_resize_buffer` conserva o prefixo e a capacidade ao reduzir o tamanho. O crescimento zera os bytes novos, inclusive os que voltam a ficar visíveis. Uma falha de reserva preserva o vetor. Reduzir o tamanho não apaga dados sensíveis da capacidade ociosa.

```rust
use ps5_platform::heap::{try_buffer, try_resize_buffer};

let mut bytes = try_buffer(4096)?;
bytes[0] = 42;
try_resize_buffer(&mut bytes, 32)?;
try_resize_buffer(&mut bytes, 4096)?;
assert_eq!(bytes[0], 42);
assert_eq!(bytes[32], 0);
```

A suíte consulta a memória uma vez na etapa 136 e usa a mesma leitura nas etapas 137–140. A etapa 144 gera o relatório completo para 145–150. Se a coleta falhar, a suíte pula as etapas dependentes. As sondagens com buffers pequenos continuam independentes. Chamadas públicas de diagnóstico continuam consultando o sistema.

## Escolher um prazo

`thread::wait_until` usa o relógio monotônico. A primeira tentativa ocorre mesmo com prazo zero. Quando a operação retorna `None`, a espera começa com oito rodadas curtas de instruções de pausa e depois solicita suspensões de 50 µs até 1 ms, limitadas pelo tempo restante. O escalonador pode retomar a thread mais tarde. A função não interrompe uma chamada bloqueante.

- `Mutex::lock_timeout` e `Semaphore::acquire_timeout` devolvem `Ok(None)` ao expirar. Descartar a guarda ou a permissão libera o recurso.
- `Condvar::wait_changed_timeout` observa uma geração. Leia o contador sob o mutex, solte a guarda antes da espera e volte a conferir a condição sob o mutex.
- `Barrier::wait_ready_timeout` observa as chegadas. Cada participante deve chamar `arrive` uma única vez, mesmo após um prazo expirado.
- Os canais repetem apenas tentativas com fila vazia, cheia ou ocupada. Erros de temporização são propagados.

Consulte as [assinaturas e os parâmetros de concorrência](API/concorrencia.md).

## Como medir

No Linux, execute a partir de `rust/` com o mesmo compilador e perfil em ambas as revisões. Para medir a anterior, copie apenas o arquivo de benchmark para `ps5-platform/tests/performance.rs`.

```sh
cargo test --release -p ps5-platform --test performance -- --ignored --nocapture
```

Medianas de cinco execuções no Docker Linux x86-64, em microssegundos. O tempo de CPU inclui as threads do processo.

| Carga | Tempo v1.3.0 | Tempo v1.4.0 | CPU v1.3.0 | CPU v1.4.0 |
| --- | ---: | ---: | ---: | ---: |
| 512 idas e voltas | 593261 | 2993 | 5753 | 664 |
| 1024 mensagens de dois produtores | 146026 | 4236 | 2640 | 1202 |

## Validação no PS5

No firmware 13.60 via PS5Launcher, o CSV silencioso da revisão `45ba240` registrou 175 aprovações, uma falha e quatro etapas puladas. A consulta 136 retornou `MEMORY FAIL ZERO TOTAL`. As etapas 137–140 dependem dessa leitura. A validação completa de memória direta continua pendente.

| Medida | v1.3.0 | v1.4.0 |
| --- | ---: | ---: |
| Suíte silenciosa | 2187 ms | 2146 ms |
| Canal da etapa 11 | 88924 µs | 88062 µs |
| FIFO da etapa 105 | 4825 µs | 405 µs |

Há uma execução por versão no console. Para avaliar uma regressão, repita no mesmo modo, compare `active_us` por etapa e separe o tempo de apresentação dos alertas. Os tempos do Docker dependem do escalonamento do host.
