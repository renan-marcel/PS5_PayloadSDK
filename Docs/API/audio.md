# C · Captura de áudio

[Referência do SDK](../Referencia.md)

Use a interface de microfone para gerenciar fila, sincronização e descarte. AudioIn declara as chamadas do serviço externo.

## microphone.h

### `ps5_microphone_options_t`

```c
typedef struct ps5_microphone_options {
  int user_id;
  unsigned sample_rate;
  unsigned frames_per_read;
  unsigned queue_frames;
} ps5_microphone_options_t;
```

`user_id` identifica o usuário. `sample_rate` em Hz igual a zero tenta 48000 e depois 16000. Uma taxa explícita deve ser 48000 ou 16000. `frames_per_read` zero escolhe 256 quadros. `queue_frames` zero escolhe 4096 e a fila deve comportar ao menos um bloco.

[Fonte · platform/include/ps5platform/microphone.h L17](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/microphone.h#L17)

### `ps5_microphone_stats_t`

```c
typedef struct ps5_microphone_stats {
  uint64_t captured_frames;
  uint64_t delivered_frames;
  uint64_t dropped_frames;
  unsigned sample_rate;
  unsigned frames_per_read;
  int silent_state;
  int last_error;
} ps5_microphone_stats_t;
```

`captured_frames`, `delivered_frames` e `dropped_frames` contam captura, entrega e descarte. `sample_rate` e `frames_per_read` informam a configuração efetiva. `silent_state` é o estado de silêncio e `last_error` o último erro.

[Fonte · platform/include/ps5platform/microphone.h L24](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/microphone.h#L24)

### `ps5_microphone_t`

```c
typedef struct ps5_microphone ps5_microphone_t;
```

Recurso opaco com dispositivo, thread e fila circular protegida por mutex. O chamador controla a vida útil por open e close.

[Fonte · platform/include/ps5platform/microphone.h L15](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/microphone.h#L15)

### `ps5_microphone_open`

```c
int ps5_microphone_open(ps5_microphone_t **out, const ps5_microphone_options_t *options);
```

Recebe `out` e `options` obrigatórios. Em sucesso retorna zero e grava o recurso em *`out`. Erros incluem -EINVAL, -ENOMEM e códigos nativos.

[Fonte · platform/include/ps5platform/microphone.h L36](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/microphone.h#L36) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/microphone.c#L129)

### `ps5_microphone_read`

```c
int ps5_microphone_read(ps5_microphone_t *mic, int16_t *samples, size_t capacity_frames, unsigned timeout_ms);
```

Lê até `capacity_frames` amostras mono de 16 bits em `samples`. `timeout_ms` zero consulta sem esperar e UINT32_MAX aguarda sem prazo. Retorna a quantidade entregue, zero sem dados ou código negativo de erro.

[Fonte · platform/include/ps5platform/microphone.h L42](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/microphone.h#L42) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/microphone.c#L198)

### `ps5_microphone_get_stats`

```c
void ps5_microphone_get_stats(ps5_microphone_t *mic, ps5_microphone_stats_t *stats);
```

Copia os contadores de `mic` para `stats` sem consumir áudio. Compare leituras sucessivas para identificar descartes.

[Fonte · platform/include/ps5platform/microphone.h L45](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/microphone.h#L45) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/microphone.c#L227)

### `ps5_microphone_close`

```c
void ps5_microphone_close(ps5_microphone_t *mic);
```

Encerra a captura, aguarda a thread e libera dispositivo e fila. Termine as leituras concorrentes antes de fechar.

[Fonte · platform/include/ps5platform/microphone.h L47](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/microphone.h#L47) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/microphone.c#L241)

## audioin.h

### `sceAudioInInit`

```c
int sceAudioInInit(void);
```

Inicializa o serviço de entrada de áudio. O wrapper trata também o caso de serviço já inicializado.

[Fonte · include/ps5/audioin.h L9](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/include/ps5/audioin.h#L9) · Declaração sem corpo local identificado

### `sceAudioInOpen`

```c
int sceAudioInOpen(int user_id, int type, int index, unsigned length, unsigned rate, unsigned format);
```

Abre a entrada para `user_id`, tipo e índice indicados. `length` define o bloco, `rate` a frequência e `format` o formato. Devolve identificador ou erro negativo.

[Fonte · include/ps5/audioin.h L10](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/include/ps5/audioin.h#L10) · Declaração sem corpo local identificado

### `sceAudioInInput`

```c
int sceAudioInInput(int handle, void *samples);
```

Solicita um bloco do `handle` e escreve em `samples`. O buffer deve comportar o formato e o comprimento da abertura.

[Fonte · include/ps5/audioin.h L12](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/include/ps5/audioin.h#L12) · Declaração sem corpo local identificado

### `sceAudioInGetSilentState`

```c
int sceAudioInGetSilentState(int handle);
```

Consulta o estado de silêncio da entrada aberta. O wrapper verifica os bits de silêncio antes de entregar os dados.

[Fonte · include/ps5/audioin.h L13](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/include/ps5/audioin.h#L13) · Declaração sem corpo local identificado

### `sceAudioInClose`

```c
int sceAudioInClose(int handle);
```

Encerra o dispositivo identificado por `handle`.

[Fonte · include/ps5/audioin.h L14](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/include/ps5/audioin.h#L14) · Declaração sem corpo local identificado
