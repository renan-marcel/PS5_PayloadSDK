# Primeiros passos

O PS5 Payload SDK é um projeto independente para desenvolvimento homebrew. Escolha o SDK Rust v1.7.2 para aplicativos `no_std` ou consulte a [camada C e C++](../platform/README.md) para integrar a biblioteca de plataforma.

## Preparar o ambiente

Use Git, PowerShell e Docker Compose com contêineres Linux x86-64. No Windows, o roteiro funciona com Docker Desktop. O script não invoca o WSL diretamente. A primeira compilação baixa ferramentas, dependências e a distribuição C v0.45.

```powershell
git --version
docker version
docker compose version
```

O comando `docker version` precisa mostrar o servidor. Se aparecer apenas o cliente, inicie o Docker e confirme o contexto ativo.

## Compilar a versão estável

Em uma pasta de trabalho nova, execute os comandos abaixo no PowerShell. O clone fixa o código da versão que acompanha a documentação da API.

```powershell
git clone --branch v1.7.2 https://github.com/renan-marcel/PS5_PayloadSDK.git
Set-Location PS5_PayloadSDK
.\docker\rust-test\test.ps1
```

O script roda os testes de host, compila os exemplos para o alvo e verifica os hashes do ELF, da documentação e do pacote de exemplos. No Windows, o arquivo final é `C:\Dev\output\suite.elf`. No Linux, fica em `artifacts/rust/output/suite.elf`. O build substitui o arquivo de mesmo nome.

## Escolher o modo

| Opção | Resultado |
| --- | --- |
| Sem opção | Gera o ELF com as 195 etapas. As pausas somam treze minutos no console. |
| `-Quick` | Gera o ELF com as etapas 181 a 195. As pausas somam um minuto. |
| `-Runs 20` | Executa a suíte completa vinte vezes no Docker. O ELF roda uma vez. |
| `-OutputDir D:\builds` | Altera o destino do ELF. |

A [release v1.7.2](https://github.com/renan-marcel/PS5_PayloadSDK/releases/tag/v1.7.2) também oferece o ELF completo (`suite.elf`), o título nativo compilado (`PPSA99516.zip`), a documentação HTML, o pacote dos [25 exemplos](../rust/samples/README.md) e SHA256SUMS. Para conferir um arquivo baixado, compare o resultado de `Get-FileHash .\suite.elf -Algorithm SHA256` com a linha correspondente em SHA256SUMS.

## Criar seu aplicativo

Siga o [guia Rust](Rust.md#criar-um-projeto-fora-do-repositorio) para copiar o modelo externo e gerar `app.elf`. O projeto usa um buffer na pilha por padrão. A opção `-Alloc` ativa o alocador da plataforma.

## Solução de problemas

- **Falha em git archive** — use um clone Git com a revisão disponível localmente. O pacote de código-fonte em ZIP não contém o histórico.
- **Falha em cargo --locked** — confira as versões do SDK usadas pelo projeto e pelo lockfile. Compare com o [modelo da versão](../rust/template/Cargo.lock).
- **Resumo com falhas** — registre os IDs indicados e a versão. Uma etapa pulada pode depender de uma anterior que falhou. Consulte o [roadmap](Roadmap.md) para localizar o grupo de testes.
- **Resultados diferentes no host e no PS5** — o Docker simula o heap e as notificações e acelera as pausas. Registre o firmware e o contexto de execução ao comparar resultados.
