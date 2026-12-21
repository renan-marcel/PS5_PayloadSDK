# SDK C e C++

O fork reúne o SDK C de base, a biblioteca `libps5platform.a` e o workspace Rust. Para desenvolver em Rust, o [build com Docker](Inicio.md) prepara a camada C. Para projetos em C ou C++, escolha o fluxo abaixo conforme as bibliotecas de que o projeto precisa.

## Escolher a distribuição

| Objetivo | Ponto de partida |
| --- | --- |
| Compilar um exemplo do SDK C original | [Pré-requisitos e instalação do SDK C](../README.md#prerequisites) |
| Usar os recursos de plataforma do fork | [Instalação por revisão](../platform/README.md) |
| Ver como os componentes se relacionam | [Mapa do repositório](../BASE_CONHECIMENTO.md) |
| Comparar dados de uma aplicação com medições anteriores | [Observações sobre a plataforma](../platform/docs/PROBE.md) |

A distribuição binária do SDK C original e a release Rust do fork têm arquivos diferentes. Para obter a biblioteca de plataforma, o script [setup-sdk.sh](../platform/tools/setup-sdk.sh) combina a base C v0.45 com os headers, wrappers e fontes do fork. Ele confere o hash do download e registra o commit em `.ps5-sdk-revision`.

## Compilar um primeiro exemplo

Depois de instalar o SDK C, ajuste o caminho para o diretório de instalação. No shell de um ambiente POSIX, a partir da raiz do clone, execute

```sh
export PS5_PAYLOAD_SDK=/opt/ps5-payload-sdk
make -C samples/hello_world
```

| Exemplo | Objetivo |
| --- | --- |
| [hello_world](../samples/hello_world) | Compilar uma aplicação mínima com Make |
| [hello_cmake](../samples/hello_cmake) e [hello_meson](../samples/hello_meson) | Comparar sistemas de build |
| [hello_cxx](../samples/hello_cxx) e [hello_cxx23](../samples/hello_cxx23) | Consultar exemplos de C++ |
| [microphone_stream](../samples/microphone_stream/README.md) | Interpretar níveis de áudio e os limites da captura |

## Plataforma e evidências

Os testes de host em [platform/tests](../platform/tests) usam um modelo do sistema. Os relatórios de [platform/evidence](../platform/evidence) registram observações em contextos específicos. Disponibilidade de um símbolo na compilação não comprova o comportamento da função no console.

A nota técnica `platform/docs/ELEVATION.md` trata das restrições de acesso ao armazenamento em um contexto de aplicação específico. O fluxo padrão de compilação Rust não depende desse componente. Os testes de arquivos usam uma área temporária isolada.

## Microfone

A entrada é escolhida pelo sistema. Ela pode ser o microfone do controle, de um headset ou de outro dispositivo. Houve confirmação de captura em uma aplicação com identidade própria. O teste de um ELF isolado encontrou uma falha de abertura. A suíte Rust não testa a captura de áudio. Consulte a [API de captura](../platform/docs/DUALSENSE_MICROPHONE.md) para distinguir os cenários.
