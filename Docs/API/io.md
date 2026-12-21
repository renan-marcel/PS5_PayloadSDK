# C · Arquivos e fluxos

[Referência do SDK](../Referencia.md)

FDV suspende arquivos ociosos para reduzir o uso de descritores. O fluxo de escrita assíncrona tem fila própria. O aceite na fila antecede a confirmação de gravação.

## fdv.h

### `struct ps5_fdv_ops`

```c
struct ps5_fdv_ops {
   int (*open)(const char *path, int flags, mode_t mode);
   int (*close)(int fd);
   int (*dup2)(int from, int to);
   off_t (*lseek)(int fd, off_t offset, int whence);
   int (*fstat)(int fd, struct stat *status);
   int (*placeholder)(void);
   void (*log)(const char *line);
};
```

Tabela de callbacks. `open` e `close` gerem descritores, `dup2` substitui o destino, `lseek` reposiciona e `fstat` consulta identidade. `placeholder` cria o substituto temporário e `log` recebe uma linha de diagnóstico.

[Fonte · platform/include/ps5platform/fdv.h L57](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L57)

### `struct ps5_fdv_stats`

```c
struct ps5_fdv_stats {
   unsigned live;
   unsigned parked;
   unsigned high_water;
   unsigned long parks;
   unsigned long unparks;
   unsigned long limit_hits;
   unsigned long failures;
   int disabled;
};
```

`live` e `parked` contam arquivos ativos e suspensos. `high_water` marca o limiar. `parks` e `unparks` acumulam suspensões e retomadas. `limit_hits` e `failures` contam ocorrências do limite e falhas. `disabled` indica desativação.

[Fonte · platform/include/ps5platform/fdv.h L67](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L67)

### `ps5_fdv_pin`

```c
typedef uint32_t ps5_fdv_pin;
```

Token temporário que impede a suspensão do arquivo durante uma operação.

[Fonte · platform/include/ps5platform/fdv.h L80](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L80)

### `ps5_fdv_init`

```c
int ps5_fdv_init(const struct ps5_fdv_ops *ops, unsigned high_water, unsigned batch);
```

Instala `ops` e verifica a substituição de descritores. Zero em `high_water` seleciona 192 e zero em `batch` seleciona 32. Falha com -1 desativa a suspensão.

[Fonte · platform/include/ps5platform/fdv.h L86](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L86) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L422)

### `ps5_fdv_open`

```c
int ps5_fdv_open(const char *path, int flags, mode_t mode);
```

Abre `path` absoluto com `flags` e `mode`. Registra arquivos regulares e tenta novamente após EMFILE. Retorna descritor ou -1.

[Fonte · platform/include/ps5platform/fdv.h L90](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L90) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L451)

### `ps5_fdv_close`

```c
int ps5_fdv_close(int fd);
```

Remove `fd` do controle e devolve o resultado do fechamento.

[Fonte · platform/include/ps5platform/fdv.h L93](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L93) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L483)

### `ps5_fdv_enter`

```c
int ps5_fdv_enter(int fd, ps5_fdv_pin *pin);
```

Reabre o arquivo suspenso se necessário e preenche `pin`. Retorna zero ou -1 com errno. EIO indica mudança no arquivo.

[Fonte · platform/include/ps5platform/fdv.h L98](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L98) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L494)

### `ps5_fdv_leave`

```c
void ps5_fdv_leave(ps5_fdv_pin pin);
```

Libera a proteção do token obtido por enter ao terminar a operação.

[Fonte · platform/include/ps5platform/fdv.h L99](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L99) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L546)

### `ps5_fdv_dup_note`

```c
void ps5_fdv_dup_note(int from, int to);
```

Registra `to` como cópia de `from` após duplicação bem-sucedida enquanto `from` está protegido.

[Fonte · platform/include/ps5platform/fdv.h L103](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L103) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L559)

### `ps5_fdv_forget`

```c
void ps5_fdv_forget(int fd);
```

Remove `fd` do registro antes da substituição por duplicação.

[Fonte · platform/include/ps5platform/fdv.h L105](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L105) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L581)

### `ps5_fdv_keep`

```c
void ps5_fdv_keep(ps5_fdv_pin pin);
```

Impede a suspensão futura do arquivo protegido por `pin`, por exemplo quando há um bloqueio.

[Fonte · platform/include/ps5platform/fdv.h L109](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L109) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L591)

### `ps5_fdv_sending`

```c
int ps5_fdv_sending(int fd, ps5_fdv_pin *pin);
```

Protege `fd` como enter e registra uma transferência em andamento. Em sucesso finalize com sent.

[Fonte · platform/include/ps5platform/fdv.h L120](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L120) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L601)

### `ps5_fdv_sent`

```c
void ps5_fdv_sent(ps5_fdv_pin pin, int delivered);
```

Informa em `delivered` se o envio teve sucesso e libera `pin`.

[Fonte · platform/include/ps5platform/fdv.h L121](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L121) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L613)

### `ps5_fdv_received`

```c
int ps5_fdv_received(int fd);
```

Associa `fd` recebido ao arquivo em trânsito quando inequívoco. Retorna 1 se associado ou 0 caso contrário.

[Fonte · platform/include/ps5platform/fdv.h L122](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L122) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L625)

### `ps5_fdv_renamed`

```c
void ps5_fdv_renamed(const char *from, const char *to);
```

Atualiza os caminhos de `from` para `to` após renomeação bem-sucedida.

[Fonte · platform/include/ps5platform/fdv.h L126](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L126) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L670)

### `ps5_fdv_make_room`

```c
unsigned ps5_fdv_make_room(void);
```

Suspende um lote de arquivos ociosos após EMFILE e retorna quantos suspendeu.

[Fonte · platform/include/ps5platform/fdv.h L129](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L129) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L693)

### `ps5_fdv_park_idle`

```c
unsigned ps5_fdv_park_idle(unsigned count);
```

Suspende até `count` arquivos ociosos e devolve o total efetivo.

[Fonte · platform/include/ps5platform/fdv.h L132](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L132) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L705)

### `ps5_fdv_get_stats`

```c
void ps5_fdv_get_stats(struct ps5_fdv_stats *stats);
```

Copia os contadores do serviço para `stats`.

[Fonte · platform/include/ps5platform/fdv.h L134](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fdv.h#L134) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fdv.c#L716)

## offload.h

### `ps5_offload_setup`

```c
int ps5_offload_setup(const char *local_root, const char *const *server_roots, unsigned count);
```

Configura a correspondência entre `local_root` e as `count` raízes de `server_roots`. A primeira chamada inicializa o serviço. Zero indica disponibilidade.

[Fonte · platform/include/ps5platform/offload.h L38](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/offload.h#L38) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/offload.c#L92)

### `ps5_offload_note_write`

```c
void ps5_offload_note_write(size_t bytes, double ms);
```

Registra uma gravação de `bytes` em `ms` milissegundos para estimar a velocidade.

[Fonte · platform/include/ps5platform/offload.h L42](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/offload.h#L42) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/offload.c#L161)

### `ps5_offload_wanted`

```c
bool ps5_offload_wanted(void);
```

Indica se o serviço está disponível e observou queda de desempenho nos últimos dois minutos.

[Fonte · platform/include/ps5platform/offload.h L46](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/offload.h#L46) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/offload.c#L171)

### `ps5_offload_begin`

```c
struct ps5_offload *ps5_offload_begin(const char *local_path, unsigned long long at);
```

Abre fluxo para estender `local_path` a partir do tamanho atual `at` em bytes. Retorna NULL se falhar.

[Fonte · platform/include/ps5platform/offload.h L52](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/offload.h#L52) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/offload.c#L301)

### `ps5_offload_write`

```c
int ps5_offload_write(struct ps5_offload *stream, const void *bytes, size_t size);
```

Copia `size` `bytes` para a fila de `stream` e espera quando cheia. Retorna zero ou -1 em falha irrecuperável.

[Fonte · platform/include/ps5platform/offload.h L57](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/offload.h#L57) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/offload.c#L332)

### `ps5_offload_end`

```c
int ps5_offload_end(struct ps5_offload *stream);
```

Espera a gravação da fila e libera `stream`. Zero confirma todos os bytes gravados.

[Fonte · platform/include/ps5platform/offload.h L61](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/offload.h#L61) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/offload.c#L366)

## ftp.h

### `struct ps5_ftp`

```c
struct ps5_ftp {
   int control;
   int code;
   char reply[256];
};
```

`control` é o descritor da sessão local. `code` e `reply` armazenam o código e o texto da resposta.

[Fonte · platform/include/ps5platform/ftp.h L22](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/ftp.h#L22)

### `ps5_ftp_open`

```c
int ps5_ftp_open(struct ps5_ftp *ftp, unsigned port);
```

Inicializa `ftp` para o serviço local na porta `port`. Retorna zero ou -1 com sessão fechada.

[Fonte · platform/include/ps5platform/ftp.h L30](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/ftp.h#L30) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/ftp.c#L99)

### `ps5_ftp_command`

```c
int ps5_ftp_command(struct ps5_ftp *ftp, const char *format, ...) __attribute__((format(printf, 2, 3)));
```

Formata uma solicitação com `format` e argumentos variáveis. Devolve o código da resposta ou -1 em falha de conexão.

[Fonte · platform/include/ps5platform/ftp.h L34](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/ftp.h#L34) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/ftp.c#L81)

### `ps5_ftp_append_begin`

```c
int ps5_ftp_append_begin(struct ps5_ftp *ftp, const char *path);
```

Abre um fluxo para acrescentar dados ao arquivo `path` sem truncar. Retorna descritor de dados ou -1.

[Fonte · platform/include/ps5platform/ftp.h L39](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/ftp.h#L39) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/ftp.c#L190)

### `ps5_ftp_size`

```c
long long ps5_ftp_size(struct ps5_ftp *ftp, const char *path);
```

Consulta o tamanho de `path` em bytes ou retorna -1.

[Fonte · platform/include/ps5platform/ftp.h L42](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/ftp.h#L42) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/ftp.c#L145)

### `ps5_ftp_list`

```c
int ps5_ftp_list(struct ps5_ftp *ftp, const char *path, void (*entry)(void *context, const char *name, int directory), void *context);
```

Para cada entrada de `path` chama `entry` com `context`, nome e indicador de diretório. Retorna zero ou -1.

[Fonte · platform/include/ps5platform/ftp.h L46](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/ftp.h#L46) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/ftp.c#L153)

### `ps5_ftp_send`

```c
int ps5_ftp_send(int data, const void *bytes, size_t size);
```

Envia `size` `bytes` do buffer pela conexão `data`. Retorna zero ou -1.

[Fonte · platform/include/ps5platform/ftp.h L50](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/ftp.h#L50) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/ftp.c#L205)

### `ps5_ftp_transfer_end`

```c
int ps5_ftp_transfer_end(struct ps5_ftp *ftp, int data);
```

Fecha `data` e aguarda a confirmação da sessão `ftp`. Retorna zero quando confirmado ou -1.

[Fonte · platform/include/ps5platform/ftp.h L54](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/ftp.h#L54) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/ftp.c#L221)

### `ps5_ftp_close`

```c
void ps5_ftp_close(struct ps5_ftp *ftp);
```

Fecha a conexão de controle da sessão.

[Fonte · platform/include/ps5platform/ftp.h L63](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/ftp.h#L63) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/ftp.c#L256)
