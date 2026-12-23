# C · Diagnóstico e CPU

[Referência do SDK](../Referencia.md)

## platform.h

### `ps5_platform_report`

```c
int ps5_platform_report(char *line, size_t size);
```

Formata em `line` com capacidade `size` um resumo de regiões, objetos, vistas e reservas. Retorna o comprimento da linha.

[Fonte · platform/include/ps5platform/platform.h L28](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/platform.h#L28) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/report.c#L10)

## klog.h

### `sceKernelDebugOutText`

```c
int sceKernelDebugOutText(int channel, const char *text);
```

Encaminha `text` ao canal de diagnóstico `channel` e devolve o código nativo.

[Fonte · platform/include/ps5platform/klog.h L22](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/klog.h#L22) · Declaração sem corpo local identificado

### `ps5_klog_capture_stderr`

```c
int ps5_klog_capture_stderr(const char *prefix);
```

Redireciona stderr com prefixo `prefix`. Repetir a instalação não altera a captura. Retorna zero ou -1 com errno.

[Fonte · platform/include/ps5platform/klog.h L26](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/klog.h#L26) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/klog.c#L59)

## fp.h

### `ps5_fp_ieee`

```c
void ps5_fp_ieee(void);
```

Restaura arredondamento para o mais próximo, preserva subnormais e mascara exceções de ponto flutuante na thread.

[Fonte · platform/include/ps5platform/fp.h L24](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/fp.h#L24) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/fp.c#L8)

## kernel.h

### `struct ps5_kernel_sw_version`

```c
struct ps5_kernel_sw_version {
   size_t size;
   char text[0x1c];
   uint32_t version;
};
```

`size` indica o tamanho da estrutura. `text` recebe a descrição e `version` o valor numérico.

[Fonte · platform/include/ps5platform/kernel.h L83](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/kernel.h#L83)

### `sceKernelReadTsc`

```c
uint64_t sceKernelReadTsc(void);
```

Consulta o contador de ciclos. Para intervalos use a diferença entre leituras e a frequência do contador.

[Fonte · platform/include/ps5platform/kernel.h L74](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/kernel.h#L74) · Declaração sem corpo local identificado

### `sceKernelGetCurrentCpu`

```c
int32_t sceKernelGetCurrentCpu(void);
```

Devolve o índice da CPU atual. A thread pode migrar após a consulta.

[Fonte · platform/include/ps5platform/kernel.h L76](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/kernel.h#L76) · Declaração sem corpo local identificado

### `scePthreadGetaffinity`

```c
int32_t scePthreadGetaffinity(pthread_t thread, uint64_t *mask);
```

Consulta as CPUs permitidas para `thread` e grava a máscara em `mask`.

[Fonte · platform/include/ps5platform/kernel.h L78](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/kernel.h#L78) · Declaração sem corpo local identificado

### `scePthreadSetaffinity`

```c
int32_t scePthreadSetaffinity(pthread_t thread, uint64_t mask);
```

Solicita para `thread` o conjunto de CPUs indicado pela máscara `mask`.

[Fonte · platform/include/ps5platform/kernel.h L79](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/kernel.h#L79) · Declaração sem corpo local identificado

### `sceKernelGetTscFrequency`

```c
uint64_t sceKernelGetTscFrequency(void);
```

Consulta a frequência do contador em ciclos por segundo.

[Fonte · platform/include/ps5platform/kernel.h L80](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/kernel.h#L80) · Declaração sem corpo local identificado

### `sceKernelGetSystemSwVersion`

```c
int32_t sceKernelGetSystemSwVersion(struct ps5_kernel_sw_version *version);
```

Consulta a versão do sistema e preenche `version`.

[Fonte · platform/include/ps5platform/kernel.h L88](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/kernel.h#L88) · Declaração sem corpo local identificado
