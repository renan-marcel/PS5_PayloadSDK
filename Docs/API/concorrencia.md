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

## ps5_platform::sync

### `sync::RwLock`

```rust
pub struct RwLock<T> {
    state: AtomicUsize,
    data: UnsafeCell<T>,
}
```

Permite leitores simultâneos ou um escritor exclusivo. Sem garantia de ordem.

[Fonte · rust/ps5-platform/src/sync.rs L11](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L11)

### `sync::ReadGuard`

```rust
pub struct ReadGuard<'a, T>(&'a RwLock<T>);
```

Mantém uma leitura ativa até o descarte.

[Fonte · rust/ps5-platform/src/sync.rs L19](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L19)

### `sync::WriteGuard`

```rust
pub struct WriteGuard<'a, T>(&'a RwLock<T>, PhantomData<*mut ()>);
```

Mantém acesso exclusivo até o descarte.

[Fonte · rust/ps5-platform/src/sync.rs L20](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L20)

### `sync::Mutex`

```rust
pub struct Mutex<T>(RwLock<T>);
```

Protege um valor com exclusão mútua.

[Fonte · rust/ps5-platform/src/sync.rs L71](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L71)

### `sync::Semaphore`

```rust
pub struct Semaphore(AtomicUsize);
```

Limita a quantidade de permissões simultâneas.

[Fonte · rust/ps5-platform/src/sync.rs L82](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L82)

### `sync::Permit`

```rust
pub struct Permit<'a>(&'a Semaphore);
```

Reserva uma unidade enquanto estiver em uso.

[Fonte · rust/ps5-platform/src/sync.rs L84](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L84)

### `sync::Condvar`

```rust
pub struct Condvar(AtomicUsize);
```

Contador de notificações com espera ativa limitada. O contador volta a zero após o máximo de usize.

[Fonte · rust/ps5-platform/src/sync.rs L101](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L101)

### `sync::Barrier`

```rust
pub struct Barrier(AtomicUsize);
```

Barreira de rodada única com chegada e consulta separadas.

[Fonte · rust/ps5-platform/src/sync.rs L121](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L121)

### `sync::Once`

```rust
pub struct Once(AtomicUsize);
```

Controla uma inicialização única. Um pânico deixa a inicialização incompleta sem novas tentativas.

[Fonte · rust/ps5-platform/src/sync.rs L134](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L134)

### `sync::ReadGuard::Target`

```rust
type Target = T;
```

Tipo do valor protegido.

[Fonte · rust/ps5-platform/src/sync.rs L41](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L41) · Trait `Deref`

### `sync::WriteGuard::Target`

```rust
type Target = T;
```

Tipo do valor protegido.

[Fonte · rust/ps5-platform/src/sync.rs L53](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L53) · Trait `Deref`

### `sync::RwLock::new`

```rust
pub const fn new(value: T) -> Self
```

Armazena `value` sem leitores ou escritor ativo.

[Fonte · rust/ps5-platform/src/sync.rs L23](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L23)

### `sync::RwLock::try_read`

```rust
pub fn try_read(&self) -> Option<ReadGuard<'_, T>>
```

Retorna uma guarda compartilhada ou None em caso de disputa ou limite de leitores.

[Fonte · rust/ps5-platform/src/sync.rs L27](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L27)

### `sync::RwLock::try_write`

```rust
pub fn try_write(&self) -> Option<WriteGuard<'_, T>>
```

Retorna uma guarda exclusiva apenas se não houver outra guarda.

[Fonte · rust/ps5-platform/src/sync.rs L34](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L34)

### `sync::ReadGuard::deref`

```rust
fn deref(&self) -> &T
```

Empresta o valor para leitura durante a guarda.

[Fonte · rust/ps5-platform/src/sync.rs L42](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L42) · Trait `Deref`

### `sync::ReadGuard::drop`

```rust
fn drop(&mut self)
```

Libera uma leitura.

[Fonte · rust/ps5-platform/src/sync.rs L49](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L49) · Trait `Drop`

### `sync::WriteGuard::deref`

```rust
fn deref(&self) -> &T
```

Empresta o valor protegido.

[Fonte · rust/ps5-platform/src/sync.rs L54](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L54) · Trait `Deref`

### `sync::WriteGuard::deref_mut`

```rust
fn deref_mut(&mut self) -> &mut T
```

Empresta o valor para escrita exclusiva.

[Fonte · rust/ps5-platform/src/sync.rs L61](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L61) · Trait `DerefMut`

### `sync::WriteGuard::drop`

```rust
fn drop(&mut self)
```

Publica as alterações e libera o acesso.

[Fonte · rust/ps5-platform/src/sync.rs L68](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L68) · Trait `Drop`

### `sync::Mutex::new`

```rust
pub const fn new(value: T) -> Self
```

Cria o mutex livre com o valor inicial.

[Fonte · rust/ps5-platform/src/sync.rs L77](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L77)

### `sync::Mutex::try_lock`

```rust
pub fn try_lock(&self) -> Option<WriteGuard<'_, T>>
```

Retorna uma guarda exclusiva ou None se ocupado.

[Fonte · rust/ps5-platform/src/sync.rs L79](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L79)

### `sync::Semaphore::new`

```rust
pub const fn new(capacity: usize) -> Self
```

Define a capacidade. Zero impede qualquer aquisição.

[Fonte · rust/ps5-platform/src/sync.rs L87](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L87)

### `sync::Semaphore::try_acquire`

```rust
pub fn try_acquire(&self) -> Option<Permit<'_>>
```

Obtém uma permissão se houver saldo ou retorna None.

[Fonte · rust/ps5-platform/src/sync.rs L89](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L89)

### `sync::Permit::drop`

```rust
fn drop(&mut self)
```

Devolve a unidade ao semáforo.

[Fonte · rust/ps5-platform/src/sync.rs L96](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L96) · Trait `Drop`

### `sync::Condvar::new`

```rust
pub const fn new() -> Self
```

Começa sem notificações.

[Fonte · rust/ps5-platform/src/sync.rs L104](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L104)

### `sync::Condvar::snapshot`

```rust
pub fn snapshot(&self) -> usize
```

Leia a geração antes de verificar a condição sob o mutex.

[Fonte · rust/ps5-platform/src/sync.rs L106](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L106)

### `sync::Condvar::notify_all`

```rust
pub fn notify_all(&self)
```

Avança a geração após mudar a condição compartilhada.

[Fonte · rust/ps5-platform/src/sync.rs L108](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L108)

### `sync::Condvar::wait_changed`

```rust
pub fn wait_changed(&self, snapshot: usize, spins: usize) -> bool
```

Solte o mutex antes da chamada. Consulta a geração por até `spins` iterações e faz uma leitura final. Readquira o mutex e confira a condição novamente.

[Fonte · rust/ps5-platform/src/sync.rs L111](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L111)

### `sync::Barrier::new`

```rust
pub const fn new(participants: usize) -> Self
```

Define o número de participantes. Zero deixa a barreira pronta.

[Fonte · rust/ps5-platform/src/sync.rs L124](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L124)

### `sync::Barrier::arrive`

```rust
pub fn arrive(&self) -> Option<bool>
```

Registra uma chegada por participante. Retorna Some(true) para o último, Some(false) para os anteriores e None para excesso.

[Fonte · rust/ps5-platform/src/sync.rs L127](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L127)

### `sync::Barrier::is_ready`

```rust
pub fn is_ready(&self) -> bool
```

Indica se todas as chegadas ocorreram.

[Fonte · rust/ps5-platform/src/sync.rs L131](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L131)

### `sync::Once::new`

```rust
pub const fn new() -> Self
```

Cria o controle ainda sem inicialização.

[Fonte · rust/ps5-platform/src/sync.rs L137](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L137)

### `sync::Once::try_call_once`

```rust
pub fn try_call_once(&self, init: impl FnOnce()) -> bool
```

Executa `init` uma vez. Retorna false se outra chamada iniciou ou terminou.

[Fonte · rust/ps5-platform/src/sync.rs L140](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L140)

### `sync::Once::is_completed`

```rust
pub fn is_completed(&self) -> bool
```

Confirma que a inicialização retornou e publicou suas alterações.

[Fonte · rust/ps5-platform/src/sync.rs L147](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L147)
