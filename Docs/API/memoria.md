# C · Memória

[Referência do SDK](../Referencia.md)

As funções diretas do heap podem retornar NULL. Não misture alocadores. As operações de memória compartilhada com retorno inteiro usam zero para sucesso.

## heap.h

### `struct ps5_heap_stats`

```c
struct ps5_heap_stats {
   uintptr_t range_base;
   size_t range_bytes;
   size_t mapped_bytes;
   size_t peak_bytes;
   unsigned segments;
   unsigned long long libc_fallbacks;
   unsigned arenas;
   size_t in_use_bytes;
};
```

`range_base` e `range_bytes` delimitam a reserva virtual. `mapped_bytes` e `peak_bytes` medem o mapeamento atual e máximo. `segments` conta segmentos, `arenas` conta `arenas` e `in_use_bytes` estima a ocupação. `libc_fallbacks` registra usos alternativos da libc pelos wrappers.

[Fonte · platform/include/ps5platform/heap.h L54](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L54)

### `ps5_heap_allocated_fn`

```c
typedef void (*ps5_heap_allocated_fn)(void *pointer, size_t bytes);
```

Callback de alocação com endereço `pointer` e tamanho `bytes`. O callback não pode alocar.

[Fonte · platform/include/ps5platform/heap.h L86](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L86)

### `ps5_heap_freed_fn`

```c
typedef void (*ps5_heap_freed_fn)(void *pointer);
```

Callback de liberação com o endereço do bloco. Não acesse o conteúdo nem aloque no callback.

[Fonte · platform/include/ps5platform/heap.h L87](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L87)

### `ps5_heap_trim`

```c
void ps5_heap_trim(void);
```

Solicita às arenas que devolvam memória ociosa. Blocos vivos permanecem válidos.

[Fonte · platform/include/ps5platform/heap.h L77](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L77) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L293)

### `ps5_heap_stats`

```c
void ps5_heap_stats(struct ps5_heap_stats *stats);
```

Preenche a estrutura de saída com contadores aproximados. Reserve espaço para uma estrutura inteira. A leitura não sincroniza as threads.

[Fonte · platform/include/ps5platform/heap.h L79](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L79) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L273)

### `ps5_heap_trace`

```c
void ps5_heap_trace(ps5_heap_allocated_fn allocated, ps5_heap_freed_fn freed);
```

Instala os callbacks `allocated` e `freed` para rastrear eventos. Passe ambos nulos para desativar.

[Fonte · platform/include/ps5platform/heap.h L88](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L88) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap_wrap.c#L34)

### `ps5_heap_malloc`

```c
void *ps5_heap_malloc(size_t bytes);
```

Reserva `bytes` na arena da plataforma. Retorna o bloco ou NULL sem recorrer à libc.

[Fonte · platform/include/ps5platform/heap.h L93](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L93) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L309)

### `ps5_heap_calloc`

```c
void *ps5_heap_calloc(size_t count, size_t bytes);
```

Reserva `count` elementos do tamanho informado em `bytes` e zera o conteúdo. Retorna NULL em falha.

[Fonte · platform/include/ps5platform/heap.h L94](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L94) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L316)

### `ps5_heap_memalign`

```c
void *ps5_heap_memalign(size_t alignment, size_t bytes);
```

Reserva `bytes` com o alinhamento solicitado em `alignment`. Retorna o bloco ou NULL.

[Fonte · platform/include/ps5platform/heap.h L95](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L95) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L323)

### `ps5_heap_realloc`

```c
void *ps5_heap_realloc(void *pointer, size_t bytes);
```

Redimensiona um bloco do heap para `bytes`. Aceita NULL para criar um bloco. Para tamanho positivo, guarde o retorno em variável separada até confirmar sucesso.

[Fonte · platform/include/ps5platform/heap.h L96](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L96) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L330)

### `ps5_heap_free`

```c
void ps5_heap_free(void *pointer);
```

Libera um bloco vivo do heap e ignora NULL. Invalida todas as referências ao bloco.

[Fonte · platform/include/ps5platform/heap.h L97](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L97) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L336)

### `ps5_heap_usable_size`

```c
size_t ps5_heap_usable_size(const void *pointer);
```

Consulta a capacidade utilizável em bytes de um bloco vivo do heap.

[Fonte · platform/include/ps5platform/heap.h L98](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L98) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L343)

### `ps5_heap_owns`

```c
bool ps5_heap_owns(const void *pointer);
```

Verifica se `pointer` cai na faixa do heap. Um resultado positivo não prova que o bloco continua alocado.

[Fonte · platform/include/ps5platform/heap.h L101](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/heap.h#L101) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/heap.c#L265)

## memory.h

### `struct ps5_memory_stats`

```c
struct ps5_memory_stats {
   uint64_t total_bytes, free_bytes, largest_bytes, flexible_bytes;
   unsigned free_ranges;
};
```

`total_bytes` e `free_bytes` medem capacidade e disponibilidade de memória direta. `largest_bytes` é a maior faixa contígua livre entre `free_ranges` faixas. `flexible_bytes` informa a disponibilidade de memória flexível e permanece em zero se essa consulta falhar.

[Fonte · platform/include/ps5platform/memory.h L10](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/memory.h#L10)

### `struct ps5_memory_info`

```c
struct ps5_memory_info {
   int64_t direct_total;
   uint64_t direct_free, direct_largest;
   uint64_t flexible_configured, flexible_available;
   uint32_t direct_ranges;
   int32_t direct_status;
   int32_t direct_result;
   int32_t flexible_configured_result, flexible_available_result;
};
```

Leitura das memórias direta e flexível em bytes. `direct_total` guarda a resposta do kernel e vale zero em um payload. `direct_free`, `direct_largest` e `direct_ranges` valem quando `direct_status` é PS5_MEMORY_OK. `flexible_configured` e `flexible_available` valem quando o respectivo resultado é zero. Um valor não lido fica em zero. Os outros estados são PS5_MEMORY_SIZE_ERROR para total negativo, PS5_MEMORY_RANGE_ERROR para recusa do kernel com o código em `direct_result`, PS5_MEMORY_INCOMPLETE para faixas demais e PS5_MEMORY_INVALID para resposta incoerente.

[Fonte · platform/include/ps5platform/memory.h L31](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/memory.h#L31)

### `ps5_memory_query_ex`

```c
bool ps5_memory_query_ex(struct ps5_memory_stats *stats, int64_t *raw_total);
```

Preenche `stats` com o mesmo contrato de ps5_memory_query. Com `stats` válido, `raw_total` opcional recebe o retorno assinado da consulta de tamanho mesmo em caso de falha. Use armazenamento separado e descarte `stats` se retornar false.

[Fonte · platform/include/ps5platform/memory.h L18](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/memory.h#L18) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/memory.c#L74)

### `ps5_memory_query`

```c
bool ps5_memory_query(struct ps5_memory_stats *stats);
```

Preenche `stats` e retorna true quando há informação disponível. false significa disponibilidade desconhecida. Consulte fora de tratadores de sinal e trate falhas de alocação mesmo após sucesso.

[Fonte · platform/include/ps5platform/memory.h L19](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/memory.h#L19) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/memory.c#L68)

### `ps5_memory_info_query`

```c
bool ps5_memory_info_query(struct ps5_memory_info *info);
```

Preenche a estrutura indicada em um título ou em um payload, sem alocar memória. Retorna true quando todos os valores foram lidos. Em false, os valores com indicação de sucesso continuam válidos. Trate falhas de alocação e consulte fora de tratadores de sinal.

[Fonte · platform/include/ps5platform/memory.h L47](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/memory.h#L47) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/memory.c#L98)

## shm.h

### `struct ps5_shm`

```c
struct ps5_shm {
   int64_t direct_start;
   size_t bytes;
};
```

`direct_start` identifica o início na memória direta e `bytes` o tamanho arredondado para unidades de 64 KiB.

[Fonte · platform/include/ps5platform/shm.h L24](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L24)

### `struct ps5_shm_stats`

```c
struct ps5_shm_stats {
   uint64_t objects, object_bytes;
   uint64_t views, view_bytes;
   uint64_t ranges, range_bytes;
   uint64_t committed_bytes;
};
```

`objects`, `views` e `ranges` contam objetos, mapeamentos e reservas. Os campos com sufixo _bytes medem seus tamanhos. `committed_bytes` mede a memória associada às reservas.

[Fonte · platform/include/ps5platform/shm.h L80](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L80)

### `ps5_shm_create`

```c
int ps5_shm_create(size_t bytes, struct ps5_shm *shm);
```

Solicita `bytes` e preenche `shm` em sucesso. Verifique o código antes de usar o objeto.

[Fonte · platform/include/ps5platform/shm.h L45](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L45) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L26)

### `ps5_shm_destroy`

```c
void ps5_shm_destroy(struct ps5_shm *shm);
```

Libera o objeto `shm` após a remoção de todas as vistas.

[Fonte · platform/include/ps5platform/shm.h L47](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L47) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L57)

### `ps5_shm_map`

```c
int ps5_shm_map(const struct ps5_shm *shm, size_t offset, size_t bytes, void *address, int protection, unsigned flags, void **view);
```

Mapeia `bytes` a partir de `offset` em `shm`. `address` sugere posição, `protection` define acesso e `flags` controla posicionamento. `view` recebe o endereço resultante.

[Fonte · platform/include/ps5platform/shm.h L49](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L49) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L76)

### `ps5_shm_unmap`

```c
int ps5_shm_unmap(void *view, size_t bytes, unsigned flags);
```

Remove `bytes` da vista `view`. A opção KEEP_RESERVED preserva a reserva de endereço.

[Fonte · platform/include/ps5platform/shm.h L51](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L51) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L120)

### `ps5_vrange_reserve`

```c
int ps5_vrange_reserve(size_t bytes, void *hint, size_t alignment, void **base);
```

Reserva `bytes` com preferência por `hint` e alinhamento `alignment`. Grava o resultado em `base`.

[Fonte · platform/include/ps5platform/shm.h L55](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L55) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L141)

### `ps5_vrange_reserve_at`

```c
int ps5_vrange_reserve_at(void *address, size_t bytes);
```

Tenta reservar `bytes` exatamente em `address` alinhado a 64 KiB. NO_PLACE indica indisponibilidade.

[Fonte · platform/include/ps5platform/shm.h L57](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L57) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L159)

### `ps5_vrange_release`

```c
int ps5_vrange_release(void *base, size_t bytes);
```

Libera a reserva iniciada em `base` com extensão `bytes` e a memória associada.

[Fonte · platform/include/ps5platform/shm.h L59](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L59) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L398)

### `ps5_vrange_commit`

```c
int ps5_vrange_commit(void *address, size_t bytes, int protection);
```

Associa memória à faixa solicitada e aplica `protection`. Preserva conteúdo das unidades já existentes.

[Fonte · platform/include/ps5platform/shm.h L72](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L72) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L348)

### `ps5_vrange_commit_copy`

```c
int ps5_vrange_commit_copy(void *address, size_t bytes, int protection, const void *contents);
```

Inicializa unidades inteiras novas com `bytes` de `contents`. Unidades existentes mantêm o conteúdo.

[Fonte · platform/include/ps5platform/shm.h L77](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L77) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L354)

### `ps5_vrange_decommit`

```c
int ps5_vrange_decommit(void *address, size_t bytes);
```

Devolve as unidades inteiras da faixa e zera as partes parciais. Preserva a reserva.

[Fonte · platform/include/ps5platform/shm.h L78](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L78) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L363)

### `ps5_shm_live`

```c
void ps5_shm_live(struct ps5_shm_stats *stats);
```

Preenche `stats` com contadores dos objetos, vistas e intervalos ativos.

[Fonte · platform/include/ps5platform/shm.h L86](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/shm.h#L86) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/shm.c#L419)

## exec.h

### `struct ps5_exec_request`

```c
struct ps5_exec_request {
   size_t bytes;
   uintptr_t address;
   uintptr_t anchor;
   unsigned flags;
};
```

Descreve o tamanho `bytes` e as preferências de localização `address` e `anchor`. `flags` seleciona a política da região.

[Fonte · platform/include/ps5platform/exec.h L42](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/exec.h#L42)

### `struct ps5_exec_region`

```c
struct ps5_exec_region {
   void *base;
   void *write_view;
   size_t bytes;
   int64_t direct_start;
   unsigned flags;
};
```

Descritor de região do alocador JIT. `base` e `write_view` identificam vistas, `bytes` o tamanho efetivo, `direct_start` a reserva e `flags` a política.

[Fonte · platform/include/ps5platform/exec.h L49](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/exec.h#L49)

### `ps5_exec_alloc`

```c
int ps5_exec_alloc(const struct ps5_exec_request *request, struct ps5_exec_region *region);
```

Recebe `request` e preenche `region`. Zero indica sucesso. Em falha desfaz as reservas parciais.

[Fonte · platform/include/ps5platform/exec.h L62](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/exec.h#L62) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/exec.c#L89)

### `ps5_exec_protect`

```c
int ps5_exec_protect(const struct ps5_exec_region *region, size_t offset, size_t bytes, bool writable);
```

Atualiza a política de acesso de uma subfaixa da região. O resultado indica o estado da operação.

[Fonte · platform/include/ps5platform/exec.h L66](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/exec.h#L66) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/exec.c#L148)

### `ps5_exec_free`

```c
void ps5_exec_free(struct ps5_exec_region *region);
```

Libera a região e suas vistas. Ignora um descritor zerado.

[Fonte · platform/include/ps5platform/exec.h L69](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/exec.h#L69) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/exec.c#L161)

### `ps5_exec_live`

```c
void ps5_exec_live(uint64_t *regions, uint64_t *bytes);
```

Escreve em `regions` e `bytes` os totais atuais do alocador de regiões.

[Fonte · platform/include/ps5platform/exec.h L72](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/exec.h#L72) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/exec.c#L175)

### `ps5_exec_allocate`

```c
void *ps5_exec_allocate(size_t bytes, uintptr_t anchor);
```

Interface simplificada do alocador JIT. Retorna o endereço do bloco ou NULL.

[Fonte · platform/include/ps5platform/exec.h L83](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/exec.h#L83) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/exec.c#L258)

### `ps5_exec_release`

```c
int ps5_exec_release(void *base);
```

Libera o bloco da interface simplificada. Retorna zero ou BAD_REQUEST para endereço desconhecido.

[Fonte · platform/include/ps5platform/exec.h L86](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/exec.h#L86) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/exec.c#L301)
