# C · Vídeo e AGC

[Referência do SDK](../Referencia.md)

Os cabeçalhos descrevem interfaces externas. Verifique o código de retorno do serviço antes de consultar os parâmetros de saída.

## videoout.h

### `struct ps5_video_out_buffer`

```c
struct ps5_video_out_buffer {
   void *data;
   void *metadata;
   void *reserved[2];
};
```

`data` aponta para a imagem e `metadata` para seus metadados. `reserved` mantém espaço reservado pela interface.

[Fonte · platform/include/ps5platform/videoout.h L40](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L40)

### `sceVideoOutOpen`

```c
int sceVideoOutOpen(int32_t user, int32_t bus, int32_t index, const void *parameter);
```

Solicita saída para `user`, barramento `bus` e `index` com parâmetros adicionais. Retorna identificador ou erro.

[Fonte · platform/include/ps5platform/videoout.h L68](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L68) · Declaração sem corpo local identificado

### `sceVideoOutClose`

```c
int sceVideoOutClose(int32_t handle);
```

Encerra a saída identificada por `handle`.

[Fonte · platform/include/ps5platform/videoout.h L69](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L69) · Declaração sem corpo local identificado

### `sceVideoOutSetFlipRate`

```c
int sceVideoOutSetFlipRate(int32_t handle, int32_t rate);
```

Define a taxa de apresentação. `rate` zero permite uma troca a cada intervalo vertical.

[Fonte · platform/include/ps5platform/videoout.h L71](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L71) · Declaração sem corpo local identificado

### `sceVideoOutSetBufferAttribute2`

```c
void sceVideoOutSetBufferAttribute2(void *attribute, uint64_t pixel_format, uint32_t tiling, uint32_t width, uint32_t height, uint64_t reserved1, uint32_t reserved2, uint64_t reserved3);
```

Preenche `attribute` com formato, disposição e dimensões em pixels. Os últimos três campos são reservados.

[Fonte · platform/include/ps5platform/videoout.h L72](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L72) · Declaração sem corpo local identificado

### `sceVideoOutRegisterBuffers2`

```c
int sceVideoOutRegisterBuffers2(int32_t handle, int32_t set, int32_t start, struct ps5_video_out_buffer *buffers, int32_t count, void *attribute, int32_t reserved, void *option);
```

Registra `count` `buffers` com o mesmo `attribute` no conjunto `set` a partir de `start`. Zero indica sucesso.

[Fonte · platform/include/ps5platform/videoout.h L77](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L77) · Declaração sem corpo local identificado

### `sceVideoOutUnregisterBuffers`

```c
int sceVideoOutUnregisterBuffers(int32_t handle, int32_t set);
```

Remove o conjunto `set` da saída `handle`.

[Fonte · platform/include/ps5platform/videoout.h L80](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L80) · Declaração sem corpo local identificado

### `sceVideoOutSubmitFlip`

```c
int sceVideoOutSubmitFlip(int32_t handle, int32_t buffer_index, uint32_t mode, int64_t argument);
```

Agenda a exibição de `buffer_index` em `mode`. O estado da apresentação devolve `argument` quando a imagem aparece.

[Fonte · platform/include/ps5platform/videoout.h L85](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L85) · Declaração sem corpo local identificado

### `sceVideoOutGetFlipStatus`

```c
int sceVideoOutGetFlipStatus(int32_t handle, uint64_t status[PS5_VIDEO_OUT_FLIP_STATUS_WORDS]);
```

Copia o estado da apresentação para o vetor `status` com o tamanho indicado na assinatura.

[Fonte · platform/include/ps5platform/videoout.h L86](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L86) · Declaração sem corpo local identificado

### `sceVideoOutIsFlipPending`

```c
int sceVideoOutIsFlipPending(int32_t handle);
```

Retorna valor positivo enquanto houver apresentação pendente.

[Fonte · platform/include/ps5platform/videoout.h L88](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L88) · Declaração sem corpo local identificado

### `sceVideoOutWaitVblank`

```c
int sceVideoOutWaitVblank(int32_t handle);
```

Aguarda o intervalo vertical da saída `handle`.

[Fonte · platform/include/ps5platform/videoout.h L89](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L89) · Declaração sem corpo local identificado

### `sceVideoOutIsOutputSupported`

```c
int sceVideoOutIsOutputSupported(int32_t handle, uint32_t mode, const void *reserved1, const void *reserved2, const void *reserved3);
```

Retorna valor positivo quando a saída aceita `mode`.

[Fonte · platform/include/ps5platform/videoout.h L91](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L91) · Declaração sem corpo local identificado

### `sceVideoOutConfigureOutput`

```c
int sceVideoOutConfigureOutput(int32_t handle, uint32_t mode, const void *reserved1, const void *reserved2, const void *reserved3);
```

Solicita o modo `mode` para a saída `handle`. Os demais parâmetros são reservados.

[Fonte · platform/include/ps5platform/videoout.h L93](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/videoout.h#L93) · Declaração sem corpo local identificado

## agc.h

### `struct ps5_agc_submit_description`

```c
struct ps5_agc_submit_description {
   void *words;
   uint32_t word_count;
   uint8_t flag;
   uint8_t padding[3];
};
```

`words` aponta para os comandos e `word_count` informa a quantidade de palavras. `flag` guarda o sinalizador e `padding` completa o layout.

[Fonte · platform/include/ps5platform/agc.h L34](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L34)

### `struct ps5_agc_command_buffer`

```c
struct ps5_agc_command_buffer {
   uint32_t *bottom;
   uint32_t *top;
   uint32_t *up;
   uint32_t *down;
   uintptr_t callback;
   void *user_data;
   uint32_t reserved_dwords;
   uint32_t padding;
};
```

`bottom` e `top` delimitam a área, `up` e `down` são cursores. `callback` e `user_data` identificam a rotina e seu contexto. `reserved_dwords` guarda a reserva em palavras e `padding` completa o layout.

[Fonte · platform/include/ps5platform/agc.h L67](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L67)

### `sceAgcInit`

```c
int32_t sceAgcInit(uint32_t version);
```

Inicializa AGC com a versão indicada por `version`.

[Fonte · platform/include/ps5platform/agc.h L28](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L28) · Declaração sem corpo local identificado

### `sceAgcDriverSubmitDcb`

```c
int32_t sceAgcDriverSubmitDcb(struct ps5_agc_submit_description *description);
```

Submete o bloco de comandos descrito por `description`.

[Fonte · platform/include/ps5platform/agc.h L41](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L41) · Declaração sem corpo local identificado

### `sceAgcSuspendPoint`

```c
int32_t sceAgcSuspendPoint(void);
```

Marca um ponto de suspensão no fluxo gráfico.

[Fonte · platform/include/ps5platform/agc.h L45](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L45) · Declaração sem corpo local identificado

### `sceAgcDriverSetTFRing`

```c
int32_t sceAgcDriverSetTFRing(uintptr_t address, uint32_t size);
```

Configura endereço e tamanho do anel de tesselação.

[Fonte · platform/include/ps5platform/agc.h L51](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L51) · Declaração sem corpo local identificado

### `sceAgcDriverGetTFRing`

```c
int32_t sceAgcDriverGetTFRing(uintptr_t *address, uint32_t *size);
```

Consulta o anel e grava endereço e tamanho nas saídas.

[Fonte · platform/include/ps5platform/agc.h L52](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L52) · Declaração sem corpo local identificado

### `sceAgcDriverSetHsOffchipParam`

```c
int32_t sceAgcDriverSetHsOffchipParam(uint32_t granularity, uint32_t buffering);
```

Define granularidade e armazenamento externo do estágio de tesselação.

[Fonte · platform/include/ps5platform/agc.h L57](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L57) · Declaração sem corpo local identificado

### `sceAgcDriverGetHsOffchipParam`

```c
int32_t sceAgcDriverGetHsOffchipParam(uint16_t *granularity, uint16_t *buffering);
```

Grava a configuração atual em `granularity` e `buffering`.

[Fonte · platform/include/ps5platform/agc.h L58](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L58) · Declaração sem corpo local identificado

### `sceAgcDriverGetWaitRenderingPacketSizeInDwords`

```c
uint32_t sceAgcDriverGetWaitRenderingPacketSizeInDwords(void);
```

Retorna o tamanho do pacote de espera em palavras de 32 bits.

[Fonte · platform/include/ps5platform/agc.h L61](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L61) · Declaração sem corpo local identificado

### `sceAgcDriverWaitUntilSafeForRendering`

```c
uint32_t sceAgcDriverWaitUntilSafeForRendering(uint32_t **up, uint32_t words, uint32_t reserved, uint32_t video, int buffer_index);
```

Descreve uma espera para o índice `buffer_index` da saída `video`. `up` referencia o cursor e `words` indica o espaço em palavras.

[Fonte · platform/include/ps5platform/agc.h L62](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L62) · Declaração sem corpo local identificado

### `sceAgcDcbSetFlip`

```c
uint32_t *sceAgcDcbSetFlip(struct ps5_agc_command_buffer *buffer, uint32_t video, int buffer_index, uint32_t mode, int64_t marker);
```

Registra a troca da imagem `buffer_index` na saída `video` com `mode` e `marker`. Devolve o início do pacote em `buffer`.

[Fonte · platform/include/ps5platform/agc.h L79](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/agc.h#L79) · Declaração sem corpo local identificado
