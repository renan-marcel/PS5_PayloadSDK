# Rust SDK v1.2.1 — correções da suíte

Branch de desenvolvimento. A confirmação de 180 testes no PS5 com firmware 13.60 refere-se à v1.2.0-dev. Falta validar este build no console.

- A etapa 162 exige ENOENT. EACCES e EIO falham. Os casos de nomes repetidos e diretório ocupado também verificam a causa nativa do erro. A suíte relê os bytes após criação exclusiva recusada, acréscimo, truncamento e renomeação.
- Se apenas o aviso falhar, a falha continua no resumo. Os testes dependentes podem executar quando a operação funcionou. Uma falha funcional mantém os bloqueios anteriores.
- O executável registra diretamente o erro de pthread_join. A decisão de pular os próximos testes independe do texto mostrado na tela. O link da suíte requer `-Wl,--wrap=pthread_join`, já incluído no build do Docker.

## Regressão

Execute `.\docker\rust-test\test.ps1`. O Docker confere os 180 resultados, as últimas 15 etapas, os erros injetados e a limpeza de arquivos. O teste de falha na etapa 9 simula o erro depois de aguardar a thread real e exige 171 etapas puladas. A interface pública Rust foi preservada.
