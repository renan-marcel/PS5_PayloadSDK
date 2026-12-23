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

[Fonte · rust/ps5-platform/src/lib.rs L19](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/lib.rs#L19)

### `VERSION`

```rust
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
```

Versão do pacote ps5-platform definida pelo Cargo na compilação.

[Fonte · rust/ps5-platform/src/lib.rs L16](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/lib.rs#L16)

### `notify`

```rust
pub fn notify(message: &str) -> Result<(), NotifyError>
```

Envia `message` em UTF-8 com até 3074 bytes e sem NUL. Valida o tamanho primeiro. Ok confirma aceitação pelo sistema. A exibição é assíncrona.

[Fonte · rust/ps5-platform/src/lib.rs L27](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/lib.rs#L27)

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

### `heap::try_resize_buffer`

```rust
#[cfg(any(feature = "alloc", test))]
pub fn try_resize_buffer(data: &mut alloc::vec::Vec<u8>, len: usize) -> Result<(), alloc::collections::TryReserveError>
```

Requer `alloc`. Preserva o prefixo, zera bytes reexpostos e mantém a capacidade ao reduzir. Se a reserva falhar, o vetor permanece íntegro.

[Fonte · rust/ps5-platform/src/heap.rs L20](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L20)

### `heap::Ps5Heap::alloc`

```rust
unsafe fn alloc(&self, layout: Layout) -> *mut u8
```

Recebe tamanho e alinhamento em `layout`. Devolve o endereço do bloco ou um ponteiro nulo.

[Fonte · rust/ps5-platform/src/heap.rs L53](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L53) · Trait `GlobalAlloc`

### `heap::Ps5Heap::dealloc`

```rust
unsafe fn dealloc(&self, ptr: *mut u8, _: Layout)
```

Exige `ptr` vivo do mesmo alocador e o `Layout` original. O bloco fica inválido após a liberação.

[Fonte · rust/ps5-platform/src/heap.rs L58](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L58) · Trait `GlobalAlloc`

### `heap::stats`

```rust
pub fn stats() -> HeapStats
```

Retorna uma cópia aproximada de `HeapStats`. O tipo é reexportado de ps5_sys. Os contadores podem mudar durante a consulta.

[Fonte · rust/ps5-platform/src/heap.rs L65](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L65)

### `heap::trim`

```rust
pub fn trim()
```

Solicita a devolução de memória ociosa das arenas. Não garante uma quantidade mínima liberada.

[Fonte · rust/ps5-platform/src/heap.rs L73](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/heap.rs#L73)

## ps5_platform::fs

### `fs::TempFile`

```rust
pub struct TempFile(c_int);
```

Possui um descritor privado. O nome é removido logo após abrir. Mover o valor transfere a responsabilidade de fechamento.

[Fonte · rust/ps5-platform/src/fs.rs L24](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L24)

### `fs::File`

```rust
pub struct File(TempFile);
```

Possui um descritor de leitura e escrita. O arquivo permanece após fechar. Use diretórios pais confiáveis.

[Fonte · rust/ps5-platform/src/fs.rs L158](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L158)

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

### `fs::PathError`

```rust
pub enum PathError {
    Open,
    Create,
    Rename,
    Remove,
}
```

Identifica falhas ao abrir, criar, renomear ou remover um caminho.

[Fonte · rust/ps5-platform/src/fs.rs L149](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L149)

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

Cria um arquivo com mkstemp em /user/temp ou, em um título, em /download0 ou /app0, e remove a entrada com unlink. Se a remoção falhar, fecha o descritor e devolve Unlink.

[Fonte · rust/ps5-platform/src/fs.rs L29](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L29)

### `fs::TempFile::write_all`

```rust
pub fn write_all(&mut self, mut data: &[u8]) -> Result<(), Error>
```

Grava `data` na posição atual até consumir a fatia. Sem progresso ou com falha, retorna Write. Um prefixo já pode estar gravado.

[Fonte · rust/ps5-platform/src/fs.rs L53](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L53)

### `fs::TempFile::rewind`

```rust
pub fn rewind(&mut self) -> Result<(), Error>
```

Posiciona no byte zero. Preserva o conteúdo e pode retornar Seek.

[Fonte · rust/ps5-platform/src/fs.rs L64](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L64)

### `fs::TempFile::position`

```rust
pub fn position(&self) -> Result<u64, Error>
```

Consulta a posição em bytes sem alterar o cursor. Um resultado negativo gera Seek.

[Fonte · rust/ps5-platform/src/fs.rs L69](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L69)

### `fs::TempFile::copy_to`

```rust
pub fn copy_to(&mut self, dst: &mut Self, scratch: &mut [u8]) -> Result<u64, Error>
```

Copia até o fim a partir dos cursores atuais e retorna o total de bytes. Preserva a cauda de `dst`. `scratch` vazio gera Read. Em caso de erro os dois cursores podem ter avançado.

[Fonte · rust/ps5-platform/src/fs.rs L78](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L78)

### `fs::TempFile::seek_to`

```rust
pub fn seek_to(&mut self, position: u64) -> Result<(), Error>
```

Move para `position` em bytes desde o início. Retorna Seek se o valor exceder i64 ou se a posição obtida divergir.

[Fonte · rust/ps5-platform/src/fs.rs L89](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L89)

### `fs::TempFile::seek_end`

```rust
pub fn seek_end(&mut self) -> Result<u64, Error>
```

Move ao fim e devolve a nova posição em bytes ou Seek.

[Fonte · rust/ps5-platform/src/fs.rs L96](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L96)

### `fs::TempFile::set_len`

```rust
pub fn set_len(&mut self, size: u64) -> Result<(), Error>
```

Altera o comprimento para `size` bytes mantendo o cursor. Pode descartar dados. Valor fora de i64 ou falha de truncamento gera Write.

[Fonte · rust/ps5-platform/src/fs.rs L103](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L103)

### `fs::TempFile::read`

```rust
pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error>
```

Preenche até `buf`.len() bytes e retorna a quantidade lida. Zero pode indicar fim do arquivo ou fatia vazia. Falhas geram Read.

[Fonte · rust/ps5-platform/src/fs.rs L109](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L109)

### `fs::TempFile::read_exact`

```rust
pub fn read_exact(&mut self, mut buf: &mut [u8]) -> Result<(), Error>
```

Repete leituras até preencher `buf`. Retorna UnexpectedEof se os dados terminarem antes. Parte de `buf` pode ter sido modificada.

[Fonte · rust/ps5-platform/src/fs.rs L115](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L115)

### `fs::TempFile::close`

```rust
pub fn close(self) -> Result<(), Error>
```

Consome o arquivo e relata Close em caso de falha. Evita outra tentativa sobre um número de descritor possivelmente reutilizado.

[Fonte · rust/ps5-platform/src/fs.rs L124](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L124)

### `fs::TempFile::drop`

```rust
fn drop(&mut self)
```

Fecha automaticamente e descarta o resultado. Use close quando precisar observar falhas.

[Fonte · rust/ps5-platform/src/fs.rs L135](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L135) · Trait `Drop`

### `fs::File::create_new`

```rust
pub fn create_new(path: &CStr) -> Result<Self, PathError>
```

Cria exclusivamente com permissões 0600 sujeitas à máscara. Falha se o nome existir.

[Fonte · rust/ps5-platform/src/fs.rs L161](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L161)

### `fs::File::open`

```rust
pub fn open(path: &CStr) -> Result<Self, PathError>
```

Reabre para leitura e escrita sem truncar. Recusa link simbólico no componente final.

[Fonte · rust/ps5-platform/src/fs.rs L167](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L167)

### `fs::File::write_all`

```rust
pub fn write_all(&mut self, data: &[u8]) -> Result<(), Error>
```

Grava a fatia inteira avançando o cursor. Em caso de erro pode haver gravação parcial.

[Fonte · rust/ps5-platform/src/fs.rs L173](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L173)

### `fs::File::read_exact`

```rust
pub fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), Error>
```

Preenche o buffer e retorna UnexpectedEof se faltarem bytes.

[Fonte · rust/ps5-platform/src/fs.rs L174](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L174)

### `fs::File::seek_to`

```rust
pub fn seek_to(&mut self, pos: u64) -> Result<(), Error>
```

Move o cursor até o deslocamento absoluto em bytes.

[Fonte · rust/ps5-platform/src/fs.rs L175](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L175)

### `fs::File::seek_end`

```rust
pub fn seek_end(&mut self) -> Result<u64, Error>
```

Move o cursor ao final e devolve a posição em bytes.

[Fonte · rust/ps5-platform/src/fs.rs L176](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L176)

### `fs::File::set_len`

```rust
pub fn set_len(&mut self, len: u64) -> Result<(), Error>
```

Altera o tamanho sem mover o cursor. A redução descarta a cauda.

[Fonte · rust/ps5-platform/src/fs.rs L177](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L177)

### `fs::File::close`

```rust
pub fn close(self) -> Result<(), Error>
```

Consome o arquivo e informa falha ao fechar. O fechamento automático ignora erros.

[Fonte · rust/ps5-platform/src/fs.rs L178](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L178)

### `fs::rename`

```rust
pub fn rename(old: &CStr, new: &CStr) -> Result<(), PathError>
```

Move `old` para `new` no mesmo sistema de arquivos. Pode substituir o destino existente.

[Fonte · rust/ps5-platform/src/fs.rs L182](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L182)

### `fs::remove_file`

```rust
pub fn remove_file(path: &CStr) -> Result<(), PathError>
```

Remove a entrada do arquivo. Descritores abertos continuam válidos.

[Fonte · rust/ps5-platform/src/fs.rs L186](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L186)

### `fs::create_dir`

```rust
pub fn create_dir(path: &CStr) -> Result<(), PathError>
```

Cria um diretório com permissões 0700 sujeitas à máscara. Exige que o pai exista.

[Fonte · rust/ps5-platform/src/fs.rs L190](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L190)

### `fs::remove_dir`

```rust
pub fn remove_dir(path: &CStr) -> Result<(), PathError>
```

Remove apenas diretórios vazios.

[Fonte · rust/ps5-platform/src/fs.rs L194](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/fs.rs#L194)

## ps5_platform::diagnostics

### `diagnostics::FlexibleMemory`

```rust
pub struct FlexibleMemory {
    pub configured: usize,
    pub available: usize,
}
```

Valores em bytes. `configured` informa o limite configurado e `available` informa o espaço disponível no instante da consulta.

[Fonte · rust/ps5-platform/src/diagnostics.rs L64](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L64)

### `diagnostics::DirectMemory`

```rust
pub struct DirectMemory {
    /// `None` when the console gives the process no total, as in a payload.
    /// Allocation can still work there, from the small pool the other fields describe.
    pub total: Option<u64>,
    pub free: u64,
    pub largest: u64,
    pub ranges: u32,
}
```

Valores em bytes. `total` é `None` quando o `console` não atribui um `total` ao processo, como em um `payload`. `free`, `largest` e `ranges` descrevem `as` faixas livres informadas pelo kernel.

[Fonte · rust/ps5-platform/src/diagnostics.rs L82](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L82)

### `diagnostics::MemoryInfo`

```rust
pub struct MemoryInfo {
    pub direct: Result<DirectMemory, DirectError>,
    pub flexible: Result<FlexibleMemory, Error>,
}
```

Leitura das memórias direta e flexível. Em diagnostics, cada campo é um `Result` independente. Em ps5-sys, a estrutura repete ps5_memory_info com 64 bytes, e cada valor só vale quando seu estado ou resultado confirma a leitura.

[Fonte · rust/ps5-platform/src/diagnostics.rs L104](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L104)

### `diagnostics::Error`

```rust
pub enum Error {
    Unavailable,
    Invalid,
    /// Required capacity includes the trailing NUL.
    TooSmall(usize),
}
```

`Unavailable` sinaliza falha da consulta. `Invalid` indica contadores inconsistentes ou texto inválido. `TooSmall` informa a capacidade necessária incluindo o `NUL`.

[Fonte · rust/ps5-platform/src/diagnostics.rs L5](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L5)

### `diagnostics::MemoryError`

```rust
pub enum MemoryError {
    ZeroTotal,
    Size(i64),
    Ranges,
    Invalid,
}
```

`ZeroTotal` indica total zero. `Size` preserva o valor negativo da leitura. `Ranges` indica falha ao consultar faixas após obter total positivo. `Invalid` sinaliza contadores inconsistentes.

[Fonte · rust/ps5-platform/src/diagnostics.rs L21](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L21)

### `diagnostics::DirectError`

```rust
pub enum DirectError {
    /// The size query answered this negative value.
    Size(i64),
    /// The kernel refused a range search with this code.
    Ranges(i32),
    /// Too many free ranges to read them all.
    Incomplete,
    Invalid,
}
```

`Size` preserva o valor negativo da leitura do total. `Ranges` preserva o código do `kernel`. `Incomplete` indica faixas demais para ler. `Invalid` sinaliza contadores inconsistentes.

[Fonte · rust/ps5-platform/src/diagnostics.rs L92](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L92)

### `diagnostics::memory`

```rust
pub fn memory() -> Result<MemoryStats, Error>
```

Obtém `MemoryStats`. O maior intervalo livre limita uma alocação contígua naquele instante. A consulta não reserva memória. O valor de memória flexível pode ser zero quando indisponível.

[Fonte · rust/ps5-platform/src/diagnostics.rs L13](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L13)

### `diagnostics::memory_detailed`

```rust
pub fn memory_detailed() -> Result<MemoryStats, MemoryError>
```

Consulta os contadores de memória uma vez e retorna `MemoryStats` ou `MemoryError`. O total não é estimado quando indisponível.

[Fonte · rust/ps5-platform/src/diagnostics.rs L29](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L29)

### `diagnostics::report`

```rust
pub fn report(buf: &mut [u8]) -> Result<&str, Error>
```

Formata os contadores em `buf` e empresta o texto UTF-8 sem o NUL. Um buffer vazio permite consultar o tamanho por TooSmall. Descarte o conteúdo em caso de erro.

[Fonte · rust/ps5-platform/src/diagnostics.rs L49](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L49)

### `diagnostics::flexible_memory`

```rust
pub fn flexible_memory() -> Result<FlexibleMemory, Error>
```

Consulta a memória flexível separadamente da direta. Retorna Unavailable quando uma leitura falha e Invalid se o limite é zero ou a disponibilidade excede o limite.

[Fonte · rust/ps5-platform/src/diagnostics.rs L70](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L70)

### `diagnostics::memory_info`

```rust
pub fn memory_info() -> MemoryInfo
```

Consulta as memórias direta e flexível em um título ou em um payload. Cada uma tem o próprio Result, e a falha de uma preserva a outra. A consulta não reserva memória.

[Fonte · rust/ps5-platform/src/diagnostics.rs L110](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-platform/src/diagnostics.rs#L110)
