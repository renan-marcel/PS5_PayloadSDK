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

### `MemoryInfo`

```rust
#[repr(C)]
pub struct MemoryInfo {
    pub direct_total: i64,
    pub direct_free: u64,
    pub direct_largest: u64,
    pub flexible_configured: u64,
    pub flexible_available: u64,
    pub direct_ranges: u32,
    pub direct_status: i32,
    pub direct_result: i32,
    pub flexible_configured_result: i32,
    pub flexible_available_result: i32,
}
```

Leitura das memórias direta e flexível. Em diagnostics, cada campo é um Result independente. Em ps5-sys, a estrutura repete ps5_memory_info com 64 bytes, e cada valor só vale quando seu estado ou resultado confirma a leitura.

[Fonte · rust/ps5-sys/src/lib.rs L60](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L60)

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

[Fonte · rust/ps5-sys/src/lib.rs L130](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L130)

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

[Fonte · rust/ps5-sys/src/lib.rs L78](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L78)

### `Mode`

```rust
#[cfg(target_os = "linux")]
pub type Mode = u32;
```

Tipo do argumento de permissões de mkdir segundo a ABI de cada alvo.

[Fonte · rust/ps5-sys/src/lib.rs L80](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L80)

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

### `PS5_MEMORY_OK`

```rust
pub const PS5_MEMORY_OK: i32 = 0;
```

Estado de uma leitura completa das faixas de memória direta, mesmo sem espaço livre.

[Fonte · rust/ps5-sys/src/lib.rs L51](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L51)

### `PS5_MEMORY_SIZE_ERROR`

```rust
pub const PS5_MEMORY_SIZE_ERROR: i32 = 1;
```

Estado de uma consulta de total que devolveu valor negativo.

[Fonte · rust/ps5-sys/src/lib.rs L52](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L52)

### `PS5_MEMORY_RANGE_ERROR`

```rust
pub const PS5_MEMORY_RANGE_ERROR: i32 = 2;
```

Estado de uma busca de faixas recusada pelo kernel. O código fica em direct_result.

[Fonte · rust/ps5-sys/src/lib.rs L53](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L53)

### `PS5_MEMORY_INCOMPLETE`

```rust
pub const PS5_MEMORY_INCOMPLETE: i32 = 3;
```

Estado de uma leitura interrompida por haver faixas demais.

[Fonte · rust/ps5-sys/src/lib.rs L54](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L54)

### `PS5_MEMORY_INVALID`

```rust
pub const PS5_MEMORY_INVALID: i32 = 4;
```

Estado de uma resposta do kernel fora do intervalo pesquisado.

[Fonte · rust/ps5-sys/src/lib.rs L55](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L55)

### `sceKernelConfiguredFlexibleMemorySize`

```rust
pub fn sceKernelConfiguredFlexibleMemorySize(configured: *mut usize) -> i32;
```

Grava a capacidade de memória flexível em bytes no ponteiro válido `configured`. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L83](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L83)

### `sceKernelAvailableFlexibleMemorySize`

```rust
pub fn sceKernelAvailableFlexibleMemorySize(available: *mut usize) -> i32;
```

Grava os bytes livres de memória flexível no ponteiro válido `available`. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L84](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L84)

### `ps5_memory_query_ex`

```rust
pub fn ps5_memory_query_ex(out: *mut MemoryStats, raw_total: *mut i64) -> bool;
```

Preenche stats com o mesmo contrato de ps5_memory_query. Com stats válido, `raw_total` opcional recebe o retorno assinado da consulta de tamanho mesmo em caso de falha. Use armazenamento separado e descarte stats se retornar false.

[Fonte · rust/ps5-sys/src/lib.rs L85](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L85)

### `ps5_memory_query`

```rust
pub fn ps5_memory_query(out: *mut MemoryStats) -> bool;
```

Preenche stats e retorna true quando há informação disponível. false significa disponibilidade desconhecida. Consulte fora de tratadores de sinal e trate falhas de alocação mesmo após sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L86](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L86)

### `ps5_memory_info_query`

```rust
pub fn ps5_memory_info_query(out: *mut MemoryInfo) -> bool;
```

Preenche a estrutura indicada em um título ou em um payload, sem alocar memória. Retorna true quando todos os valores foram lidos. Em false, os valores com indicação de sucesso continuam válidos. Trate falhas de alocação e consulte fora de tratadores de sinal.

[Fonte · rust/ps5-sys/src/lib.rs L87](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L87)

### `ps5_platform_report`

```rust
pub fn ps5_platform_report(line: *mut core::ffi::c_char, size: usize) -> c_int;
```

Formata em `line` com capacidade `size` um resumo de regiões, objetos, vistas e reservas. Retorna o comprimento da linha.

[Fonte · rust/ps5-sys/src/lib.rs L88](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L88)

### `open`

```rust
pub fn open(path: *const core::ffi::c_char, flags: c_int, ...) -> c_int;
```

Abre `path` com `flags` e devolve um descritor ou -1. Ao criar, forneça também as permissões promovidas a int.

[Fonte · rust/ps5-sys/src/lib.rs L89](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L89)

### `mkdir`

```rust
pub fn mkdir(path: *const core::ffi::c_char, mode: Mode) -> c_int;
```

Cria o diretório `path` com as permissões `mode` sujeitas à máscara do processo. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L90](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L90)

### `mkdtemp`

```rust
pub fn mkdtemp(template: *mut core::ffi::c_char) -> *mut core::ffi::c_char;
```

Substitui o sufixo XXXXXX do modelo gravável terminado em NUL. Retorna o caminho do diretório criado ou um ponteiro nulo.

[Fonte · rust/ps5-sys/src/lib.rs L91](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L91)

### `rmdir`

```rust
pub fn rmdir(path: *const core::ffi::c_char) -> c_int;
```

Remove um diretório vazio indicado por `path`. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L92](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L92)

### `rename`

```rust
pub fn rename(old: *const core::ffi::c_char, new: *const core::ffi::c_char) -> c_int;
```

Troca o caminho `old` por `new`. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L93](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L93)

### `clock_gettime`

```rust
pub fn clock_gettime(clock: c_int, out: *mut Timespec) -> c_int;
```

Preenche `out` com a leitura de `clock`. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L94](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L94)

### `clock_getres`

```rust
pub fn clock_getres(clock: c_int, out: *mut Timespec) -> c_int;
```

Preenche `out` com a resolução de `clock`. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L95](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L95)

### `nanosleep`

```rust
pub fn nanosleep(request: *const Timespec, remaining: *mut Timespec) -> c_int;
```

Aguarda `request`. `remaining` pode receber o tempo restante em caso de interrupção. Zero indica sucesso.

[Fonte · rust/ps5-sys/src/lib.rs L96](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L96)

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

[Fonte · rust/ps5-sys/src/lib.rs L97](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L97)

### `pthread_join`

```rust
pub fn pthread_join(thread: Pthread, result: *mut *mut c_void) -> c_int;
```

Aguarda `thread`. `result` pode receber o ponteiro devolvido pela tarefa. Retorna zero ou código de erro.

[Fonte · rust/ps5-sys/src/lib.rs L103](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L103)

### `usleep`

```rust
pub fn usleep(microseconds: u32) -> c_int;
```

Suspende a thread por `microseconds` microssegundos. Verifique se o retorno é zero.

[Fonte · rust/ps5-sys/src/lib.rs L104](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L104)

### `mkstemp`

```rust
pub fn mkstemp(template: *mut core::ffi::c_char) -> c_int;
```

Substitui XXXXXX no modelo gravável, cria o arquivo e devolve o descritor ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L105](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L105)

### `unlink`

```rust
pub fn unlink(path: *const core::ffi::c_char) -> c_int;
```

Remove a entrada `path`. Um descritor já aberto continua válido. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L106](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L106)

### `close`

```rust
pub fn close(fd: c_int) -> c_int;
```

Fecha `fd`. Zero indica sucesso. Evite repetir a operação após uma falha.

[Fonte · rust/ps5-sys/src/lib.rs L107](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L107)

### `write`

```rust
pub fn write(fd: c_int, buf: *const u8, len: usize) -> isize;
```

Lê até `len` bytes de `buf` e grava em `fd`. Retorna a quantidade gravada ou -1. A gravação pode ser parcial.

[Fonte · rust/ps5-sys/src/lib.rs L108](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L108)

### `read`

```rust
pub fn read(fd: c_int, buf: *mut u8, len: usize) -> isize;
```

Grava até `len` bytes em `buf` a partir de `fd`. Retorna o total, zero no fim para leitura não vazia ou -1 em erro.

[Fonte · rust/ps5-sys/src/lib.rs L109](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L109)

### `lseek`

```rust
pub fn lseek(fd: c_int, offset: i64, whence: c_int) -> i64;
```

Aplica `offset` em bytes em relação à origem `whence` e retorna a posição absoluta ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L110](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L110)

### `ftruncate`

```rust
pub fn ftruncate(fd: c_int, length: i64) -> c_int;
```

Define o tamanho de `fd` para `length` bytes. Retorna zero ou -1.

[Fonte · rust/ps5-sys/src/lib.rs L111](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L111)

### `ps5_heap_stats`

```rust
pub fn ps5_heap_stats(out: *mut HeapStats);
```

Preenche a estrutura de saída com contadores aproximados. Reserve espaço para uma estrutura inteira. A leitura não sincroniza as threads.

[Fonte · rust/ps5-sys/src/lib.rs L112](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L112)

### `ps5_heap_trim`

```rust
pub fn ps5_heap_trim();
```

Solicita às arenas que devolvam memória ociosa. Blocos vivos permanecem válidos.

[Fonte · rust/ps5-sys/src/lib.rs L113](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L113)

### `ps5_heap_memalign`

```rust
pub fn ps5_heap_memalign(alignment: usize, bytes: usize) -> *mut u8;
```

Reserva `bytes` com o alinhamento solicitado em `alignment`. Retorna o bloco ou NULL.

[Fonte · rust/ps5-sys/src/lib.rs L115](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L115)

### `ps5_heap_free`

```rust
pub fn ps5_heap_free(pointer: *mut u8);
```

Libera um bloco vivo do heap e ignora NULL. Invalida todas as referências ao bloco.

[Fonte · rust/ps5-sys/src/lib.rs L117](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L117)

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

[Fonte · rust/ps5-sys/src/lib.rs L119](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/rust/ps5-sys/src/lib.rs#L119)
