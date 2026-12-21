# C · Texto e runtime

[Referência do SDK](../Referencia.md)

As variantes de localidade usam as convenções de C. As capacidades de cadeias largas são dadas em elementos quando indicado pela função.

## libc.h · Localidade e suporte

### `ps5_newlocale`

```c
void *ps5_newlocale(int category_mask, const char *name, void *base);
```

Aceita a localidade C, POSIX ou nome vazio. Verifique se o retorno é nulo.

[Fonte · platform/include/ps5platform/libc.h L304](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L304) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/locale.c#L26)

### `ps5_freelocale`

```c
void ps5_freelocale(void *locale);
```

Finaliza o uso do identificador de localidade.

[Fonte · platform/include/ps5platform/libc.h L305](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L305) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/locale.c#L42)

### `ps5_strtod_l`

```c
double ps5_strtod_l(const char *s, char **end, void *locale);
```

Converte s para `double` e indica em `end` onde parou.

[Fonte · platform/include/ps5platform/libc.h L306](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L306) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/locale.c#L102)

### `ps5_strtof_l`

```c
float ps5_strtof_l(const char *s, char **end, void *locale);
```

Converte s para `float` e indica em `end` onde parou.

[Fonte · platform/include/ps5platform/libc.h L307](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L307) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/locale.c#L109)

### `ps5_localeconv`

```c
struct lconv *ps5_localeconv(void);
```

Retorna convenções da localidade C com ponto decimal.

[Fonte · platform/include/ps5platform/libc.h L313](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L313) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L70)

### `ps5_localeconv_l`

```c
struct lconv *ps5_localeconv_l(void *locale);
```

Consulta as convenções fixas de C para o identificador `locale`.

[Fonte · platform/include/ps5platform/libc.h L318](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L318) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L104)

### `ps5_nl_langinfo`

```c
char *ps5_nl_langinfo(int item);
```

Retorna o texto de `item` ou texto vazio quando indisponível.

[Fonte · platform/include/ps5platform/libc.h L321](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L321) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L172)

### `ps5_nl_langinfo_l`

```c
char *ps5_nl_langinfo_l(int item, void *locale);
```

Consulta `item` segundo a localidade C.

[Fonte · platform/include/ps5platform/libc.h L322](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L322) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L125)

### `ps5_strtoll_l`

```c
long long ps5_strtoll_l(const char *s, char **end, int base, void *locale);
```

Converte s em inteiro com sinal na `base` indicada e atualiza `end`.

[Fonte · platform/include/ps5platform/libc.h L323](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L323) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L178)

### `ps5_strtoull_l`

```c
unsigned long long ps5_strtoull_l(const char *s, char **end, int base, void *locale);
```

Converte s em inteiro sem sinal na `base` indicada e atualiza `end`.

[Fonte · platform/include/ps5platform/libc.h L324](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L324) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L185)

### `ps5_strtold_l`

```c
long double ps5_strtold_l(const char *s, char **end, void *locale);
```

Converte s em `long` `double` e atualiza `end`.

[Fonte · platform/include/ps5platform/libc.h L325](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L325) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L192)

### `ps5_snprintf_l`

```c
int ps5_snprintf_l(char *out, size_t size, void *locale, const char *format, ...);
```

Formata em `out` limitado por `size`. Verifique retorno negativo ou maior ou igual à capacidade.

[Fonte · platform/include/ps5platform/libc.h L326](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L326) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L201)

### `ps5_sscanf_l`

```c
int ps5_sscanf_l(const char *in, void *locale, const char *format, ...);
```

Interpreta `in` conforme `format` e devolve a contagem de atribuições ou EOF.

[Fonte · platform/include/ps5platform/libc.h L327](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L327) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L212)

### `ps5_asprintf_l`

```c
int ps5_asprintf_l(char **out, void *locale, const char *format, ...);
```

Aloca a saída formatada em *`out`. Em sucesso libere o texto com free.

[Fonte · platform/include/ps5platform/libc.h L328](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L328) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L223)

### `ps5_strcoll_l`

```c
int ps5_strcoll_l(const char *a, const char *b, void *locale);
```

Compara a e b na localidade C. O sinal do retorno indica a ordem.

[Fonte · platform/include/ps5platform/libc.h L329](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L329) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L234)

### `ps5_strxfrm_l`

```c
size_t ps5_strxfrm_l(char *out, const char *in, size_t size, void *locale);
```

Escreve a chave de ordenação de `in` em `out` com limite `size` e devolve o comprimento necessário.

[Fonte · platform/include/ps5platform/libc.h L330](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L330) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L241)

### `ps5_strftime_l`

```c
size_t ps5_strftime_l(char *out, size_t size, const char *format, const struct tm *time, void *locale);
```

Formata `time` em `out` com limite `size`. Retorna a quantidade de caracteres ou zero.

[Fonte · platform/include/ps5platform/libc.h L331](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L331) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L248)

### `ps5_wcscoll_l`

```c
int ps5_wcscoll_l(const wchar_t *a, const wchar_t *b, void *locale);
```

Compara duas cadeias largas. O sinal do retorno indica a ordem.

[Fonte · platform/include/ps5platform/libc.h L332](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L332) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L255)

### `ps5_wcsxfrm_l`

```c
size_t ps5_wcsxfrm_l(wchar_t *out, const wchar_t *in, size_t size, void *locale);
```

Calcula a chave de ordenação larga de `in` com limite `size` em caracteres largos.

[Fonte · platform/include/ps5platform/libc.h L333](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L333) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L262)

### `ps5_btowc_l`

```c
wint_t ps5_btowc_l(int c, void *locale);
```

Converte o byte c em caractere largo ou WEOF.

[Fonte · platform/include/ps5platform/libc.h L334](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L334) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L271)

### `ps5_wctob_l`

```c
int ps5_wctob_l(wint_t c, void *locale);
```

Converte c em byte único ou retorna EOF.

[Fonte · platform/include/ps5platform/libc.h L335](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L335) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L278)

### `ps5_iswctype_l`

```c
int ps5_iswctype_l(wint_t c, wctype_t class_mask, void *locale);
```

Testa se c pertence à categoria `class_mask`.

[Fonte · platform/include/ps5platform/libc.h L336](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L336) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L285)

### `ps5_mbrlen_l`

```c
size_t ps5_mbrlen_l(const char *s, size_t n, mbstate_t *state, void *locale);
```

Examina até n bytes de s usando `state` para medir o próximo caractere.

[Fonte · platform/include/ps5platform/libc.h L337](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L337) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L303)

### `ps5_mbrtowc_l`

```c
size_t ps5_mbrtowc_l(wchar_t *out, const char *s, size_t n, mbstate_t *state, void *locale);
```

Decodifica até n bytes de s em `out` atualizando `state`.

[Fonte · platform/include/ps5platform/libc.h L338](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L338) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L310)

### `ps5_mbsrtowcs_l`

```c
size_t ps5_mbsrtowcs_l(wchar_t *out, const char **in, size_t size, mbstate_t *state, void *locale);
```

Converte *`in` para até `size` caracteres largos em `out` e mantém o estado da conversão.

[Fonte · platform/include/ps5platform/libc.h L339](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L339) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L317)

### `ps5_mbsnrtowcs_l`

```c
size_t ps5_mbsnrtowcs_l(wchar_t *out, const char **in, size_t in_bytes, size_t size, mbstate_t *state, void *locale);
```

Limita também a entrada a `in_bytes` bytes ao converter para caracteres largos.

[Fonte · platform/include/ps5platform/libc.h L340](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L340) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L341)

### `ps5_wcrtomb_l`

```c
size_t ps5_wcrtomb_l(char *out, wchar_t c, mbstate_t *state, void *locale);
```

Codifica c em `out` e atualiza `state`. Retorna o número de bytes ou indicador de erro.

[Fonte · platform/include/ps5platform/libc.h L342](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L342) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L324)

### `ps5_wcsnrtombs_l`

```c
size_t ps5_wcsnrtombs_l(char *out, const wchar_t **in, size_t in_chars, size_t size, mbstate_t *state, void *locale);
```

Converte até `in_chars` caracteres largos para até `size` bytes em `out`.

[Fonte · platform/include/ps5platform/libc.h L343](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L343) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L381)

### `ps5_mbtowc_l`

```c
int ps5_mbtowc_l(wchar_t *out, const char *s, size_t n, void *locale);
```

Converte o próximo caractere de s em `out` usando no máximo n bytes.

[Fonte · platform/include/ps5platform/libc.h L345](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L345) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L331)

### `ps5____mb_cur_max_l`

```c
int ps5____mb_cur_max_l(void *locale);
```

Consulta o número máximo de bytes por caractere da localidade.

[Fonte · platform/include/ps5platform/libc.h L348](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L348) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L422)

### `ps5____runetype_l`

```c
unsigned long ps5____runetype_l(int c, void *locale);
```

Obtém os indicadores de classificação de c.

[Fonte · platform/include/ps5platform/libc.h L349](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L349) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L432)

### `ps5____tolower_l`

```c
int ps5____tolower_l(int c, void *locale);
```

Retorna a forma minúscula de c quando definida.

[Fonte · platform/include/ps5platform/libc.h L350](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L350) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L465)

### `ps5____toupper_l`

```c
int ps5____toupper_l(int c, void *locale);
```

Retorna a forma maiúscula de c quando definida.

[Fonte · platform/include/ps5platform/libc.h L351](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L351) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L472)

### `ps5___runes_for_locale`

```c
const void *ps5___runes_for_locale(void *locale, int *mb_sb_limit);
```

Obtém a tabela de caracteres e informa o limite de byte único em `mb_sb_limit`.

[Fonte · platform/include/ps5platform/libc.h L352](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L352) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L481)

### `ps5_catopen`

```c
void *ps5_catopen(const char *name, int flag);
```

Catálogos de mensagens indisponíveis. A abertura falha.

[Fonte · platform/include/ps5platform/libc.h L356](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L356) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L494)

### `ps5_catgets`

```c
char *ps5_catgets(void *catalogue, int set, int message, const char *fallback);
```

Devolve `fallback` para a mensagem solicitada.

[Fonte · platform/include/ps5platform/libc.h L357](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L357) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L503)

### `ps5_catclose`

```c
int ps5_catclose(void *catalogue);
```

Encerra a consulta ao catálogo indisponível.

[Fonte · platform/include/ps5platform/libc.h L358](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L358) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L513)

### `ps5_backtrace`

```c
int ps5_backtrace(void **frames, int size);
```

Grava até `size` endereços em `frames` e devolve o total coletado.

[Fonte · platform/include/ps5platform/libc.h L361](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L361) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L544)

### `ps5_backtrace_symbols_fd`

```c
void ps5_backtrace_symbols_fd(void *const *frames, int count, int fd);
```

Escreve a representação de `count` quadros em `fd`.

[Fonte · platform/include/ps5platform/libc.h L362](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L362) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/xlocale.c#L555)

### `ps5___cxa_thread_atexit_impl`

```c
int ps5___cxa_thread_atexit_impl(void (*destructor)(void *), void *object, void *dso);
```

Registra `destructor` para `object` no fim da thread. Os callbacks rodam na ordem inversa ao registro.

[Fonte · platform/include/ps5platform/libc.h L366](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L366) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/cxa.c#L80)

### `ps5_dladdr`

```c
int ps5_dladdr(const void *address, void *info);
```

Consulta de símbolo por `address` indisponível para o executável. Verifique o retorno antes de ler `info`.

[Fonte · platform/include/ps5platform/libc.h L371](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L371) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L292)

### `ps5_pthread_exit`

```c
void ps5_pthread_exit(void *value) __attribute__((__noreturn__));
```

Executa destrutores locais da thread e a encerra com `value`. Não retorna.

[Fonte · platform/include/ps5platform/libc.h L380](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L380) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/threads.c#L426)

### `ps5_thread_stacks`

```c
void ps5_thread_stacks(unsigned *live, unsigned *cached);
```

Informa em `live` e `cached` as contagens de pilhas em uso e em cache.

[Fonte · platform/include/ps5platform/libc.h L384](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L384) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/threads.c#L417)

### `ps5___assert`

```c
void ps5___assert(const char *function, const char *file, int line, const char *expression) __attribute__((__noreturn__));
```

Relata a expressão, função, arquivo e linha da asserção e termina a execução.

[Fonte · platform/include/ps5platform/libc.h L387](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L387) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L267)

### `ps5___memset_chk`

```c
void *ps5___memset_chk(void *destination, int value, size_t length, size_t destination_length);
```

Verifica `length` contra `destination_length` antes de preencher `destination` com `value`.

[Fonte · platform/include/ps5platform/libc.h L389](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L389) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/posix.c#L279)

### `ps5_regcomp`

```c
int ps5_regcomp(struct ps5_regex *preg, const char *pattern, int cflags);
```

Compila `pattern` com `cflags` em `preg`. Zero indica sucesso. Libere com regfree.

[Fonte · platform/include/ps5platform/libc.h L431](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L431) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/regex.c#L24)

### `ps5_regexec`

```c
int ps5_regexec(const struct ps5_regex *preg, const char *string, size_t nmatch, struct ps5_regmatch *pmatch, int eflags);
```

Procura o padrão em `string` usando `eflags` e grava até `nmatch` intervalos em `pmatch`. Zero indica correspondência.

[Fonte · platform/include/ps5platform/libc.h L432](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L432) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/regex.c#L92)

### `ps5_regfree`

```c
void ps5_regfree(struct ps5_regex *preg);
```

Libera recursos internos do padrão compilado em `preg`.

[Fonte · platform/include/ps5platform/libc.h L434](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L434) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/regex.c#L145)

### `ps5_regerror`

```c
size_t ps5_regerror(int code, const struct ps5_regex *preg, char *buffer, size_t size);
```

Converte `code` em texto com capacidade `size` e informa o tamanho necessário.

[Fonte · platform/include/ps5platform/libc.h L435](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L435) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/regex.c#L156)

### `ps5_join_path`

```c
int ps5_join_path(const char *directory, const char *name, char *out, size_t size);
```

Combina `directory` e `name` em `out` com limite `size` para os testes no host.

[Fonte · platform/include/ps5platform/libc.h L438](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/include/ps5platform/libc.h#L438) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/platform/src/directory.c#L78)
