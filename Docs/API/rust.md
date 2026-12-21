# Rust · Aplicação

[Referência do SDK](../Referencia.md)

A crate `ps5-platform` funciona em `no_std`. O módulo heap reexporta [HeapStats](ffi.md).

## ps5_platform

### `NotifyError`

```rust
pub enum NotifyError {
    TooLong,
    InteriorNul,
    System(i32),
}
```

`TooLong` indica excesso de bytes. `InteriorNul` sinaliza zero embutido. `System` preserva o código nativo.

[Fonte · rust/ps5-platform/src/lib.rs L17](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/lib.rs#L17)

### `VERSION`

```rust
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
```

Versão do pacote ps5-platform definida pelo Cargo na compilação.

[Fonte · rust/ps5-platform/src/lib.rs L14](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/lib.rs#L14)

### `notify`

```rust
pub fn notify(message: &str) -> Result<(), NotifyError>
```

Envia `message` em UTF-8 com até 3074 bytes e sem NUL. Valida o tamanho primeiro. Ok confirma aceitação pelo sistema. A exibição é assíncrona.

[Fonte · rust/ps5-platform/src/lib.rs L25](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/lib.rs#L25)

## ps5_platform::heap

### `heap::Ps5Heap`

```rust
pub struct Ps5Heap;
```

Alocador sem campos. A aplicação pode instalá-lo uma vez com o atributo global_allocator para usar a memória da plataforma.

[Fonte · rust/ps5-platform/src/heap.rs L6](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L6)

### `heap::try_buffer`

```rust
#[cfg(any(feature = "alloc", test))]
pub fn try_buffer(len: usize) -> Result<alloc::vec::Vec<u8>, alloc::collections::TryReserveError>
```

Requer o recurso `alloc` fora dos testes. Reserva `len` bytes no alocador global ativo, preenche com zeros e retorna `Vec` ou `TryReserveError`.

[Fonte · rust/ps5-platform/src/heap.rs L11](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L11)

### `heap::Ps5Heap::alloc`

```rust
unsafe fn alloc(&self, layout: Layout) -> *mut u8
```

Recebe tamanho e alinhamento em `layout`. Devolve o endereço do bloco ou um ponteiro nulo.

[Fonte · rust/ps5-platform/src/heap.rs L30](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L30) · Trait `GlobalAlloc`

### `heap::Ps5Heap::dealloc`

```rust
unsafe fn dealloc(&self, ptr: *mut u8, _: Layout)
```

Exige `ptr` vivo do mesmo alocador e o `Layout` original. O bloco fica inválido após a liberação.

[Fonte · rust/ps5-platform/src/heap.rs L35](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L35) · Trait `GlobalAlloc`

### `heap::stats`

```rust
pub fn stats() -> HeapStats
```

Retorna uma cópia aproximada de `HeapStats`. O tipo é reexportado de ps5_sys. Os contadores podem mudar durante a consulta.

[Fonte · rust/ps5-platform/src/heap.rs L42](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L42)

### `heap::trim`

```rust
pub fn trim()
```

Solicita a devolução de memória ociosa das arenas. Não garante uma quantidade mínima liberada.

[Fonte · rust/ps5-platform/src/heap.rs L50](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L50)

## ps5_platform::fs

### `fs::TempFile`

```rust
pub struct TempFile(c_int);
```

Possui um descritor privado. O nome é removido logo após abrir. Mover o valor transfere a responsabilidade de fechamento.

[Fonte · rust/ps5-platform/src/fs.rs L24](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L24)

### `fs::Error`

```rust
pub enum Error {
    Create,
    Unlink,
    Write,
    Seek,
    Read,
    UnexpectedEof,
    Close,
}
```

`Create` e `Unlink` distinguem as fases de criação. `Write` inclui truncamento. `Seek` cobre posição inválida. `Read` indica falha de leitura e `UnexpectedEof` indica dados insuficientes. `Close` indica erro ao fechar.

[Fonte · rust/ps5-platform/src/fs.rs L13](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L13)

### `fs::valid_component`

```rust
pub fn valid_component(name: &str, max_bytes: usize) -> bool
```

Valida um único nome de até `max_bytes` bytes. Rejeita vazio, ponto, dois pontos consecutivos como nome completo, barra e NUL. Não resolve caminhos.

[Fonte · rust/ps5-platform/src/fs.rs L6](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L6)

### `fs::TempFile::new`

```rust
pub fn new() -> Result<Self, Error>
```

Cria um arquivo em /user/temp usando mkstemp e remove a entrada com unlink. Se a remoção falhar, fecha o descritor e devolve Unlink.

[Fonte · rust/ps5-platform/src/fs.rs L27](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L27)

### `fs::TempFile::write_all`

```rust
pub fn write_all(&mut self, mut data: &[u8]) -> Result<(), Error>
```

Grava `data` na posição atual até consumir a fatia. Sem progresso ou com falha, retorna Write. Um prefixo já pode estar gravado.

[Fonte · rust/ps5-platform/src/fs.rs L44](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L44)

### `fs::TempFile::rewind`

```rust
pub fn rewind(&mut self) -> Result<(), Error>
```

Posiciona no byte zero. Preserva o conteúdo e pode retornar Seek.

[Fonte · rust/ps5-platform/src/fs.rs L55](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L55)

### `fs::TempFile::position`

```rust
pub fn position(&self) -> Result<u64, Error>
```

Consulta a posição em bytes sem alterar o cursor. Um resultado negativo gera Seek.

[Fonte · rust/ps5-platform/src/fs.rs L60](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L60)

### `fs::TempFile::copy_to`

```rust
pub fn copy_to(&mut self, dst: &mut Self, scratch: &mut [u8]) -> Result<u64, Error>
```

Copia até o fim a partir dos cursores atuais e retorna o total de bytes. Preserva a cauda de `dst`. `scratch` vazio gera Read. Em caso de erro os dois cursores podem ter avançado.

[Fonte · rust/ps5-platform/src/fs.rs L69](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L69)

### `fs::TempFile::seek_to`

```rust
pub fn seek_to(&mut self, position: u64) -> Result<(), Error>
```

Move para `position` em bytes desde o início. Retorna Seek se o valor exceder i64 ou se a posição obtida divergir.

[Fonte · rust/ps5-platform/src/fs.rs L80](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L80)

### `fs::TempFile::seek_end`

```rust
pub fn seek_end(&mut self) -> Result<u64, Error>
```

Move ao fim e devolve a nova posição em bytes ou Seek.

[Fonte · rust/ps5-platform/src/fs.rs L87](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L87)

### `fs::TempFile::set_len`

```rust
pub fn set_len(&mut self, size: u64) -> Result<(), Error>
```

Altera o comprimento para `size` bytes mantendo o cursor. Pode descartar dados. Valor fora de i64 ou falha de truncamento gera Write.

[Fonte · rust/ps5-platform/src/fs.rs L94](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L94)

### `fs::TempFile::read`

```rust
pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error>
```

Preenche até `buf`.len() bytes e retorna a quantidade lida. Zero pode indicar fim do arquivo ou fatia vazia. Falhas geram Read.

[Fonte · rust/ps5-platform/src/fs.rs L100](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L100)

### `fs::TempFile::read_exact`

```rust
pub fn read_exact(&mut self, mut buf: &mut [u8]) -> Result<(), Error>
```

Repete leituras até preencher `buf`. Retorna UnexpectedEof se os dados terminarem antes. Parte de `buf` pode ter sido modificada.

[Fonte · rust/ps5-platform/src/fs.rs L106](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L106)

### `fs::TempFile::close`

```rust
pub fn close(self) -> Result<(), Error>
```

Consome o arquivo e relata Close em caso de falha. Evita outra tentativa sobre um número de descritor possivelmente reutilizado.

[Fonte · rust/ps5-platform/src/fs.rs L115](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L115)

### `fs::TempFile::drop`

```rust
fn drop(&mut self)
```

Fecha automaticamente e descarta o resultado. Use close quando precisar observar falhas.

[Fonte · rust/ps5-platform/src/fs.rs L126](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L126) · Trait `Drop`
