# Rust · Tempo e concorrência

[Referência do SDK](../Referencia.md)

As filas armazenam valores por cópia. O prazo começa com a leitura do relógio. A primeira tentativa ocorre mesmo com prazo zero. As novas tentativas pedem pausas de até 1 ms.

## ps5_platform::time

### `time::Instant`

```rust
pub struct Instant(Duration);
```

Guarda uma `Duration` privada obtida do relógio monotônico. Compare instantes da mesma origem.

[Fonte · rust/ps5-platform/src/time.rs L7](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/time.rs#L7)

### `time::Error`

```rust
pub enum Error {
    Clock,
    Range,
    Sleep,
}
```

`Clock` indica falha de consulta, `Range` indica intervalo inválido e `Sleep` indica falha ou interrupção da espera.

[Fonte · rust/ps5-platform/src/time.rs L18](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/time.rs#L18)

### `time::Instant::now`

```rust
pub fn now() -> Result<Self, Error>
```

Captura o instante monotônico atual. Pode propagar Clock ou Range.

[Fonte · rust/ps5-platform/src/time.rs L10](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/time.rs#L10)

### `time::Instant::elapsed`

```rust
pub fn elapsed(self) -> Result<Duration, Error>
```

Mede o intervalo desde o instante capturado. Uma diferença negativa gera Range.

[Fonte · rust/ps5-platform/src/time.rs L12](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/time.rs#L12)

### `time::realtime`

```rust
pub fn realtime() -> Result<Duration, Error>
```

Retorna a duração desde a época Unix segundo o relógio do sistema. Ajustes de hora afetam a leitura.

[Fonte · rust/ps5-platform/src/time.rs L32](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/time.rs#L32)

### `time::resolution`

```rust
pub fn resolution() -> Result<Duration, Error>
```

Obtém a resolução do relógio monotônico como `Duration`. O escalonador pode introduzir atrasos maiores.

[Fonte · rust/ps5-platform/src/time.rs L40](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/time.rs#L40)

### `time::monotonic`

```rust
pub fn monotonic() -> Result<Duration, Error>
```

Devolve uma duração desde uma origem indefinida. Use diferenças para medir intervalos.

[Fonte · rust/ps5-platform/src/time.rs L49](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/time.rs#L49)

### `time::sleep`

```rust
pub fn sleep(duration: Duration) -> Result<(), Error>
```

Suspende a thread por `duration` em uma tentativa. Segundos fora de i64 geram Range. Interrupção gera Sleep.

[Fonte · rust/ps5-platform/src/time.rs L58](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/time.rs#L58)

## ps5_platform::thread

### `thread::Worker`

```rust
pub struct Worker(Option<ps5_sys::Pthread>);
```

Guarda um identificador opcional privado. Ao consumi-lo, join retira o identificador para impedir uma segunda espera.

[Fonte · rust/ps5-platform/src/thread.rs L12](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L12)

### `thread::Error`

```rust
pub enum Error {
    Create(i32),
    Join(i32),
}
```

`Create` guarda o código de criação da thread. `Join` guarda o código da espera.

[Fonte · rust/ps5-platform/src/thread.rs L5](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L5)

### `thread::spawn`

```rust
pub fn spawn<F: Fn() + Sync + 'static>(task: &'static F) -> Result<Worker, Error>
```

Executa `task` uma vez em uma thread e devolve `Worker` ou Create. A referência precisa durar todo o programa e permitir compartilhamento entre threads.

[Fonte · rust/ps5-platform/src/thread.rs L23](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L23)

### `thread::Worker::join`

```rust
pub fn join(mut self) -> Result<(), Error>
```

Consome o Worker e aguarda o fim da tarefa. Retorna Join com o código nativo em caso de falha.

[Fonte · rust/ps5-platform/src/thread.rs L46](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L46)

### `thread::Worker::drop`

```rust
fn drop(&mut self)
```

Aguarda a tarefa se ainda houver um identificador. Pode bloquear e ignora o erro da espera.

[Fonte · rust/ps5-platform/src/thread.rs L50](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L50) · Trait `Drop`

## ps5_platform::channel

### `channel::Channel`

```rust
pub struct Channel<const N: usize> {
    gate: AtomicBool,
    closed: AtomicBool,
    head: AtomicUsize,
    len: AtomicUsize,
    slots: [AtomicUsize; N],
}
```

Fila FIFO de até N valores `usize`. Os campos privados `gate` e `closed` controlam acesso e encerramento. `head` aponta para a saída, `len` conta itens e `slots` guarda os valores.

[Fonte · rust/ps5-platform/src/channel.rs L17](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L17)

### `channel::Error`

```rust
pub enum Error {
    Busy,
    Empty,
    Full,
    Closed,
    Timeout,
    Clock(time::Error),
}
```

`Busy` indica disputa pelo acesso. `Empty` e `Full` refletem ocupação. `Closed` sinaliza encerramento, `Timeout` indica prazo esgotado e `Clock` preserva o erro de tempo.

[Fonte · rust/ps5-platform/src/channel.rs L6](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L6)

### `channel::Channel::new`

```rust
pub const fn new() -> Self
```

Cria uma fila aberta e vazia. N deve ser maior que zero ou a asserção falha.

[Fonte · rust/ps5-platform/src/channel.rs L26](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L26)

### `channel::Channel::try_send`

```rust
pub fn try_send(&self, value: usize) -> Result<(), Error>
```

Tenta inserir `value` uma vez. Pode retornar Busy, Closed ou Full sem inserir o valor.

[Fonte · rust/ps5-platform/src/channel.rs L45](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L45)

### `channel::Channel::try_recv`

```rust
pub fn try_recv(&self) -> Result<usize, Error>
```

Retira o item mais antigo. Pode retornar Busy ou Empty. Após o fechamento, esgota os itens antes de retornar Closed.

[Fonte · rust/ps5-platform/src/channel.rs L56](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L56)

### `channel::Channel::try_close`

```rust
pub fn try_close(&self) -> Result<(), Error>
```

Tenta impedir novos envios sem descartar itens pendentes. Pode retornar Busy.

[Fonte · rust/ps5-platform/src/channel.rs L70](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L70)

### `channel::Channel::send_timeout`

```rust
pub fn send_timeout(&self, value: usize, limit: Duration) -> Result<(), Error>
```

Tenta enviar `value` e repete em caso de disputa ou fila cheia até `limit`. Propaga Closed, Timeout ou Clock.

[Fonte · rust/ps5-platform/src/channel.rs L75](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L75)

### `channel::Channel::recv_timeout`

```rust
pub fn recv_timeout(&self, limit: Duration) -> Result<usize, Error>
```

Tenta receber e repete em caso de disputa ou fila vazia até `limit`. Retorna um valor, Closed, Timeout ou Clock.

[Fonte · rust/ps5-platform/src/channel.rs L80](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L80)

### `channel::Channel::default`

```rust
fn default() -> Self
```

Equivale a new com a mesma capacidade N.

[Fonte · rust/ps5-platform/src/channel.rs L86](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L86) · Trait `Default`
