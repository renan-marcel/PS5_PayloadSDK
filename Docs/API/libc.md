# C · Compatibilidade POSIX

[Referência do SDK](../Referencia.md)

As substituições têm limites próprios. Verifique em especial as respostas simuladas de espaço em disco e os serviços indisponíveis.

## libc.h · Sistema e arquivos

### `struct ps5_regex`

```c
struct ps5_regex {
   int re_magic;
   size_t re_nsub;
   const char *re_endp;
   void *re_g;
};
```

`re_nsub` conta subexpressões, `re_endp` delimita o padrão quando aplicável. `re_magic` e `re_g` são internos. Libere o padrão compilado com regfree.

[Fonte · platform/include/ps5platform/libc.h L394](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L394)

### `struct ps5_regmatch`

```c
struct ps5_regmatch {
   int64_t rm_so;
   int64_t rm_eo;
};
```

`rm_so` indica o início e `rm_eo` o fim exclusivo da correspondência em bytes. -1 indica grupo ausente.

[Fonte · platform/include/ps5platform/libc.h L400](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L400)

### `ps5_gmtime_r`

```c
struct tm *ps5_gmtime_r(const time_t *time, struct tm *result);
```

Converte `time` para UTC sob mutex. Retorna `result` preenchido ou NULL.

[Fonte · platform/include/ps5platform/libc.h L94](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L94) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L49)

### `ps5_localtime_r`

```c
struct tm *ps5_localtime_r(const time_t *time, struct tm *result);
```

Converte `time` para hora local sob mutex. Retorna `result` preenchido ou NULL.

[Fonte · platform/include/ps5platform/libc.h L95](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L95) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L60)

### `ps5_arc4random`

```c
uint32_t ps5_arc4random(void);
```

Gera inteiro de 32 bits com SplitMix64. Inadequado para segredos.

[Fonte · platform/include/ps5platform/libc.h L98](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L98) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L73)

### `ps5_arc4random_buf`

```c
void ps5_arc4random_buf(void *buffer, size_t bytes);
```

Preenche `bytes` posições de `buffer` com dados pseudoaleatórios sem garantia criptográfica.

[Fonte · platform/include/ps5platform/libc.h L99](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L99) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L90)

### `ps5_arc4random_uniform`

```c
uint32_t ps5_arc4random_uniform(uint32_t bound);
```

Retorna inteiro pseudoaleatório inferior a `bound` ou zero para limites menores que dois.

[Fonte · platform/include/ps5platform/libc.h L100](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L100) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L103)

### `ps5_statvfs`

```c
int ps5_statvfs(const char *path, struct statvfs *result);
```

Preenche `result` com valores simulados de volume gravável e 16 GiB livres. Não mede o espaço disponível em `path`.

[Fonte · platform/include/ps5platform/libc.h L105](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L105) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L584)

### `ps5_fstatvfs`

```c
int ps5_fstatvfs(int fd, struct statvfs *result);
```

Versão por descritor `fd` da estimativa simulada de `statvfs`.

[Fonte · platform/include/ps5platform/libc.h L106](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L106) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L598)

### `ps5_statfs`

```c
int ps5_statfs(const char *path, void *result);
```

Escreve dados simulados em `result` no formato struct statfs do FreeBSD.

[Fonte · platform/include/ps5platform/libc.h L109](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L109) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L149)

### `ps5_fstatfs`

```c
int ps5_fstatfs(int fd, void *result);
```

Equivalente por descritor da resposta simulada de statfs.

[Fonte · platform/include/ps5platform/libc.h L110](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L110) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L167)

### `ps5_umask`

```c
mode_t ps5_umask(mode_t mask);
```

Ignora `mask` e devolve zero. A configuração não persiste.

[Fonte · platform/include/ps5platform/libc.h L113](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L113) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L185)

### `ps5_fork`

```c
pid_t ps5_fork(void);
```

Criação de processo indisponível. Falha com ENOSYS.

[Fonte · platform/include/ps5platform/libc.h L117](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L117) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L192)

### `ps5_setsid`

```c
pid_t ps5_setsid(void);
```

Criação de sessão indisponível. Falha com EPERM.

[Fonte · platform/include/ps5platform/libc.h L118](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L118) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L199)

### `ps5_wait4`

```c
pid_t ps5_wait4(pid_t pid, int *status, int options, void *usage);
```

Sem processos filhos para aguardar. Falha com ECHILD.

[Fonte · platform/include/ps5platform/libc.h L119](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L119) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L206)

### `ps5_strcasestr`

```c
char *ps5_strcasestr(const char *haystack, const char *needle);
```

Busca `needle` em `haystack` ignorando diferenças de caixa ASCII. Retorna a primeira ocorrência ou NULL.

[Fonte · platform/include/ps5platform/libc.h L123](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L123) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L570)

### `ps5_getpwuid_r`

```c
int ps5_getpwuid_r(uid_t uid, struct passwd *entry, char *buffer, size_t size, struct passwd **result);
```

Consulta simulada por `uid`. Retorna zero com *`result` nulo por ausência de cadastro.

[Fonte · platform/include/ps5platform/libc.h L127](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L127) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L217)

### `ps5_getpwuid`

```c
struct passwd *ps5_getpwuid(uid_t uid);
```

Retorna NULL para qualquer `uid`.

[Fonte · platform/include/ps5platform/libc.h L128](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L128) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L229)

### `ps5_getpwnam_r`

```c
int ps5_getpwnam_r(const char *name, struct passwd *entry, char *buffer, size_t size, struct passwd **result);
```

Consulta simulada por `name`. Nenhuma conta é encontrada.

[Fonte · platform/include/ps5platform/libc.h L130](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L130) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L237)

### `ps5_posix_madvise`

```c
int ps5_posix_madvise(void *address, size_t length, int advice);
```

Aplica `advice` à faixa `address` de `length` bytes. Devolve diretamente o número do erro ou zero.

[Fonte · platform/include/ps5platform/libc.h L134](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L134) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L249)

### `ps5_strsignal`

```c
char *ps5_strsignal(int signal);
```

Devolve descrição textual de `signal` com indicação para sinal desconhecido.

[Fonte · platform/include/ps5platform/libc.h L138](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L138) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L255)

### `ps5_memccpy`

```c
void *ps5_memccpy(void *destination, const void *source, int c, size_t size);
```

Copia até `size` bytes de `source` para `destination`. Para após c e retorna o endereço seguinte no destino ou NULL se ausente.

[Fonte · platform/include/ps5platform/libc.h L142](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L142) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L276)

### `ps5_times`

```c
clock_t ps5_times(struct tms *buffer);
```

Preenche `buffer` com tempos de CPU e devolve a contagem de ticks.

[Fonte · platform/include/ps5platform/libc.h L146](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L146) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L295)

### `ps5_sockatmark`

```c
int ps5_sockatmark(int fd);
```

Consulta se `fd` alcançou a marca de dados fora de banda.

[Fonte · platform/include/ps5platform/libc.h L150](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L150) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L310)

### `ps5_accept4`

```c
int ps5_accept4(int fd, struct sockaddr *address, unsigned int *length, int flags);
```

Aceita conexão em `fd` e aplica `flags` ao novo descritor. `address` e `length` recebem dados do par. Retorna o descritor ou -1.

[Fonte · platform/include/ps5platform/libc.h L154](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L154) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L317)

### `ps5_getpagesizes`

```c
int ps5_getpagesizes(size_t sizes[], int count);
```

Informa uma página de 16 KiB. `sizes` é a saída e `count` limita a quantidade de entradas.

[Fonte · platform/include/ps5platform/libc.h L159](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L159) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L338)

### `ps5_pthread_getaffinity_np`

```c
int ps5_pthread_getaffinity_np(pthread_t thread, size_t size, void *set);
```

Grava em `set` de `size` bytes a máscara das CPUs permitidas para `thread`.

[Fonte · platform/include/ps5platform/libc.h L169](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L169) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L362)

### `ps5_realpath`

```c
char *ps5_realpath(const char *path, char *resolved);
```

Normaliza `path` e verifica os componentes por stat. Retorna o caminho absoluto ou NULL com erro como ENOENT ou ENOTDIR.

[Fonte · platform/include/ps5platform/libc.h L176](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L176) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L376)

### `ps5_sysconf`

```c
long ps5_sysconf(int name);
```

Consulta a configuração `name`. A contagem de CPUs considera as permitidas à aplicação.

[Fonte · platform/include/ps5platform/libc.h L186](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L186) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L465)

### `ps5_pthread_setaffinity_np`

```c
int ps5_pthread_setaffinity_np(pthread_t thread, size_t size, const void *set);
```

Lê de `set` com `size` bytes a máscara solicitada para `thread`.

[Fonte · platform/include/ps5platform/libc.h L187](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L187) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L485)

### `ps5_posix_fallocate`

```c
int ps5_posix_fallocate(int fd, off_t offset, off_t length);
```

Garante comprimento mínimo `offset` + `length` para `fd`. Retorna zero ou código de erro.

[Fonte · platform/include/ps5platform/libc.h L192](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L192) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L501)

### `ps5_access`

```c
int ps5_access(const char *path, int mode);
```

Testa `path` conforme `mode`. Retorna zero ou -1 com errno. A operação real ainda pode falhar.

[Fonte · platform/include/ps5platform/libc.h L201](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L201) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L529)

### `ps5_utimensat`

```c
int ps5_utimensat(int directory, const char *path, const struct timespec times[2], int flags);
```

Ajusta acesso e modificação de `path` relativo a `directory` com precisão de microssegundos.

[Fonte · platform/include/ps5platform/libc.h L204](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L204) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L634)

### `ps5_futimens`

```c
int ps5_futimens(int fd, const struct timespec times[2]);
```

Ajusta os dois horários de `fd` com precisão de microssegundos.

[Fonte · platform/include/ps5platform/libc.h L205](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L205) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L649)

### `ps5_clock_nanosleep`

```c
int ps5_clock_nanosleep(clockid_t clock, int flags, const struct timespec *request, struct timespec *remaining);
```

Espera conforme `clock` e `flags`. Converte prazo absoluto em duração. `remaining` recebe o intervalo residual quando aplicável.

[Fonte · platform/include/ps5platform/libc.h L208](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L208) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L659)

### `ps5_getaddrinfo`

```c
int ps5_getaddrinfo(const char *node, const char *service, const struct addrinfo *hints, struct addrinfo **result);
```

Consulta de `node` e `service` indisponível nesta implementação. Trate o código de erro antes de acessar `result`.

[Fonte · platform/include/ps5platform/libc.h L212](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L212) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L682)

### `ps5_freeaddrinfo`

```c
void ps5_freeaddrinfo(struct addrinfo *info);
```

Rotina de compatibilidade para descarte de `info`.

[Fonte · platform/include/ps5platform/libc.h L214](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L214) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L727)

### `ps5_gai_strerror`

```c
const char *ps5_gai_strerror(int error);
```

Traduz `error` da família EAI para texto.

[Fonte · platform/include/ps5platform/libc.h L216](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L216) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L694)

### `ps5_gethostbyaddr`

```c
struct hostent *ps5_gethostbyaddr(const void *address, unsigned int length, int type);
```

Consulta por endereço indisponível. Nenhuma entrada é devolvida.

[Fonte · platform/include/ps5platform/libc.h L217](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L217) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L733)

### `ps5_gethostbyname`

```c
struct hostent *ps5_gethostbyname(const char *name);
```

Consulta por nome indisponível. Nenhuma entrada é devolvida.

[Fonte · platform/include/ps5platform/libc.h L218](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L218) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L743)

### `ps5_getnameinfo`

```c
int ps5_getnameinfo(const void *address, unsigned int length, char *host, unsigned int host_size, char *service, unsigned int service_size, int flags);
```

Conversão de endereço para nome indisponível. Verifique o erro antes de ler `host` ou `service`.

[Fonte · platform/include/ps5platform/libc.h L219](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L219) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L750)

### `ps5_if_nameindex`

```c
struct if_nameindex *ps5_if_nameindex(void);
```

Enumeração de interfaces indisponível. Não há lista válida para percorrer.

[Fonte · platform/include/ps5platform/libc.h L221](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L221) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L764)

### `ps5_if_freenameindex`

```c
void ps5_if_freenameindex(struct if_nameindex *list);
```

Rotina de compatibilidade para descarte da lista de interfaces.

[Fonte · platform/include/ps5platform/libc.h L222](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L222) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L788)

### `ps5_if_nametoindex`

```c
unsigned int ps5_if_nametoindex(const char *name);
```

Consulta de índice por `name` indisponível. Zero indica falha.

[Fonte · platform/include/ps5platform/libc.h L223](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L223) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L771)

### `ps5_if_indextoname`

```c
char *ps5_if_indextoname(unsigned int index, char *name);
```

Consulta de nome por `index` indisponível. NULL indica falha.

[Fonte · platform/include/ps5platform/libc.h L224](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L224) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/libc.c#L779)

### `ps5_getcwd`

```c
char *ps5_getcwd(char *buffer, size_t size);
```

Reconstrói o caminho do diretório atual. Retorna o caminho ou NULL se a consulta falhar.

[Fonte · platform/include/ps5platform/libc.h L229](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L229) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L272)

### `ps5_opendir`

```c
DIR *ps5_opendir(const char *path);
```

Abre `path` para leitura de diretório. Retorna `DIR` ou NULL. Use closedir ao terminar.

[Fonte · platform/include/ps5platform/libc.h L232](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L232) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L156)

### `ps5_fdopendir`

```c
DIR *ps5_fdopendir(int fd);
```

Cria um fluxo de diretório sobre `fd`. Após sucesso feche pelo fluxo.

[Fonte · platform/include/ps5platform/libc.h L233](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L233) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L137)

### `ps5_readdir`

```c
struct dirent *ps5_readdir(DIR *directory);
```

Retorna a próxima entrada ou NULL. Copie os dados necessários antes de avançar.

[Fonte · platform/include/ps5platform/libc.h L234](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L234) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L180)

### `ps5_rewinddir`

```c
void ps5_rewinddir(DIR *directory);
```

Reinicia a leitura de `directory`.

[Fonte · platform/include/ps5platform/libc.h L235](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L235) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L226)

### `ps5_dirfd`

```c
int ps5_dirfd(DIR *directory);
```

Consulta o descritor associado ao fluxo `directory`.

[Fonte · platform/include/ps5platform/libc.h L236](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L236) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L240)

### `ps5_closedir`

```c
int ps5_closedir(DIR *directory);
```

Fecha o descritor e libera o fluxo. Retorna zero ou -1.

[Fonte · platform/include/ps5platform/libc.h L237](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L237) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L251)

### `ps5_openat`

```c
int ps5_openat(int directory, const char *name, int flags, ...);
```

Abre `name` em relação a `directory` com `flags` e modo adicional para criação. Retorna fd ou -1.

[Fonte · platform/include/ps5platform/libc.h L242](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L242) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L345)

### `ps5_unlinkat`

```c
int ps5_unlinkat(int directory, const char *name, int flags);
```

Remove a entrada `name` relativa a `directory` conforme `flags`. Retorna zero ou -1.

[Fonte · platform/include/ps5platform/libc.h L243](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L243) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L364)

### `ps5_fchmodat`

```c
int ps5_fchmodat(int directory, const char *name, mode_t mode, int flags);
```

Altera `mode` de `name` relativo a `directory`. Verifique o retorno antes de assumir sucesso.

[Fonte · platform/include/ps5platform/libc.h L244](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L244) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L373)

### `ps5_fstatat`

```c
int ps5_fstatat(int directory, const char *name, struct stat *status, int flags);
```

Consulta `name` relativo a `directory` e preenche `status` conforme `flags`.

[Fonte · platform/include/ps5platform/libc.h L245](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L245) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L383)

### `ps5_mkdirat`

```c
int ps5_mkdirat(int directory, const char *name, mode_t mode);
```

Cria `name` sob `directory` com `mode`. Retorna zero ou -1.

[Fonte · platform/include/ps5platform/libc.h L246](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L246) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L392)

### `ps5_renameat`

```c
int ps5_renameat(int from_directory, const char *from, int to_directory, const char *to);
```

Renomeia `from` para `to` resolvendo os dois diretórios separadamente. Retorna zero ou -1.

[Fonte · platform/include/ps5platform/libc.h L247](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L247) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L401)

### `ps5_qsort_r`

```c
void ps5_qsort_r(void *base, size_t count, size_t size, void *thunk, int (*compare)(void *thunk, const void *a, const void *b));
```

Ordena `base` no lugar com `count` elementos de `size` bytes. A variante FreeBSD passa `thunk` antes dos elementos a `compare`.

[Fonte · platform/include/ps5platform/libc.h L251](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L251) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L46)

### `ps5_mkstemps`

```c
int ps5_mkstemps(char *path_template, int suffix_length);
```

Substitui seis X antes do sufixo de `suffix_length` bytes em `path_template` gravável. Retorna fd ou -1.

[Fonte · platform/include/ps5platform/libc.h L256](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L256) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L61)

### `ps5_tmpfile`

```c
FILE *ps5_tmpfile(void);
```

Cria fluxo temporário de leitura e escrita removendo o nome na criação. Feche o `FILE` após usar.

[Fonte · platform/include/ps5platform/libc.h L259](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L259) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L146)

### `ps5_mkstemp`

```c
int ps5_mkstemp(char *path_template);
```

Cria arquivo substituindo seis X finais no modelo mutável. Retorna fd ou -1. O nome permanece até unlink.

[Fonte · platform/include/ps5platform/libc.h L260](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L260) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L87)

### `ps5_isatty`

```c
int ps5_isatty(int fd);
```

Retorna zero com ENOTTY ou EBADF para descritor fechado.

[Fonte · platform/include/ps5platform/libc.h L266](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L266) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L95)

### `ps5_link`

```c
int ps5_link(const char *existing, const char *name);
```

Criação de link físico indisponível. Retorna -1.

[Fonte · platform/include/ps5platform/libc.h L267](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L267) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L102)

### `ps5_symlink`

```c
int ps5_symlink(const char *target, const char *name);
```

Criação de link simbólico indisponível. Retorna -1.

[Fonte · platform/include/ps5platform/libc.h L268](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L268) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L111)

### `ps5_readlink`

```c
ssize_t ps5_readlink(const char *path, char *buffer, size_t size);
```

Não há links simbólicos disponíveis. Verifique o erro antes de usar `buffer`.

[Fonte · platform/include/ps5platform/libc.h L269](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L269) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L120)

### `ps5_fchown`

```c
int ps5_fchown(int fd, uid_t owner, gid_t group);
```

Mudança de proprietário e grupo indisponível. Retorna falha.

[Fonte · platform/include/ps5platform/libc.h L270](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L270) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L132)

### `ps5_openlog`

```c
void ps5_openlog(const char *ident, int option, int facility);
```

Aceita `ident`, `option` e `facility` sem alterar a identidade do log.

[Fonte · platform/include/ps5platform/libc.h L273](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L273) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L175)

### `ps5_popen`

```c
FILE *ps5_popen(const char *command, const char *mode);
```

Não cria subprocessos. Retorna NULL com ENOSYS.

[Fonte · platform/include/ps5platform/libc.h L276](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L276) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L185)

### `ps5_pclose`

```c
int ps5_pclose(FILE *stream);
```

Não há subprocesso para aguardar. Falha com ENOSYS.

[Fonte · platform/include/ps5platform/libc.h L277](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L277) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L194)

### `ps5_open_memstream`

```c
FILE *ps5_open_memstream(char **buffer, size_t *size);
```

Abre fluxo de escrita em memória. Mantenha as saídas `buffer` e `size` vivas até fechar. Libere o `buffer` final com free.

[Fonte · platform/include/ps5platform/libc.h L286](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L286) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/memstream.c#L129)

### `__wrap_fclose`

```c
int __wrap_fclose(FILE *stream);
```

Fecha `stream` e conclui a atualização de um fluxo de memória.

[Fonte · platform/include/ps5platform/libc.h L287](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L287) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/memstream.c#L227)

### `__wrap_fflush`

```c
int __wrap_fflush(FILE *stream);
```

Sincroniza `stream` e atualiza as saídas do fluxo de memória.

[Fonte · platform/include/ps5platform/libc.h L288](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L288) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/memstream.c#L203)

### `ps5_memfd_create`

```c
int ps5_memfd_create(const char *name, unsigned int flags);
```

Cria descritor anônimo. Ignora `name` e aceita apenas a opção de fechamento na execução. Flags inválidas geram EINVAL.

[Fonte · platform/include/ps5platform/libc.h L296](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L296) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L254)

### `ps5___xuname`

```c
int ps5___xuname(int length, void *names);
```

Preenche `names` com informações do sistema usando `length` como limite de campo.

[Fonte · platform/include/ps5platform/libc.h L299](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L299) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L236)
