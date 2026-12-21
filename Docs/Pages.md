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
