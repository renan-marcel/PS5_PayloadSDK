# Manutenção do site

O [GitHub Pages](https://renan-marcel.github.io/PS5_PayloadSDK/) acompanha a branch main. Cada página usa os mesmos arquivos Markdown do repositório. O gerador divide o guia Rust por assunto e mantém as notas das versões em páginas separadas.

## Gerar localmente

Na raiz do clone, use Node.js 22 ou superior, npm e tar. A primeira execução baixa a documentação da release Rust.

```powershell
npm --prefix website ci --ignore-scripts
npm --prefix website run build
```

O resultado fica em `website/dist`. Para testar a busca, sirva essa pasta por HTTP. Se tiver Python instalado, execute `python -m http.server 8080 --directory website/dist` e abra http://localhost:8080/.

## Editar e validar

1. Edite o Markdown de origem. Para incluir outro documento, registre o caminho, o título e o grupo na lista em [build.mjs](../website/build.mjs).
2. Execute o build. Ele verifica caminhos de arquivos, âncoras, páginas internas, as 135 etapas e a presença das páginas iniciais da API.
3. Confira a navegação, a busca e os exemplos em tela larga e estreita. Abra um PR. O [workflow](../.github/workflows/pages.yml) verifica o build antes da publicação.
4. A publicação só ocorre a partir de main. Em caso de falha, verifique a execução em Actions. O diretório gerado não entra no Git.

## Atualizar a API

O gerador verifica o SHA-256 de rust-api.tar.gz antes de extraí-lo. Ao promover outra versão, atualize a versão e o hash no gerador com os valores da release testada. Revise também as notas, o resumo de validação e os links de download. A pasta `website/.cache` guarda o arquivo conferido para builds locais posteriores.

## Atualizar a referência

O [índice do SDK](Referencia.md) organiza as páginas em `Docs/API`. O extrator [symbols.mjs](../website/symbols.mjs) usa as gramáticas de C, C++ e Rust para obter assinaturas e linhas de origem nos arquivos selecionados. Ao criar um módulo, inclua seu caminho no extrator e registre a seção em [reference.mjs](../website/reference.mjs).

Edite as descrições em `website/platform.txt`, `compat.txt`, `rust.txt` ou `internal.txt`. Cada linha começa pela chave do símbolo seguida de espaço e descrição. Os contratos dos exemplos C++ ficam no gerador. Revise comportamento, unidades e erros sempre que a implementação mudar, mesmo que a assinatura permaneça igual.

```powershell
npm --prefix website run reference
npm --prefix website run build
git diff -- Docs/API
```

Inclua os arquivos gerados no mesmo commit. O build compara o Markdown com a saída do gerador e rejeita contratos ausentes ou sem símbolo. A validação automática não avalia o significado do texto.
