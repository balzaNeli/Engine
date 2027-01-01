# Guia de desenvolvimento e qualidade

Complementa a [constituição](../AGENTS.md). A [especificação 0.1](superpowers/specs/2027-01-01-engine-3d-ai-native-design.md) define as garantias e os orçamentos por marco. Este guia orienta como demonstrar que uma mudança os respeita.

## Antes de editar — Definition of Ready

- [ ] O objetivo, o que fica de fora, o marco e um resultado observável estão definidos. Identifique os arquivos e responsáveis pelo estado afetado.
- [ ] Leia a especificação, plano e guias aplicáveis. Identifique mudanças de API, formato persistente, autorização, reversibilidade, desempenho e compatibilidade. Resolva ambiguidades relevantes antes de escrever código.
- [ ] Confira ferramentas e permissões disponíveis, mudanças locais e falhas preexistentes. Em Git, confira branch, status e diferenças já preparadas. Preserve edições concorrentes. Se houver sobreposição, releia e integre sem apagar trabalho.
- [ ] Defina como reproduzir o problema ou verificar o resultado e quais testes devem falhar antes da correção. Para documentação, defina quais referências, exemplos e regras conferir.
- [ ] Obtenha as aprovações aplicáveis ao design e ao plano. Confirme que a tarefa inclui a execução pretendida.

## Superpowers conforme a tarefa

Abra a versão instalada de cada skill aplicável e siga suas condições. Os nomes abaixo usam o prefixo `superpowers:`. Não execute todas em sequência por rotina. Se faltar uma skill, ferramenta ou autorização, informe a limitação, preserve as garantias pelo meio disponível e não declare que a etapa ausente ocorreu. Se a etapa for indispensável, indique o bloqueio específico.

| Situação | Skill e resultado esperado |
|---|---|
| Nova capacidade ou mudança de comportamento | `brainstorming` esclarece objetivo, alternativas, riscos e aceitação antes da implementação. Reutilize decisões aprovadas. Registre designs relevantes em `docs/superpowers/specs/YYYY-MM-DD-<tema>-design.md`. |
| Trabalho de implementação em várias etapas com requisitos definidos | `writing-plans` produz plano em `docs/superpowers/plans/YYYY-MM-DD-<tema>.md`. Vincule a especificação, arquivos, interfaces, tarefas verificáveis, testes, comandos e resultados esperados. Revise cobertura e consistência e respeite o método de execução escolhido. |
| Execução que requer isolamento Git | `using-git-worktrees` verifica repositório, isolamento existente, diretório seguro e baseline antes de criar worktree. Respeite a preferência do usuário. Sem Git, não inicialize repositório apenas para seguir este fluxo. |
| Plano com tarefas independentes e delegação autorizada e disponível | `subagent-driven-development` distribui uma tarefa por vez com contexto suficiente e revisão de conformidade e qualidade antes de avançar. |
| Execução direta escolhida ou sem ferramenta de delegação | `executing-plans` orienta o executor a revisar e cumprir o plano, verificar cada etapa e apontar bloqueios. Use uma das duas rotas de execução. |
| Funcionalidade, alteração de comportamento ou correção | `test-driven-development` exige observar primeiro a falha pertinente, aplicar a menor mudança suficiente, confirmar sucesso e refatorar mantendo os testes verdes. Para documentação pura, verifique o conteúdo diretamente. |
| Falha de teste, build, desempenho ou comportamento inesperado | `systematic-debugging` orienta a reprodução, coleta de evidências, isolamento da causa e teste de uma hipótese antes da correção. Registre limitações se a reprodução for intermitente. |
| Tarefa concluída, mudança importante ou integração próxima | `requesting-code-review` orienta revisão do escopo, diferenças, riscos e evidências. Solicite revisão independente quando disponível e autorizada. Diferencie autorrevisão de revisão independente. |
| Retorno de revisão | `receiving-code-review` exige conferir a sugestão contra requisitos e evidências antes de editar. Resolva dúvidas, justifique divergências e teste correções individualmente. |
| Antes de alegar sucesso, criar commit ou propor integração | `verification-before-completion` exige executar as verificações pertinentes sobre a versão final, ler resultados completos e checar códigos de saída. |
| Implementação terminada em branch Git e testes aprovados | `finishing-a-development-branch` orienta a decisão de integração e limpeza. Não publique, descarte mudanças ou remova worktrees alheias sem autorização. |

## Evidências por mudança

| Área | Critério mínimo aplicável |
|---|---|
| Unidade | Cubra resultado, limites, erro e invariantes com dados determinísticos. Isole relógio e aleatoriedade. O núcleo roda sem janela, modelo ou driver. |
| Integração | Exercite o host real e adaptadores afetados. Compare estado, erros e autorização para entradas equivalentes na biblioteca, CLI, MCP e editor. Simule participantes sem depender de IA externa. |
| Regressão | Reproduza o defeito no teste e confirme a correção. Preserve o caso na suíte. Justifique migrações de expectativas com a mudança de contrato. |
| Segurança e persistência | Teste negação, revogação, isolamento entre projetos, conflito, repetição, reinicialização e falhas injetadas conforme o risco. Verifique ausência de escrita parcial e de dados protegidos em resultados e logs. |
| Contratos e docs | Gere e compare schemas em CI. Valide exemplos, clientes suportados, erros, unidades e semântica. Versione quebras e documente migração. Confira links relativos a partir do arquivo que os contém. |
| Imagem | Registre revisão desenhada, pose, backend, GPU, driver, resolução e PNG. Compare com referência aprovada por backend nas condições da seção 20. Máscara não vazia, IoU ≥ 0,99 e erro RGB médio absoluto ≤ 2/255. Investigue diferenças antes de atualizar referências. Ausência de GPU significa etapa pulada e impede aceite gráfico A3/B1. |
| Desempenho | Compare antes e depois em release, mesma máquina, cenário e versões controladas. Use semente 42, aquecimento de 10 s e cinco medições de 60 s. Relate dispersão, P50/P95/P99, memória e alocações. Compare acesso tipado, reflexão e API quando relevantes. Investigue regressão superior a 10% em duas séries. Consulte cargas e orçamentos na seção 20. |

## Verificação do workspace Rust

Após existir workspace com lockfile, execute na raiz para entregas de código e na CI. Durante o desenvolvimento, use também testes focados. Cada comando deve terminar com código zero. Confira se os testes esperados realmente executaram.

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

Acrescente verificações específicas do marco, inclusive integração gráfica e benchmarks quando aplicáveis. Se só mudou documentação, confira conteúdo, caminhos e consistência. Não crie um workspace para validar Markdown.

## Dependências, revisão e histórico Git

- Antes de adicionar ou atualizar uma dependência, justifique a necessidade e avalie manutenção, licença, avisos de segurança, MSRV, recursos opcionais, custo transitivo, compatibilidade e suporte Windows. Prefira a menor mudança coerente. Consulte fontes primárias.
- Centralize versões compartilhadas no workspace. Revise o diff do manifesto e de `Cargo.lock`, confira duplicações com `cargo tree -d` e repita as verificações bloqueadas. Não atualize pacotes sem relação. Valide especialmente tipos compartilhados por wgpu, winit e egui.
- Na revisão, confira requisitos, direção das dependências, tratamento de falhas, contratos, autorização, uso de memória e testes. Exija revisão das invariantes de `unsafe`. Corrija bloqueios e repita as verificações afetadas. Se uma mitigação temporária for indispensável, registre risco, responsável e condição de retirada.
- Quando houver Git e a tarefa incluir commits, use Conventional Commits no formato `tipo(escopo): resumo`. Exemplo: `fix(history): preservar UUID ao desfazer exclusão`. Use `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci` ou `chore` conforme a intenção. Sinalize incompatibilidades com `!` e explique a migração. Separe mudanças independentes e confira os caminhos preparados antes de cada commit.

## Antes de entregar — Definition of Done

- [ ] O resultado atende ao escopo aprovado e aos critérios aplicáveis. Não há implementação simulada, teste enfraquecido ou falha ocultada.
- [ ] Interfaces, permissões, dados persistentes, reversão e desempenho foram verificados conforme o impacto. A documentação acompanha a mudança.
- [ ] A revisão aplicável foi concluída, bloqueios resolvidos e verificações repetidas depois da última edição. O conjunto final de arquivos preserva alterações alheias.
- [ ] O relato distingue resultados medidos, metas, falhas preexistentes, testes pulados e pendências. Inclua comandos ou método de conferência, resultados e riscos residuais. Se faltar evidência obrigatória, indique o que continua sem aprovação.
