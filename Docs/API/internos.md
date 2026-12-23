# C · Estruturas internas

[Referência do SDK](../Referencia.md)

Tipos auxiliares da implementação ou dos exemplos. Podem mudar sem aviso.

## platform/src/cxa.c

### `thread_destructor`

```c
struct thread_destructor {
   void (*destructor)(void *);
   void *object;
   struct thread_destructor *next;
};
```

Liga o callback `destructor` ao objeto `object`. `next` encadeia os callbacks até a saída da thread.

[Fonte · platform/src/cxa.c L27](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/cxa.c#L27)

## platform/src/directory.c

### `tracked`

```c
struct tracked {
   int fd;
   dev_t device;
   ino_t inode;
   char path[PATH_BYTES];
};
```

Mantém `fd` e `path` do diretório aberto. `device` e `inode` permitem conferir sua identidade.

[Fonte · platform/src/directory.c L38](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L38)

### `stream`

```c
struct stream {
   int fd;
   size_t offset, bytes;
   bool finished;
   struct dirent entry;

   char buffer[64 * 1024];
};
```

Iterador de diretório com `fd` e `buffer` de 64 KiB. `offset` e `bytes` delimitam a leitura, `entry` guarda o resultado e `finished` sinaliza o fim.

[Fonte · platform/src/directory.c L128](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L128)

## platform/src/exec.c

### `arena`

```c
struct arena {
   struct ps5_exec_region region;
   uint8_t run[ARENA_PAGES];
   uint8_t used[ARENA_PAGES];
   unsigned used_pages;
   struct arena *next;
};
```

Controla uma região com os vetores `run` e `used` para páginas contíguas e ocupação. `used_pages` totaliza páginas e `next` encadeia arenas.

[Fonte · platform/src/exec.c L203](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/exec.c#L203)

### `kept`

```c
struct kept {
   struct ps5_exec_region region;
   struct kept *next;
};
```

Encadeia via `next` as regiões mantidas pelo alocador simplificado.

[Fonte · platform/src/exec.c L211](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/exec.c#L211)

## platform/src/fdv.c

### `group`

```c
struct group {
   atomic_int pins;
   atomic_int inflight;
   atomic_int state;
   atomic_ullong used;
   atomic_bool dying;
   bool in_use;
   bool keep;
   int next_free;
   int member_count;
   int members[MAX_MEMBERS];
   int flags;
   dev_t dev;
   ino_t ino;
   off_t position;
   char *path;
};
```

Agrupa descritores `members` com posição e identidade comuns. `pins` e `inflight` impedem suspensão durante operações. `state` e `dying` acompanham transições e encerramento. `path` e `flags` permitem reabertura.

[Fonte · platform/src/fdv.c L47](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L47)

## platform/src/heap.c

### `heap_segment`

```c
struct heap_segment {
   size_t offset;
   size_t bytes;
   int64_t direct_start;
};
```

Relaciona `offset` na reserva e extensão `bytes` à origem `direct_start`.

[Fonte · platform/src/heap.c L63](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L63)

## platform/src/memory.c

### `walk`

```c
struct walk {
   uint64_t free_bytes, largest_bytes;
   uint32_t ranges;
   int32_t result;
};
```

Soma das faixas livres em bytes, maior faixa, quantidade de faixas e código do kernel quando ele recusa uma busca. Os contadores são parciais se a leitura não terminar.

[Fonte · platform/src/memory.c L5](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/memory.c#L5)

### `span`

```c
struct span { int64_t low, high; };
```

Representa os limites `low` e `high` de uma faixa na consulta de memória.

[Fonte · platform/src/memory.c L20](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/memory.c#L20)

## platform/src/memstream.c

### `memstream`

```c
struct memstream {
   FILE *file;
   char **buffer_out;
   size_t *size_out;
   int read_fd;
   pthread_t reader;
   pthread_mutex_t lock;
   pthread_cond_t changed;
   char *data;
   size_t length;
   size_t capacity;
   bool eof;
   bool failed;
   struct memstream *next;
};
```

Liga o `FILE` às saídas `buffer_out` e `size_out`. `reader` lê de `read_fd` e atualiza `data`, `length` e `capacity` sob `lock`. `changed` sinaliza progresso. `eof` e `failed` indicam término ou erro.

[Fonte · platform/src/memstream.c L32](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/memstream.c#L32)

## platform/src/microphone.c

### `ps5_microphone`

```c
struct ps5_microphone {
  int handle;
  pthread_t thread;
  pthread_mutex_t mutex;
  pthread_cond_t available;
  int mutex_ready;
  int cond_ready;
  int thread_started;
  int stopping;
  int finished;
  int silent_state;
  int last_error;
  unsigned rate;
  unsigned grain;
  size_t capacity;
  size_t head;
  size_t count;
  int16_t *queue;
  uint64_t captured;
  uint64_t delivered;
  uint64_t dropped;
};
```

A `thread` lê blocos de `grain` quadros na frequência `rate`. `mutex` e `available` protegem a fila `queue` de `capacity` posições a partir de `head` com `count` itens. Os indicadores de inicialização permitem liberar os recursos após falha parcial. Os contadores alimentam get_stats.

[Fonte · platform/src/microphone.c L15](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/microphone.c#L15)

## platform/src/offload.c

### `offload_names`

```c
struct offload_names {
   unsigned count;
   char *names[OFFLOAD_NAMES];
};
```

Armazena `count` nomes no vetor `names` de capacidade fixa.

[Fonte · platform/src/offload.c L39](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/offload.c#L39)

### `offload_block`

```c
struct offload_block {
   struct offload_block *next;
   size_t size;
   char bytes[];
};
```

Nó de fila. `size` indica quantos `bytes` seguem no vetor flexível e `next` aponta ao próximo bloco.

[Fonte · platform/src/offload.c L180](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/offload.c#L180)

### `ps5_offload`

```c
struct ps5_offload {
   pthread_t thread;
   pthread_mutex_t lock;
   pthread_cond_t changed;
   struct offload_block *head, *tail;
   size_t queued;
   bool ending, failed;
   unsigned long long at;
   char local_path[640], server_path[1152];
};
```

A `thread` consome blocos entre `head` e `tail`. `queued` mede a fila em bytes. `lock` e `changed` coordenam acesso. `ending` e `failed` distinguem fim e erro. `at` guarda a posição entre `local_path` e `server_path`.

[Fonte · platform/src/offload.c L186](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/offload.c#L186)

## platform/src/shm.c

### `unit`

```c
struct unit {
   uintptr_t address;
   int64_t direct_start;
   int protection;
};
```

Relaciona o endereço virtual `address` à unidade de memória direta `direct_start` e à proteção corrente.

[Fonte · platform/src/shm.c L184](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L184)

## platform/src/threads.c

### `thread_stack`

```c
struct thread_stack {

   void *base;
   int64_t direct_start;
};
```

Descreve uma pilha pela `base` e sua alocação de memória direta.

[Fonte · platform/src/threads.c L57](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/threads.c#L57)

### `thread_record`

```c
struct thread_record {
   struct thread_record *next;
   pthread_t thread;
   struct thread_stack stack;
   void *(*start)(void *);
   void *argument;
   uint32_t mxcsr;
   bool detached;
   bool finished;
};
```

Vincula `thread`, pilha, função `start` e `argument`. `mxcsr` conserva o ambiente numérico. `detached` e `finished` controlam a recuperação da pilha. `next` liga os registros.

[Fonte · platform/src/threads.c L63](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/threads.c#L63)

### `plain_start`

```c
struct plain_start {
   void *(*start)(void *);
   void *argument;
   uint32_t mxcsr;
};
```

Transporta a função `start`, `argument` e o estado numérico `mxcsr` até a nova thread.

[Fonte · platform/src/threads.c L254](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/threads.c#L254)

## platform/src/xlocale.c

### `backtrace_walk`

```c
struct backtrace_walk {
   void **frames;
   int size;
   int count;
};
```

Acumula `count` endereços no vetor `frames` limitado a `size` entradas.

[Fonte · platform/src/xlocale.c L523](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L523)
