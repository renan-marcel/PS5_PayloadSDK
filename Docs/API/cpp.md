# C++ · Exemplos

[Referência do SDK](../Referencia.md)

Os três programas usam funções livres. `std::vector` possui os elementos e oferece os iteradores `begin()` e `end()`. `std::thread` representa a execução concorrente. `join()` espera o fim da tarefa. Depois da espera, `joinable()` retorna `false`.

## hello_cxx

### `task`

```cpp
void task(string prefix)
```

Recebe uma cópia de std::`string` em `prefix`. Ordena o vetor entre begin() e end(), imprime o prefixo e 1 2 3 4 5 com cout. Captura o inteiro 42.

[Fonte · samples/hello_cxx/main.cpp L24](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/samples/hello_cxx/main.cpp#L24)

### `main`

```cpp
int main()
```

Imprime a saudação, inicia std::thread com task e o nome do arquivo, chama join() e retorna zero.

[Fonte · samples/hello_cxx/main.cpp L43](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/samples/hello_cxx/main.cpp#L43)

## hello_cxx23

### `task`

```cpp
void task( const std::string_view prefix )
```

Recebe uma visão emprestada `std`::`string_view`. O exemplo ignora `prefix`, ordena o vetor com `std`::ranges::sort e imprime 1 2 3 4 5 com for_each e print. Captura o inteiro 1337.

[Fonte · samples/hello_cxx23/main.cpp L24](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/samples/hello_cxx23/main.cpp#L24)

### `main`

```cpp
int main()
```

Imprime a saudação, inicia std::thread com task e o nome do arquivo, chama join() e retorna zero.

[Fonte · samples/hello_cxx23/main.cpp L47](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/samples/hello_cxx23/main.cpp#L47)

## hello_cmake

### `task`

```cpp
void task(string prefix)
```

Recebe uma cópia de std::`string` em `prefix`. Ordena o vetor entre begin() e end(), imprime o prefixo e 1 2 3 4 5 com cout. Captura o inteiro 42.

[Fonte · samples/hello_cmake/main.cpp L24](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/samples/hello_cmake/main.cpp#L24)

### `main`

```cpp
int main()
```

Imprime a saudação, inicia std::thread com task e o nome do arquivo, chama join() e retorna zero.

[Fonte · samples/hello_cmake/main.cpp L43](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/samples/hello_cmake/main.cpp#L43)
