# Rust · Suíte e template

[Referência do SDK](../Referencia.md)

Tipos auxiliares da implementação ou dos exemplos. Podem mudar sem aviso.

## rust/template/src/app.rs

### `Text`

```rust
struct Text<'a> {
    bytes: &'a mut [u8],
    used: usize,
}
```

Escreve em uma fatia `mut`ável emprestada `bytes` e contabiliza a ocupação em `used`.

[Fonte · rust/template/src/app.rs L7](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/template/src/app.rs#L7)

### `Error`

```rust
pub enum Error { InvalidName, Overflow, Capacity, Delivery }
```

Nome inválido, soma fora do intervalo, capacidade insuficiente ou falha de entrega.

[Fonte · rust/template/src/app.rs L5](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/template/src/app.rs#L5)

### `Text::write_str`

```rust
fn write_str(&mut self, s: &str) -> fmt::Result
```

Acrescenta s se houver espaço para o texto inteiro. Retorna `fmt`::Error em excesso de tamanho ou capacidade.

[Fonte · rust/template/src/app.rs L13](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/template/src/app.rs#L13)

### `run`

```rust
pub fn run( name: &str, samples: &[u32], buffer: &mut [u8], deliver: impl FnOnce(&str) -> bool, ) -> Result<(), Error>
```

Valida `name`, soma `samples` com verificação de estouro e formata a mensagem em `buffer`. Chama `deliver` uma vez se a formatação tiver sucesso. false gera Delivery.

[Fonte · rust/template/src/app.rs L22](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/template/src/app.rs#L22)

## rust/suite/src/lib.rs

### `CountedHeap`

```rust
struct CountedHeap;
```

Alocador da suíte que delega a Ps5Heap e mede blocos vivos, bytes em uso e pico com contadores atômicos.

[Fonte · rust/suite/src/lib.rs L59](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L59)

### `Line`

```rust
struct Line {
    bytes: [u8; LINE_SIZE],
    len: usize,
}
```

Linha de relatório com armazenamento fixo `bytes` e comprimento `len` em `bytes`.

[Fonte · rust/suite/src/lib.rs L307](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L307)

### `Report`

```rust
struct Report {
    ok: usize,
    failed: usize,
    skipped: usize,
    unsupported: usize,
    ids: [usize; 5],
}
```

Contabiliza acertos em `ok`, falhas em `failed` e etapas puladas em `skipped`. `ids` guarda os primeiros cinco números de falha.

[Fonte · rust/suite/src/lib.rs L329](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L329)

### `CountedHeap::alloc`

```rust
unsafe fn alloc(&self, layout: Layout) -> *mut u8
```

Encaminha `layout` e atualiza LIVE, BYTES e PEAK somente se obtiver um bloco.

[Fonte · rust/suite/src/lib.rs L65](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L65)

### `CountedHeap::dealloc`

```rust
unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout)
```

Desconta o tamanho do `layout`, devolve `ptr` à plataforma e reduz o número de blocos vivos.

[Fonte · rust/suite/src/lib.rs L75](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L75)

### `Line::new`

```rust
fn new() -> Self
```

Zera o armazenamento e começa com comprimento zero.

[Fonte · rust/suite/src/lib.rs L313](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L313)

### `Line::text`

```rust
fn text(&self) -> &str
```

Retorna a parte preenchida como UTF-8 ou o texto REPORT FAIL em caso de inconsistência.

[Fonte · rust/suite/src/lib.rs L314](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L314)

### `Line::write_str`

```rust
fn write_str(&mut self, s: &str) -> core::fmt::Result
```

Acrescenta s e atualiza len em sucesso. Devolve erro se faltar espaço.

[Fonte · rust/suite/src/lib.rs L320](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L320)

### `Report::record`

```rust
fn record(&mut self, step: usize, blocked: bool, success: bool)
```

Registra `step` como pulada quando `blocked`, caso contrário usa `success` para classificar a etapa. Falhas além das cinco primeiras continuam no total.

[Fonte · rust/suite/src/lib.rs L338](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L338)

### `Report::render`

```rust
fn render(&self, quick: bool, elapsed_ms: Option<u128>, peak: usize) -> Line
```

Gera `Line` com modo de lote ou total conforme `quick`. Inclui contagens, versão, `elapsed_ms` ou N/D e pico `peak` em bytes.

[Fonte · rust/suite/src/lib.rs L349](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/lib.rs#L349)

## rust/suite/src/directory.rs

### `Directory`

```rust
pub struct Directory {
    path: Option<Path>,
    owned: [bool; 3],
    subdir: bool,
    moved: bool,
}
```

`path` guarda a pasta temporária enquanto ela existe. `owned`, `subdir` e `moved` rastreiam quais recursos a suíte deve remover.

[Fonte · rust/suite/src/directory.rs L14](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L14)

### `Directory::join`

```rust
fn join(&self, tail: &[u8]) -> Result<Path, &'static str>
```

Acrescenta `tail` ao diretório atual. Falha se a pasta não existir ou o caminho exceder o limite.

[Fonte · rust/suite/src/directory.rs L22](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L22)

### `Directory::child`

```rust
fn child(&self, index: usize) -> Result<Path, &'static str>
```

Deriva o caminho de um filho pelo índice acrescentando uma letra ao diretório atual.

[Fonte · rust/suite/src/directory.rs L26](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L26)

### `Directory::create`

```rust
fn create(&mut self) -> Check
```

Cria pasta temporária na raiz do perfil e guarda o caminho em path se a operação teve sucesso.

[Fonte · rust/suite/src/directory.rs L30](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L30)

### `Directory::transfer`

```rust
fn transfer(&mut self, index: usize, data: &[u8], create: bool) -> Check
```

Seleciona o filho por `index` e delega a leitura ou escrita de `data` segundo `create`.

[Fonte · rust/suite/src/directory.rs L35](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L35)

### `Directory::transfer_path`

```rust
fn transfer_path(&mut self, path: &Path, index: usize, data: &[u8], create: bool) -> Check
```

Valida o limite de 16 bytes de `data` antes da operação. Registra a propriedade pelo índice.

[Fonte · rust/suite/src/directory.rs L40](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L40)

### `Directory::entries`

```rust
fn entries(&self, expected: c_int) -> Check
```

Compara a contagem de entradas com `expected`.

[Fonte · rust/suite/src/directory.rs L64](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L64)

### `Directory::nested`

```rust
fn nested(&self) -> Result<Path, &'static str>
```

Calcula o caminho do arquivo de teste na subpasta.

[Fonte · rust/suite/src/directory.rs L71](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L71)

### `Directory::check`

```rust
pub fn check(&mut self, step: usize) -> Check
```

Executa a verificação de diretório da etapa `step`. Depende do estado das etapas anteriores.

[Fonte · rust/suite/src/directory.rs L73](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L73)

### `Directory::cleanup`

```rust
fn cleanup(&mut self) -> Check
```

Remove os itens de teste ainda pertencentes ao contexto e relata erros de limpeza.

[Fonte · rust/suite/src/directory.rs L122](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L122)

### `Directory::drop`

```rust
fn drop(&mut self)
```

Tenta limpar os recursos ao sair do escopo sem propagar erros.

[Fonte · rust/suite/src/directory.rs L146](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/directory.rs#L146)

## rust/suite/src/file_ops.rs

### `FileOps`

```rust
pub struct FileOps(Option<TempFile>);
```

Mantém um `TempFile` opcional entre etapas da suíte.

[Fonte · rust/suite/src/file_ops.rs L5](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/file_ops.rs#L5)

### `FileOps::check`

```rust
pub fn check(&mut self, step: usize) -> Check
```

Executa a operação de arquivo da etapa `step` e devolve sucesso ou o diagnóstico da verificação.

[Fonte · rust/suite/src/file_ops.rs L19](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/file_ops.rs#L19)

## rust/suite/src/interop.rs

### `Record`

```rust
#[repr(C)]
struct Record {
    tag: u8,
    value: u32,
    delta: i16,
}
```

Registro com `tag`, `value` e `delta` usado para conferir layout com `struct` record de C. A serialização explícita ocupa sete bytes e exclui o preenchimento do layout nativo.

[Fonte · rust/suite/src/interop.rs L7](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/interop.rs#L7)

## rust/suite/src/memory.rs

### `Block`

```rust
struct Block {
    data: ptr::NonNull<u8>,
    layout: Layout,
}
```

Possui endereço não nulo `data` e `layout` de tamanho e alinhamento usados na liberação.

[Fonte · rust/suite/src/memory.rs L7](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/memory.rs#L7)

### `Block::new`

```rust
fn new(size: usize, align: usize) -> Result<Self, &'static str>
```

Valida `size` positivo e `align`, aloca, testa alinhamento e inicializa os bytes com 0xA5.

[Fonte · rust/suite/src/memory.rs L13](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/memory.rs#L13)

### `Block::aligned`

```rust
fn aligned(&self) -> bool
```

Testa se o endereço é múltiplo do alinhamento salvo.

[Fonte · rust/suite/src/memory.rs L23](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/memory.rs#L23)

### `Block::bytes`

```rust
fn bytes(&mut self) -> &mut [u8]
```

Empresta uma fatia `mut`ável com o comprimento do layout atual.

[Fonte · rust/suite/src/memory.rs L27](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/memory.rs#L27)

### `Block::resize`

```rust
fn resize(&mut self, size: usize) -> Check
```

Redimensiona para `size` positivo preservando o alinhamento. Retorna o diagnóstico em caso de falha.

[Fonte · rust/suite/src/memory.rs L32](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/memory.rs#L32)

### `Block::drop`

```rust
fn drop(&mut self)
```

Libera o bloco pelo alocador da suíte com o layout atual.

[Fonte · rust/suite/src/memory.rs L48](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/suite/src/memory.rs#L48)

## rust/probe/src/heap.rs

### `Heap`

```rust
struct Heap;
```

Alocador do exemplo de verificação com contador de blocos vivos.

[Fonte · rust/probe/src/heap.rs L42](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/probe/src/heap.rs#L42)

### `Heap::alloc`

```rust
unsafe fn alloc(&self, layout: Layout) -> *mut u8
```

Solicita o tamanho de `layout` com alinhamento mínimo de 16 bytes. Incrementa LIVE em sucesso.

[Fonte · rust/probe/src/heap.rs L50](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/probe/src/heap.rs#L50)

### `Heap::dealloc`

```rust
unsafe fn dealloc(&self, ptr: *mut u8, _: Layout)
```

Devolve `ptr` ao heap e decrementa LIVE.

[Fonte · rust/probe/src/heap.rs L58](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/probe/src/heap.rs#L58)

## rust/probe/src/allocation.rs

### `Entry`

```rust
#[repr(align(64))]
struct Entry(u32);
```

Encapsula `u32` com alinhamento de 64 bytes para testar a realocação de um vetor.

[Fonte · rust/probe/src/allocation.rs L3](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/probe/src/allocation.rs#L3)
