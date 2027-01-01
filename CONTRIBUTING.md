# Como contribuir

Você pode começar reproduzindo um erro, melhorando um exemplo ou acrescentando um teste de contrato. Leia o [código de conduta](CODE_OF_CONDUCT.md) e consulte o [roadmap](docs/ROADMAP.md) para localizar o marco afetado.

## Abra uma issue

Pesquise relatos parecidos na aba **Issues** do repositório. Se já existir um, acrescente uma reprodução ou evidência nova. Caso contrário, escolha **New issue** e dê um título que descreva o resultado observado.

- **Erro** — informe o commit, Windows, saída de `rustc -Vv`, comando mínimo, resultado esperado e resultado obtido. Remova dados pessoais e segredos.
- **Proposta** — descreva quem precisa da mudança, um exemplo de uso e como verificar o resultado sem cliques ou modelo de IA.
- **Documentação** — indique o arquivo, o trecho e o que dificultou a reprodução.

Se houver possível vulnerabilidade, use o [fluxo privado](SECURITY.md). Para mudanças de arquitetura, discuta o design antes da implementação. Consulte [AGENTS.md](AGENTS.md) e o [guia de desenvolvimento](docs/desenvolvimento.md).

## Prepare e teste a mudança

1. Siga a [instalação](README.md). Use um fork se precisar de uma cópia com permissão de escrita. Parta de uma `main` atualizada e crie uma branch com `git switch -c fix/revisao-cena`.
2. Para uma correção, reproduza a falha com um teste antes de editar a implementação. Para documentação, confira os caminhos, comandos e exemplos.
3. Rode o teste afetado e a verificação completa na raiz. Para uma mudança em cenas, por exemplo, use os comandos abaixo.

```powershell
cargo test --locked --offline -p engine_authoring --test scenes
powershell.exe -NoProfile -NonInteractive -File scripts/verify.ps1
```

O script usa o cache preparado por `cargo fetch --locked`. Confira a estrutura, formatação, compilação, Clippy, testes, build de release e diagnóstico de dependências duplicadas. O sucesso exige saída zero e `PASS verify`. Em caso de falha, investigue a etapa indicada por `FAIL`.

## Commits e pull requests

Use Conventional Commits no formato `tipo(escopo): resumo`. Exemplos são `fix(history): preservar UUID ao desfazer exclusão` e `docs(readme): explicar a prévia de cena`. Marque incompatibilidades com `!` antes dos dois-pontos e explique a migração.

1. Separe mudanças independentes. Revise `git diff --cached` antes de cada commit.
2. Envie a branch ao seu remoto e abra um pull request para `main`. Vincule a issue, descreva o impacto e mostre como reproduzir o resultado.
3. Liste comandos executados, resultados, limitações e verificações omitidas. Se alterar contratos, inclua schemas, exemplos e testes de compatibilidade e autorização. Registre mudanças visíveis em [Não lançado](CHANGELOG.md).
4. Responda à revisão e repita as verificações afetadas após cada ajuste.
