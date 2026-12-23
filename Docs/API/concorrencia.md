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

[Fonte · rust/ps5-platform/src/thread.rs L37](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L37)

### `thread::Error`

```rust
pub enum Error {
    Create(i32),
    Join(i32),
}
```

`Create` guarda o código de criação da thread. `Join` guarda o código da espera.

[Fonte · rust/ps5-platform/src/thread.rs L30](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L30)

### `thread::wait_until`

```rust
pub fn wait_until<T>(limit: Duration, mut poll: impl FnMut() -> Option<T>) -> Result<Option<T>, time::Error>
```

Chama `poll` imediatamente, mesmo com prazo zero. Some encerra a espera e None pede nova tentativa. Retorna Ok(None) ao expirar ou Err em falha do relógio ou da pausa. Use uma função curta e não bloqueante.

[Fonte · rust/ps5-platform/src/thread.rs L8](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L8)

### `thread::spawn`

```rust
pub fn spawn<F: Fn() + Sync + 'static>(task: &'static F) -> Result<Worker, Error>
```

Executa `task` uma vez em uma thread e devolve `Worker` ou Create. A referência precisa durar todo o programa e permitir compartilhamento entre threads.

[Fonte · rust/ps5-platform/src/thread.rs L48](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L48)

### `thread::Worker::join`

```rust
pub fn join(mut self) -> Result<(), Error>
```

Consome o Worker e aguarda o fim da tarefa. Retorna Join com o código nativo em caso de falha.

[Fonte · rust/ps5-platform/src/thread.rs L71](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L71)

### `thread::Worker::drop`

```rust
fn drop(&mut self)
```

Aguarda a tarefa se ainda houver um identificador. Pode bloquear e ignora o erro da espera.

[Fonte · rust/ps5-platform/src/thread.rs L75](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/thread.rs#L75) · Trait `Drop`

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

[Fonte · rust/ps5-platform/src/channel.rs L46](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L46)

### `channel::Channel::try_recv`

```rust
pub fn try_recv(&self) -> Result<usize, Error>
```

Retira o item mais antigo. Pode retornar Busy ou Empty. Após o fechamento, esgota os itens antes de retornar Closed.

[Fonte · rust/ps5-platform/src/channel.rs L57](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L57)

### `channel::Channel::try_close`

```rust
pub fn try_close(&self) -> Result<(), Error>
```

Tenta impedir novos envios sem descartar itens pendentes. Pode retornar Busy.

[Fonte · rust/ps5-platform/src/channel.rs L71](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L71)

### `channel::Channel::send_timeout`

```rust
pub fn send_timeout(&self, value: usize, limit: Duration) -> Result<(), Error>
```

Tenta enviar `value` e repete em caso de disputa ou fila cheia até `limit`. Propaga Closed, Timeout ou Clock.

[Fonte · rust/ps5-platform/src/channel.rs L76](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L76)

### `channel::Channel::recv_timeout`

```rust
pub fn recv_timeout(&self, limit: Duration) -> Result<usize, Error>
```

Tenta receber e repete em caso de disputa ou fila vazia até `limit`. Retorna um valor, Closed, Timeout ou Clock.

[Fonte · rust/ps5-platform/src/channel.rs L81](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L81)

### `channel::Channel::default`

```rust
fn default() -> Self
```

Equivale a new com a mesma capacidade N.

[Fonte · rust/ps5-platform/src/channel.rs L87](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/channel.rs#L87) · Trait `Default`

## ps5_platform::sync

### `sync::RwLock`

```rust
pub struct RwLock<T> {
    state: AtomicUsize,
    data: UnsafeCell<T>,
}
```

Permite leitores simultâneos ou um escritor exclusivo. Sem garantia de ordem.

[Fonte · rust/ps5-platform/src/sync.rs L13](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L13)

### `sync::ReadGuard`

```rust
pub struct ReadGuard<'a, T>(&'a RwLock<T>);
```

Mantém uma leitura ativa até o descarte.

[Fonte · rust/ps5-platform/src/sync.rs L21](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L21)

### `sync::WriteGuard`

```rust
pub struct WriteGuard<'a, T>(&'a RwLock<T>, PhantomData<*mut ()>);
```

Mantém acesso exclusivo até o descarte.

[Fonte · rust/ps5-platform/src/sync.rs L22](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L22)

### `sync::Mutex`

```rust
pub struct Mutex<T>(RwLock<T>);
```

Protege um valor com exclusão mútua.

[Fonte · rust/ps5-platform/src/sync.rs L74](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L74)

### `sync::Semaphore`

```rust
pub struct Semaphore(AtomicUsize);
```

Limita a quantidade de permissões simultâneas.

[Fonte · rust/ps5-platform/src/sync.rs L90](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L90)

### `sync::Permit`

```rust
pub struct Permit<'a>(&'a Semaphore);
```

Reserva uma unidade enquanto estiver em uso.

[Fonte · rust/ps5-platform/src/sync.rs L92](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L92)

### `sync::Condvar`

```rust
pub struct Condvar(AtomicUsize);
```

Contador de notificações com espera ativa limitada. O contador volta a zero após o máximo de usize.

[Fonte · rust/ps5-platform/src/sync.rs L114](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L114)

### `sync::Barrier`

```rust
pub struct Barrier(AtomicUsize);
```

Barreira de rodada única com chegada e consulta separadas.

[Fonte · rust/ps5-platform/src/sync.rs L140](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L140)

### `sync::Once`

```rust
pub struct Once(AtomicUsize);
```

Controla uma inicialização única. Um pânico deixa a inicialização incompleta sem novas tentativas.

[Fonte · rust/ps5-platform/src/sync.rs L158](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L158)

### `sync::ReadGuard::Target`

```rust
type Target = T;
```

Tipo do valor protegido.

[Fonte · rust/ps5-platform/src/sync.rs L44](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L44) · Trait `Deref`

### `sync::WriteGuard::Target`

```rust
type Target = T;
```

Tipo do valor protegido.

[Fonte · rust/ps5-platform/src/sync.rs L56](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L56) · Trait `Deref`

### `sync::RwLock::new`

```rust
pub const fn new(value: T) -> Self
```

Armazena `value` sem leitores ou escritor ativo.

[Fonte · rust/ps5-platform/src/sync.rs L25](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L25)

### `sync::RwLock::try_read`

```rust
pub fn try_read(&self) -> Option<ReadGuard<'_, T>>
```

Retorna uma guarda compartilhada ou None em caso de disputa ou limite de leitores.

[Fonte · rust/ps5-platform/src/sync.rs L29](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L29)

### `sync::RwLock::try_write`

```rust
pub fn try_write(&self) -> Option<WriteGuard<'_, T>>
```

Retorna uma guarda exclusiva apenas se não houver outra guarda.

[Fonte · rust/ps5-platform/src/sync.rs L36](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L36)

### `sync::ReadGuard::deref`

```rust
fn deref(&self) -> &T
```

Empresta o valor para leitura durante a guarda.

[Fonte · rust/ps5-platform/src/sync.rs L45](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L45) · Trait `Deref`

### `sync::ReadGuard::drop`

```rust
fn drop(&mut self)
```

Libera uma leitura.

[Fonte · rust/ps5-platform/src/sync.rs L52](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L52) · Trait `Drop`

### `sync::WriteGuard::deref`

```rust
fn deref(&self) -> &T
```

Empresta o valor protegido.

[Fonte · rust/ps5-platform/src/sync.rs L57](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L57) · Trait `Deref`

### `sync::WriteGuard::deref_mut`

```rust
fn deref_mut(&mut self) -> &mut T
```

Empresta o valor para escrita exclusiva.

[Fonte · rust/ps5-platform/src/sync.rs L64](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L64) · Trait `DerefMut`

### `sync::WriteGuard::drop`

```rust
fn drop(&mut self)
```

Publica as alterações e libera o acesso.

[Fonte · rust/ps5-platform/src/sync.rs L71](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L71) · Trait `Drop`

### `sync::Mutex::new`

```rust
pub const fn new(value: T) -> Self
```

Cria o mutex livre com o valor inicial.

[Fonte · rust/ps5-platform/src/sync.rs L80](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L80)

### `sync::Mutex::lock_timeout`

```rust
pub fn lock_timeout(&self, limit: Duration) -> Result<Option<WriteGuard<'_, T>>, time::Error>
```

Tenta adquirir o mutex por até `limit`. Retorna a guarda em Some, None ao expirar ou erro de temporização. Solte a guarda para liberar.

[Fonte · rust/ps5-platform/src/sync.rs L83](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L83)

### `sync::Mutex::try_lock`

```rust
pub fn try_lock(&self) -> Option<WriteGuard<'_, T>>
```

Retorna uma guarda exclusiva ou None se ocupado.

[Fonte · rust/ps5-platform/src/sync.rs L87](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L87)

### `sync::Semaphore::new`

```rust
pub const fn new(capacity: usize) -> Self
```

Define a capacidade. Zero impede qualquer aquisição.

[Fonte · rust/ps5-platform/src/sync.rs L95](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L95)

### `sync::Semaphore::acquire_timeout`

```rust
pub fn acquire_timeout(&self, limit: Duration) -> Result<Option<Permit<'_>>, time::Error>
```

Tenta obter uma permissão até o prazo. Retorna None ao expirar ou erro de temporização. Descarte a permissão para devolvê-la.

[Fonte · rust/ps5-platform/src/sync.rs L98](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L98)

### `sync::Semaphore::try_acquire`

```rust
pub fn try_acquire(&self) -> Option<Permit<'_>>
```

Obtém uma permissão se houver saldo ou retorna None.

[Fonte · rust/ps5-platform/src/sync.rs L102](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L102)

### `sync::Permit::drop`

```rust
fn drop(&mut self)
```

Devolve a unidade ao semáforo.

[Fonte · rust/ps5-platform/src/sync.rs L109](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L109) · Trait `Drop`

### `sync::Condvar::new`

```rust
pub const fn new() -> Self
```

Começa sem notificações.

[Fonte · rust/ps5-platform/src/sync.rs L117](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L117)

### `sync::Condvar::snapshot`

```rust
pub fn snapshot(&self) -> usize
```

Leia a geração antes de verificar a condição sob o mutex.

[Fonte · rust/ps5-platform/src/sync.rs L119](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L119)

### `sync::Condvar::notify_all`

```rust
pub fn notify_all(&self)
```

Avança a geração após mudar a condição compartilhada.

[Fonte · rust/ps5-platform/src/sync.rs L121](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L121)

### `sync::Condvar::wait_changed_timeout`

```rust
pub fn wait_changed_timeout(&self, snapshot: usize, limit: Duration) -> Result<bool, time::Error>
```

Solte o mutex após obter `snapshot`. Retorna true se observar nova geração, false ao expirar ou erro de temporização. Readquira o mutex e confira a condição.

[Fonte · rust/ps5-platform/src/sync.rs L124](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L124)

### `sync::Condvar::wait_changed`

```rust
pub fn wait_changed(&self, snapshot: usize, spins: usize) -> bool
```

Solte o mutex antes da chamada. Consulta a geração por até `spins` iterações e faz uma leitura final. Readquira o mutex e confira a condição novamente.

[Fonte · rust/ps5-platform/src/sync.rs L130](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L130)

### `sync::Barrier::new`

```rust
pub const fn new(participants: usize) -> Self
```

Define o número de participantes. Zero deixa a barreira pronta.

[Fonte · rust/ps5-platform/src/sync.rs L143](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L143)

### `sync::Barrier::arrive`

```rust
pub fn arrive(&self) -> Option<bool>
```

Registra uma chegada por participante. Retorna Some(true) para o último, Some(false) para os anteriores e None para excesso.

[Fonte · rust/ps5-platform/src/sync.rs L146](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L146)

### `sync::Barrier::wait_ready_timeout`

```rust
pub fn wait_ready_timeout(&self, limit: Duration) -> Result<bool, time::Error>
```

Aguarda todas as chegadas sem registrar uma chegada. Retorna true quando pronta, false ao expirar ou erro de temporização. Preserva as chegadas registradas.

[Fonte · rust/ps5-platform/src/sync.rs L151](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L151)

### `sync::Barrier::is_ready`

```rust
pub fn is_ready(&self) -> bool
```

Indica se todas as chegadas ocorreram.

[Fonte · rust/ps5-platform/src/sync.rs L155](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L155)

### `sync::Once::new`

```rust
pub const fn new() -> Self
```

Cria o controle ainda sem inicialização.

[Fonte · rust/ps5-platform/src/sync.rs L161](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L161)

### `sync::Once::try_call_once`

```rust
pub fn try_call_once(&self, init: impl FnOnce()) -> bool
```

Executa `init` uma vez. Retorna false se outra chamada iniciou ou terminou.

[Fonte · rust/ps5-platform/src/sync.rs L164](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L164)

### `sync::Once::is_completed`

```rust
pub fn is_completed(&self) -> bool
```

Confirma que a inicialização retornou e publicou suas alterações.

[Fonte · rust/ps5-platform/src/sync.rs L171](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/sync.rs#L171)
