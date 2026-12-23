# Rust · Interface C

[Referência do SDK](../Referencia.md)

Em `ps5-sys`, as funções externas pertencem a blocos `extern "C"` e exigem `unsafe`. Garanta ponteiros válidos, tamanhos compatíveis e tempo de vida suficiente. Confira o alvo em `cfg` antes de comparar layouts.

## ps5_sys

### `Timespec`

```rust
#[repr(C)]
pub struct Timespec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}
```

`tv_sec` conta segundos e `tv_nsec` a fração em nanossegundos. O módulo time exige segundos não negativos e fração entre 0 e 999999999.

[Fonte · rust/ps5-sys/src/lib.rs L8](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L8)

### `NotifyRequest`

```rust
#[repr(C)]
pub struct NotifyRequest {
    pub reserved: [u8; 45],
    pub message: [u8; 3075],
}
```

`reserved` contém 45 bytes zerados pelo wrapper. `message` guarda o texto com o terminador NUL incluído na capacidade.

[Fonte · rust/ps5-sys/src/lib.rs L26](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L26)

### `MemoryStats`

```rust
#[repr(C)]
pub struct MemoryStats {
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub largest_bytes: u64,
    pub flexible_bytes: u64,
    pub free_ranges: u32,
}
```

Contadores em bytes de memória direta total, livre, maior intervalo e memória flexível. `free_ranges` conta os intervalos livres de memória direta.

[Fonte · rust/ps5-sys/src/lib.rs L39](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L39)

### `HeapStats`

```rust
#[repr(C)]
pub struct HeapStats {
    pub range_base: usize,
    pub range_bytes: usize,
    pub mapped_bytes: usize,
    pub peak_bytes: usize,
    pub segments: u32,
    pub libc_fallbacks: u64,
    pub arenas: u32,
    pub in_use_bytes: usize,
}
```

`range_base` e `range_bytes` delimitam a reserva virtual. `mapped_bytes` e `peak_bytes` medem o mapeamento atual e máximo. `segments` conta segmentos, `arenas` conta `arenas` e `in_use_bytes` estima a ocupação. `libc_fallbacks` registra usos alternativos da libc pelos wrappers.

[Fonte · rust/ps5-sys/src/lib.rs L102](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L102)

### `Pthread`

```rust
#[cfg(target_os = "linux")]
pub type Pthread = core::ffi::c_ulong;
```

Identificador opaco de thread. A representação depende do alvo indicado por `cfg`.

[Fonte · rust/ps5-sys/src/lib.rs L20](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L20)

### `Pthread`

```rust
#[cfg(not(target_os = "linux"))]
pub type Pthread = *mut c_void;
```

Identificador opaco de thread. A representação depende do alvo indicado por `cfg`.

[Fonte · rust/ps5-sys/src/lib.rs L22](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L22)

### `Mode`

```rust
#[cfg(target_os = "freebsd")]
pub type Mode = u16;
```

Tipo do argumento de permissões de mkdir segundo a ABI de cada alvo.

[Fonte · rust/ps5-sys/src/lib.rs L51](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L51)

### `Mode`

```rust
#[cfg(target_os = "linux")]
pub type Mode = u32;
```

Tipo do argumento de permissões de mkdir segundo a ABI de cada alvo.

[Fonte · rust/ps5-sys/src/lib.rs L53](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L53)

### `CLOCK_MONOTONIC`

```rust
#[cfg(target_os = "linux")]
pub const CLOCK_MONOTONIC: c_int = 1;
```

Identificador do relógio monotônico para o alvo selecionado. Use a constante do módulo.

[Fonte · rust/ps5-sys/src/lib.rs L14](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L14)

### `CLOCK_MONOTONIC`

```rust
#[cfg(target_os = "freebsd")]
pub const CLOCK_MONOTONIC: c_int = 4;
```

Identificador do relógio monotônico para o alvo selecionado. Use a constante do módulo.

[Fonte · rust/ps5-sys/src/lib.rs L16](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L16)

### `sceKernelConfiguredFlexibleMemorySize`

```rust
pub fn sceKernelConfiguredFlexibleMemorySize(configured: *mut usize) -> i32;
```

Grava a capacidade de memória flexível em bytes no ponteiro válido `configured`. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L56](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L56)

### `sceKernelAvailableFlexibleMemorySize`

```rust
pub fn sceKernelAvailableFlexibleMemorySize(available: *mut usize) -> i32;
```

Grava os bytes livres de memória flexível no ponteiro válido `available`. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L57](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L57)

### `ps5_memory_query_ex`

```rust
pub fn ps5_memory_query_ex(out: *mut MemoryStats, raw_total: *mut i64) -> bool;
```

Preenche stats com o mesmo contrato de ps5_memory_query. Com stats válido, `raw_total` opcional recebe o retorno assinado da consulta de tamanho mesmo em caso de falha. Use armazenamento separado e descarte stats se retornar false.

[Fonte · rust/ps5-sys/src/lib.rs L58](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L58)

### `ps5_memory_query`

```rust
pub fn ps5_memory_query(out: *mut MemoryStats) -> bool;
```

Preenche stats e retorna true quando há informação disponível. false significa disponibilidade desconhecida. Consulte fora de tratadores de sinal e trate falhas de alocação mesmo após sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L59](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L59)

### `ps5_platform_report`

```rust
pub fn ps5_platform_report(line: *mut core::ffi::c_char, size: usize) -> c_int;
```

Formata em `line` com capacidade `size` um resumo de regiões, objetos, vistas e reservas. Retorna o comprimento da linha.

[Fonte · rust/ps5-sys/src/lib.rs L60](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L60)

### `open`

```rust
pub fn open(path: *const core::ffi::c_char, flags: c_int, ...) -> c_int;
```

Abre `path` com `flags` e devolve um descritor ou -1. Ao criar, forneça também as permissões promovidas a int.

[Fonte · rust/ps5-sys/src/lib.rs L61](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L61)

### `mkdir`

```rust
pub fn mkdir(path: *const core::ffi::c_char, mode: Mode) -> c_int;
```

Cria o diretório `path` com as permissões `mode` sujeitas à máscara do processo. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L62](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L62)

### `mkdtemp`

```rust
pub fn mkdtemp(template: *mut core::ffi::c_char) -> *mut core::ffi::c_char;
```

Substitui o sufixo XXXXXX do modelo gravável terminado em NUL. Retorna o caminho do diretório criado ou um ponteiro nulo.

[Fonte · rust/ps5-sys/src/lib.rs L63](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L63)

### `rmdir`

```rust
pub fn rmdir(path: *const core::ffi::c_char) -> c_int;
```

Remove um diretório vazio indicado por `path`. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L64](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L64)

### `rename`

```rust
pub fn rename(old: *const core::ffi::c_char, new: *const core::ffi::c_char) -> c_int;
```

Troca o caminho `old` por `new`. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L65](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L65)

### `clock_gettime`

```rust
pub fn clock_gettime(clock: c_int, out: *mut Timespec) -> c_int;
```

Preenche `out` com a leitura de `clock`. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L66](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L66)

### `clock_getres`

```rust
pub fn clock_getres(clock: c_int, out: *mut Timespec) -> c_int;
```

Preenche `out` com a resolução de `clock`. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L67](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L67)

### `nanosleep`

```rust
pub fn nanosleep(request: *const Timespec, remaining: *mut Timespec) -> c_int;
```

Aguarda `request`. `remaining` pode receber o tempo restante em caso de interrupção. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L68](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L68)

### `pthread_create`

```rust
pub fn pthread_create(
        thread: *mut Pthread,
        attrs: *const c_void,
        start: extern "C" fn(*mut c_void) -> *mut c_void,
        arg: *mut c_void,
    ) -> c_int;
```

Grava a `thread` em `thread` e chama `start` com `arg`. `attrs` nulo seleciona padrões. Retorna zero ou código de erro.

[Fonte · rust/ps5-sys/src/lib.rs L69](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L69)

### `pthread_join`

```rust
pub fn pthread_join(thread: Pthread, result: *mut *mut c_void) -> c_int;
```

Aguarda `thread`. `result` pode receber o ponteiro devolvido pela tarefa. Retorna zero ou código de erro.

[Fonte · rust/ps5-sys/src/lib.rs L75](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L75)

### `usleep`

```rust
pub fn usleep(microseconds: u32) -> c_int;
```

Suspende a thread por `microseconds` microssegundos. Verifique se o retorno é zero.

[Fonte · rust/ps5-sys/src/lib.rs L76](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L76)

### `mkstemp`

```rust
pub fn mkstemp(template: *mut core::ffi::c_char) -> c_int;
```

Substitui XXXXXX no modelo gravável, cria o arquivo e devolve o descritor ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L77](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L77)

### `unlink`

```rust
pub fn unlink(path: *const core::ffi::c_char) -> c_int;
```

Remove a entrada `path`. Um descritor já aberto continua válido. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L78](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L78)

### `close`

```rust
pub fn close(fd: c_int) -> c_int;
```

Fecha `fd`. Zero indica sucesso. Evite repetir a operação após uma falha.

[Fonte · rust/ps5-sys/src/lib.rs L79](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L79)

### `write`

```rust
pub fn write(fd: c_int, buf: *const u8, len: usize) -> isize;
```

Lê até `len` bytes de `buf` e grava em `fd`. Retorna a quantidade gravada ou -1. A gravação pode ser parcial.

[Fonte · rust/ps5-sys/src/lib.rs L80](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L80)

### `read`

```rust
pub fn read(fd: c_int, buf: *mut u8, len: usize) -> isize;
```

Grava até `len` bytes em `buf` a partir de `fd`. Retorna o total, zero no fim para leitura não vazia ou -1 em erro.

[Fonte · rust/ps5-sys/src/lib.rs L81](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L81)

### `lseek`

```rust
pub fn lseek(fd: c_int, offset: i64, whence: c_int) -> i64;
```

Aplica `offset` em bytes em relação à origem `whence` e retorna a posição absoluta ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L82](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L82)

### `ftruncate`

```rust
pub fn ftruncate(fd: c_int, length: i64) -> c_int;
```

Define o tamanho de `fd` para `length` bytes. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L83](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L83)

### `ps5_heap_stats`

```rust
pub fn ps5_heap_stats(out: *mut HeapStats);
```

Preenche a estrutura de saída com contadores aproximados. Reserve espaço para uma estrutura inteira. A leitura não sincroniza as threads.

[Fonte · rust/ps5-sys/src/lib.rs L84](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L84)

### `ps5_heap_trim`

```rust
pub fn ps5_heap_trim();
```

Solicita às arenas que devolvam memória ociosa. Blocos vivos permanecem válidos.

[Fonte · rust/ps5-sys/src/lib.rs L85](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L85)

### `ps5_heap_memalign`

```rust
pub fn ps5_heap_memalign(alignment: usize, bytes: usize) -> *mut u8;
```

Reserva `bytes` com o alinhamento solicitado em `alignment`. Retorna o bloco ou NULL.

[Fonte · rust/ps5-sys/src/lib.rs L87](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L87)

### `ps5_heap_free`

```rust
pub fn ps5_heap_free(pointer: *mut u8);
```

Libera um bloco vivo do heap e ignora NULL. Invalida todas as referências ao bloco.

[Fonte · rust/ps5-sys/src/lib.rs L89](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L89)

### `sceKernelSendNotificationRequest`

```rust
pub fn sceKernelSendNotificationRequest(
        first: c_int,
        request: *mut NotifyRequest,
        size: usize,
        last: c_int,
    ) -> c_int;
```

Recebe `request` gravável e `size` em bytes. O wrapper passa zero em `first` e `last` e traduz códigos diferentes de zero para System.

[Fonte · rust/ps5-sys/src/lib.rs L91](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L91)
