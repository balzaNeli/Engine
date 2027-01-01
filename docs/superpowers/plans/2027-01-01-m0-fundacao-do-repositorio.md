# M0 — Fundação do repositório Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Entregar um repositório local reproduzível no Windows, com uma biblioteca Rust mínima e uma verificação offline que devolva falhas reais ao agente e à CI.

**Architecture:** A raiz contém o workspace virtual e a política de versionamento. A primeira biblioteca delimita o núcleo sem introduzir operações fictícias. Uma verificação de estrutura, uma bateria de qualidade e um ensaio isolado comprovam o caminho de sucesso e o de falha.

**Tech Stack:** Git, Rust Edition 2024, Cargo, rustfmt, Clippy, Windows x64 MSVC e Windows PowerShell 5.1 ou compatível. Sem dependências Cargo externas.

**Spec:** [Design aprovado, seções 12–13 e 19–21](../specs/2027-01-01-engine-3d-ai-native-design.md), [arquitetura técnica](../specs/2027-01-01-arquitetura-tecnica-design.md), [ADR 001](../../adr/0001-fronteiras.md), [roadmap M0](../../ROADMAP.md) e [constituição](../../../AGENTS.md).

## Global Constraints

- Plano pendente. Não executar durante a revisão do planejamento. Os comandos abaixo são instruções para a futura execução autorizada a partir da raiz.
- Windows x64 MSVC, Rust Edition 2024, resolver 3. Rust e Cargo 1.100.1 são a referência local documentada, sem estabelecer MSRV ou instalar toolchain. Registrar versões reais e desvios.
- Nenhuma engine pronta, GUI, GPU, ECS, SDK, dependência de rede, credencial, workflow de provedor externo ou projeto de jogo. Nenhuma nova API de produto até M1.
- Apenas engine_core em M0. engine_contracts e engine_authoring entram em M1. O conjunto A1 será validado em M2. Não seguir o scaffold anterior de três pacotes de [01-ambiente](../../01-ambiente.md).
- Usar fastsh no Windows. Comandos de PowerShell executam arquivos inteiros via `powershell.exe -NoProfile -NonInteractive -File`, sem mudar a política de execução da máquina. Elevar ou instalar somente se autorizado à parte.
- Preservar alterações e arquivos existentes. Antes de cada commit, conferir status, caminhos e diferenças. Commits locais quando autorizados, sem push. Nunca usar inclusão indiscriminada, descarte ou limpeza do trabalho alheio.

## Review Focus

1. Diretório dentro de outro repositório ou worktree existente. A tarefa 1 distingue raiz própria, ancestral e pasta sem Git.
2. Exclusões globais escondendo Cargo.lock ou arquivos de autoria. A tarefa 1 verifica padrões e a tarefa 2 confirma rastreamento.
3. Manifesto que compila fora do workspace ou traz dependências gráficas. A tarefa 2 inspeciona metadados, árvore e vínculo real.
4. Um processo filho falha e o último comando mascara o código. A tarefa 3 exige erro verificável em uma cópia com Rust propositalmente mal formatado.
5. O projeto só funciona graças a arquivos locais não rastreados ou caminho sem espaços. A tarefa 3 verifica um clone independente offline em diretório com espaços.

---

## Mapa de arquivos

| Caminho relativo à raiz | Alteração e dono |
|---|---|
| `.gitignore` | T1, ignorar somente artefatos gerados já conhecidos |
| `README.md` | T1, corrigir referências relativas à raiz e apontar para o roadmap. T3, instruções reproduzíveis |
| `Cargo.toml` | T2, workspace virtual, membros e metadados herdados |
| `crates/engine_core/Cargo.toml` | T2, biblioteca local sem dependências |
| `crates/engine_core/src/lib.rs` | T2, limite do domínio e documentação de crate |
| `Cargo.lock` | T2, gerado offline por Cargo e versionado |
| `scripts/check-workspace.ps1` | T2, teste executável da estrutura, metadados e vínculo |
| `scripts/test-verify.ps1` | T3, ensaio de aceitação do verificador em clone temporário |
| `scripts/verify.ps1` | T3, entrada única sem interação para agentes e CI |

O diretório administrativo do Git é gerenciado pelo próprio Git. Não editar arquivos em .git. A documentação já existente só entra como base inicial em repositório novo, após revisão explícita do conteúdo. Nenhuma outra alteração de produto pertence a M0.

### Task 1: Estabelecer raiz, histórico e política de arquivos

**Files:**
- Create: `.gitignore` se ausente, preservando padrões preexistentes.
- Modify: `README.md` apenas nos links e indicação do roadmap.
- Test: `.gitignore` e `README.md` por verificações externas abaixo. Não criar um framework de testes para esses arquivos.

**Interfaces:**
- Consumes: diretório selecionado, `AGENTS.md`, `README.md`, `docs/ROADMAP.md` e guias em `docs/`.
- Produces: raiz Git validada, documentação navegável, target ignorado, manifestos e lockfile rastreáveis.

- [ ] **1. Conferir precondições sem escrever.** Executar `pwd`, `git --version`, `git rev-parse --show-toplevel`, `git status --short`, `rustc -Vv`, `cargo -V`, `rustfmt --version`, `cargo clippy --version` e `rustup show active-toolchain` se rustup estiver disponível. Comparar caminhos canônicos Windows. Esperar host x86_64-pc-windows-msvc. Ausência real de repositório é esperada na primeira execução. Erro de acesso, propriedade duvidosa ou raiz ancestral exige resolver o contexto antes de inicializar. Não alterar configuração global.
- [ ] **2. Escrever primeiro a verificação de aceitação no registro da tarefa.** Caso `root_and_tracking` exige uma raiz exatamente igual ao projeto, target ignorado pela regra local, Cargo.lock rastreável e links dos oito guias resolvendo sob docs. Executar `git rev-parse --show-toplevel` e `rg -n '\]\((0[1-8]-[^)]+\.md)\)' README.md`. Antes, esperar falha de Git se ainda não inicializado e ocorrências de links sem prefixo docs. Se a raiz já existir, preservar histórico e testar apenas a lacuna restante.
- [ ] **3. Criar a base mínima quando autorizada.** Somente se confirmado diretório independente sem Git, executar `git init -b main` na raiz. Não reinicializar repositório existente. Em repositório novo, revisar a lista explícita abaixo e registrar a base documental antes de isolar o trabalho. Se já houver histórico, não recomitar arquivos do usuário. Aplicar `superpowers:using-git-worktrees` conforme o isolamento escolhido após existir HEAD, ao terminar a etapa 4. Não executar a implementação na branch principal sem autorização.
- [ ] **4. Registrar a base documental somente no caso inicial.** Conferir `git status --short --untracked-files=all` e comparar com a lista abaixo. Incluir apenas os arquivos revisados, com `git add -- <caminhos revisados>`, verificar `git diff --cached --name-only` e `git diff --cached --check`. Se autorizado, criar `docs(repo): registrar a base técnica aprovada`. Não alterar documentos preexistentes para esconder alertas. Se não for possível criar a base, reportar o bloqueio para worktree e ensaio do clone.
- [ ] **5. Executar teste negativo das exclusões antes de escrever a regra.** `git check-ignore -v --no-index -- target/m0-probe` deve retornar 1 sem padrão local em uma raiz limpa. Se excluir globalmente, registrar a origem. `git check-ignore -v --no-index -- Cargo.lock Cargo.toml crates/engine_core/src/lib.rs docs/ROADMAP.md` deve retornar 1 sem correspondências. Verificar cada saída antes de continuar.
- [ ] **6. Aplicar mudança mínima.** Acrescentar `/target/` à raiz de .gitignore. Não ignorar Cargo.lock, documentos ou fontes. Corrigir destinos relativos de README.md para `docs/01-ambiente.md` até `docs/08-ia.md`, inclusive referências repetidas, e apontar para `docs/ROADMAP.md` como sequência vigente. Manter referências históricas identificadas como tal.
- [ ] **7. Repetir as verificações.** Exigir raiz correta, primeiro check-ignore com saída 0 indicando .gitignore local, segundo com 1 sem correspondências, busca de links antigos com 1 e alvos existentes por `rg --files docs`. Um código de erro operacional não conta como ausência de correspondência.
- [ ] **8. Revisar e registrar.** `git add -- .gitignore README.md`, revisar `git diff --cached -- .gitignore README.md`, executar `git diff --cached --check` e usar `git commit -m "chore(repo): definir exclusões e navegação inicial" -- .gitignore README.md` quando autorizado.

**Lista permitida para a base documental inicial** — expandir os caminhos abaixo literalmente. Se faltar arquivo ou houver conteúdo novo, revisar a diferença antes de incluí-lo. Não adicionar por diretório.

```text
AGENTS.md
README.md
docs/01-ambiente.md
docs/02-arquitetura.md
docs/03-render.md
docs/04-editor.md
docs/05-cenas.md
docs/06-validacao.md
docs/07-runtime.md
docs/08-ia.md
docs/desenvolvimento.md
docs/ROADMAP.md
docs/adr/0001-fronteiras.md
docs/adr/0002-mundo.md
docs/adr/0003-coordenacao.md
docs/adr/0004-projecao.md
docs/adr/0005-extensoes.md
docs/adr/0006-recuperacao.md
docs/superpowers/specs/2027-01-01-engine-3d-ai-native-design.md
docs/superpowers/specs/2027-01-01-arquitetura-tecnica-design.md
docs/superpowers/specs/2027-01-01-agentes-mcp-design.md
docs/superpowers/plans/2027-01-01-m0-fundacao-do-repositorio.md
```

**Checkpoint de arquitetura 1.** Confirmar raiz, alterações preservadas, branch e isolamento antes de criar o workspace. Nenhum repositório aninhado em crates.

### Task 2: Entregar biblioteca vinculável e teste estrutural offline

**Files:**
- Test: `scripts/check-workspace.ps1`.
- Create: `Cargo.toml`, `crates/engine_core/Cargo.toml`, `crates/engine_core/src/lib.rs`.
- Generate: `Cargo.lock`.

**Interfaces:**
- Consumes: raiz validada em T1 e toolchain MSVC.
- Produces: pacote `engine_core` com alvo lib. `check-workspace.ps1` sem parâmetros resolve a raiz pelo pai de `$PSScriptRoot`, retorna 0 em conformidade e 1 com diagnóstico na falha. Não usar o diretório corrente como fonte de verdade.

- [ ] **1. Escrever o teste primeiro.** Criar o script com os casos abaixo. Capturar erro de ferramenta ausente, validar código de saída antes de interpretar JSON e restaurar o diretório original em finally. As condições seguintes são asserções do teste sobre metadados reais, sem fixtures que simulem Cargo.

```powershell
# workspace_root, core_is_member, core_is_library
if ((Resolve-Path -LiteralPath $metadata.workspace_root).Path -ne $root) { throw 'workspace_root' }
$core = @($metadata.packages | Where-Object { $_.name -eq 'engine_core' })
if ($core.Count -ne 1 -or $metadata.workspace_members -notcontains $core[0].id) { throw 'core_is_member' }
if ($core[0].edition -ne '2024') { throw 'edition' }
$libs = @($core[0].targets | Where-Object { $_.kind -contains 'lib' -and $_.name -eq 'engine_core' })
if ($libs.Count -ne 1) { throw 'core_is_library' }
```

- [ ] **2. Completar a prova de fronteira.** Obter `$metadata` com `cargo metadata --format-version 1 --no-deps --locked --offline` e ConvertFrom-Json. Exigir que manifest_path e src_path resolvam para os dois caminhos de core acima. Executar `cargo tree --offline --locked -p engine_core --no-default-features -e normal --prefix none --format "{p}"`. Comparar o primeiro token de cada linha com wgpu, winit, egui e rmcp. Falhar se houver correspondência ou nenhuma linha do core. Em M0 conferir ainda que a árvore tem apenas o próprio pacote. Não tornar a ausência de qualquer dependência uma regra permanente quando M2 adicionar hecs.
- [ ] **3. Confirmar vermelho.** Executar `powershell.exe -NoProfile -NonInteractive -File scripts/check-workspace.ps1`. Esperar 1 com diagnóstico de manifesto ausente em ambiente limpo. Falha de parsing do script, ferramenta ausente ou política de execução não comprovam o teste.
- [ ] **4. Criar apenas o necessário.** Manifesto virtual com membro explícito crates/engine_core, resolver "3", edição "2024" e versão "0.1.0" em workspace.package. Manifesto do membro com nome engine_core, versão e edição herdadas e publish false. Usar alvo padrão src/lib.rs contendo somente documentação de crate sobre o domínio sem GUI. Não gerar função de exemplo, binário, teste aritmético ou dependência. Não usar cargo new se isso criar arquivos ou repositório adicionais.
- [ ] **5. Gerar lockfile.** Executar `cargo generate-lockfile --offline`. Exigir saída 0. Revisar Cargo.lock gerado. Deve conter apenas engine_core como pacote. Não editar o arquivo manualmente.
- [ ] **6. Confirmar verde.** Repetir o teste da etapa 3 e exigir 0. Executar `cargo test --offline --locked -p engine_core --no-default-features --lib` para compilar, vincular e executar o harness nativo. Zero testes de domínio é esperado e não comprova comportamento de produto. O teste estrutural é o script acima.
- [ ] **7. Verificar a arquitetura.** Conferir workspace virtual, resolver, herança, ausência de dependências e saída de `cargo build --offline --locked -p engine_core --lib`. Confirmar que `git status --short --untracked-files=all` não mostra target e inclui o lockfile.
- [ ] **8. Registrar entrega.** Preparar somente `Cargo.toml Cargo.lock crates/engine_core/Cargo.toml crates/engine_core/src/lib.rs scripts/check-workspace.ps1`. Conferir nomes e whitespace, verificar inclusão de Cargo.lock com `git ls-files --error-unmatch Cargo.lock` e criar commit restrito aos mesmos caminhos com mensagem `build(core): criar workspace Rust 2024 verificável offline`.

**Checkpoint de arquitetura 2.** Rejeitar entrada antecipada de editor, render, host, serialização, MCP ou ECS. Confirmar que o teste é independente de GPU e que a edição é herdada. Ao detalhar M1, ampliar os testes para incluir os dois novos membros e suas dependências permitidas.

### Task 3: Verificar qualidade e provar falha em checkout isolado

**Files:**
- Test: `scripts/test-verify.ps1`.
- Create: `scripts/verify.ps1`.
- Modify: `README.md` na seção de verificação local.

**Interfaces:**
- Consumes: HEAD de T2, scripts/check-workspace.ps1, Cargo.lock e Git local.
- Produces: `verify.ps1` sem argumentos, 0 para sucesso completo, 1 para falha com nome da etapa em stderr. `test-verify.ps1` aceita apenas o switch opcional `-Candidate` para testar o verificador ainda não commitado. Sem switch, testa exclusivamente o conteúdo de HEAD.

- [ ] **1. Escrever o ensaio primeiro.** Resolver a raiz pelo script, capturar HEAD e criar diretório exclusivo com GUID e espaços sob a pasta temporária. Usar `git clone --local --no-hardlinks --no-checkout` da raiz local para esse destino e checkout destacado da revisão capturada. Verificar sucesso de cada comando e confirmar raiz do clone diferente da original. Em modo Candidate, copiar somente scripts/verify.ps1 da raiz para o mesmo caminho do clone. Se faltar, falhar com diagnóstico específico. Não copiar target, lockfile ou fontes do diretório de trabalho.
- [ ] **2. Especificar as provas do ensaio.** Executar o verificador do clone em processo PowerShell filho com caminho absoluto e sem interatividade. Capturar separadamente código e diagnóstico. Após o primeiro sucesso, exigir `git status --porcelain --untracked-files=no` vazio. No clone somente, criar `crates/engine_core/src/bin/m0_format_probe.rs` com o conteúdo Rust válido e deliberadamente mal formatado `fn main(){let _value=1;}`. Rodar o verificador novamente. Asserções do teste:

```powershell
if ($cleanExit -ne 0) { throw 'clean_checkout' }
if ($trackedChanges) { throw 'tracked_files_changed' }
if ($badExit -eq 0 -or $badOutput -notmatch 'FAIL fmt') { throw 'format_failure_not_propagated' }
if ($badOutput -match 'START clippy|PASS verify') { throw 'continued_after_failure' }
```

- [ ] **3. Proteger o projeto.** O arquivo de prova só pode ser escrito depois de confirmar que o destino canônico está dentro do clone exclusivo e que o arquivo não existia. No finally restaurar o diretório de origem. Remover apenas temporários próprios com caminho absoluto validado e autorização aplicável. Se não puder limpar, informar o local. Nunca executar limpeza sobre a raiz original.
- [ ] **4. Confirmar vermelho.** Rodar `powershell.exe -NoProfile -NonInteractive -File scripts/test-verify.ps1 -Candidate`. Esperar 1 por ausência do arquivo candidato após checkout bem-sucedido. Não aceitar falha de clone como vermelho válido.
- [ ] **5. Implementar o verificador mínimo.** Resolver raiz pelo script e manter mudanças de ambiente restritas ao processo. Definir CARGO_NET_OFFLINE=true, usar tratamento terminante para erros PowerShell e inspecionar explicitamente o código imediatamente após cada comando nativo. Executar o teste estrutural em processo filho para que seu exit não termine o verificador. Emitir `START <etapa>` antes de cada passo, propagar diagnóstico original e `FAIL <etapa>` na primeira falha, encerrar com 1. Somente após todos os passos emitir `PASS verify` e encerrar com 0. Ordem obrigatória:

| Etapa | Comando a executar na raiz |
|---|---|
| workspace | `powershell.exe -NoProfile -NonInteractive -File scripts/check-workspace.ps1` |
| fmt | `cargo fmt --all -- --check` |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| test | `cargo test --workspace --locked` |
| release | `cargo build --workspace --release --locked` |

- [ ] **6. Confirmar verde.** Repetir o ensaio Candidate. O primeiro processo do clone deve passar e o segundo falhar especificamente em fmt. O ensaio completo retorna 0 se ambas as observações forem verdadeiras. Executar também `powershell.exe -NoProfile -NonInteractive -File scripts/verify.ps1` no diretório de trabalho. Esperar as cinco etapas e sucesso.
- [ ] **7. Documentar.** Em README.md informar pré-requisitos, entrada local para CI, como executar o ensaio de checkout após commit, interpretação dos códigos e limites do M0. Indicar que o modo offline de M0 independe de cache externo. Ao adicionar a primeira dependência, separar preparação autorizada do cache com lockfile da verificação offline.
- [ ] **8. Revisar e registrar.** Revisar Windows com espaços, falha interrompendo a cadeia, integridade dos scripts e documentação. Preparar somente `scripts/verify.ps1 scripts/test-verify.ps1 README.md`. Conferir `git diff --cached --check` e diferenças por caminho. Criar commit local restrito com mensagem `ci(repo): verificar build offline e propagação de falhas`.
- [ ] **9. Comprovar o estado versionado.** Executar `powershell.exe -NoProfile -NonInteractive -File scripts/test-verify.ps1` sem Candidate e repetir `powershell.exe -NoProfile -NonInteractive -File scripts/verify.ps1` na revisão final. Registrar `git rev-parse HEAD`, `git status --short` e `git diff --check`. Exigir retorno 0 dos testes, sem alterações inesperadas. Se commits não estiverem autorizados, preservar as mudanças e declarar a prova de checkout final pendente.

## Checkpoint final de qualidade

- [ ] Fazer revisão de conformidade com M0 e de qualidade das alterações. Conferir as cinco situações de Review Focus contra as tarefas correspondentes. Distinguir revisão independente de autorrevisão.
- [ ] Confirmar que a prova negativa ocorreu no clone e que os logs do processo filho detectam fmt sem prosseguir. Registrar versão, ambiente, HEAD e saídas, inclusive avisos preexistentes. Não confundir a falha intencional do filho com falha do ensaio.
- [ ] Reexecutar verificações após a última correção. Não iniciar M1, publicar branch ou instalar dependências como parte do encerramento. Usar o fluxo de finalização do guia apenas quando aplicável.
- [ ] Entregar evidências ao responsável e recomendar planejamento de M1 somente após aceite de M0. A ausência de CI hospedada não impede o aceite local. Não declarar pipeline remoto executado.
