# Engine 3D em Rust para pessoas e agentes de IA

[![Build local de release verificado em e82e621](https://img.shields.io/badge/build_local-e82e621_passou-167455)](scripts/verify.ps1)
[![Workspace 0.1.0 em desenvolvimento](https://img.shields.io/badge/workspace-0.1.0_dev-275d9a)](Cargo.toml)
[![Licença Apache 2.0](https://img.shields.io/badge/licença-Apache_2.0-65469c)](LICENSE)

Crie cenas 3D, consulte entidades e desfaça edições em lote com uma API Rust que funciona offline, sem GPU ou modelo de IA. O projeto reúne três bibliotecas. Por enquanto, as cenas ficam em memória e são descartadas ao encerrar a instância.

## Demonstração

![Prévia, aplicação e reversão do movimento de três cubos, com a saída do teste](docs/demo-cenas.gif)

[Ver as três etapas lado a lado, sem animação](docs/demo-cenas.svg)

O [agente simulado](crates/engine_authoring/tests/scenes.rs) posiciona três cubos sobre uma plataforma, prevê o deslocamento de dois metros em Z e confirma os três movimentos de uma só vez. Depois, desfaz a edição e compara cada entidade com seu estado inicial. A figura combina um esquema visto de cima com a saída do teste. Os números indicam revisões.

## Instalação e primeiro teste

1. No Windows x64, instale Git, Windows PowerShell 5.1 e as ferramentas de compilação do Visual Studio com MSVC x64 e Windows SDK.
2. Instale o [Rust pelo rustup](https://rustup.rs/) com a toolchain estável `x86_64-pc-windows-msvc`. Verifique se Cargo, rustfmt e Clippy estão no `PATH`. A referência local é Rust 1.100.1. A versão mínima ainda não foi definida.
3. Clone ou extraia o repositório e abra o PowerShell na pasta que contém o [Cargo.toml](Cargo.toml). Baixe as dependências uma vez e compile as bibliotecas.

```powershell
cargo fetch --locked
cargo build --workspace --release --locked --offline
```

4. Execute a demonstração offline.

```powershell
cargo test --locked --offline -p engine_authoring --test scenes simulated_agent_edits_three_cubes_and_undoes_batch -- --exact
```

Confira se o resumo mostra `1 passed` e `0 failed`. Para testar todos os cenários, remova o nome do teste e `-- --exact`. Ainda não há executável, editor, renderizador, CLI ou servidor MCP.

## Roteiro

O [roadmap](docs/ROADMAP.md) organiza os marcos. O objetivo é que pessoas no editor e agentes sem interface gráfica usem os mesmos comandos.

A [especificação da versão 0.1](docs/superpowers/specs/2027-01-01-engine-3d-ai-native-design.md) define os critérios de aceite. A etapa 0.1-A prevê autoria por programa, persistência e inspeção sem janela. A 0.1-B acrescenta o editor e a colaboração local.

## API de sessão em memória (M1)

O [catálogo original](docs/contracts/m1.json) preserva a referência de compatibilidade. Os [exemplos de sessão](crates/engine_authoring/tests/execution.rs) usam apenas as bibliotecas locais.

- `engine_core` controla as fases ready → running → stopped. Para reiniciar, crie outra instância.
- `engine_contracts` define Request, Response, erros e descritores. `engine_authoring` oferece Engine e um registro ordenado. O integrador confiável escolhe Access::Read ou Access::Control ao criar a instância. Esse filtro local não autentica processos.
- `Engine::query` aceita engine.version, engine.describe, engine.status, engine.capabilities, commands.list, commands.describe e history.list. Use args vazio, exceto em commands.describe, que recebe name. As consultas continuam disponíveis após encerramento.
- `Engine::execute` aceita engine.start e engine.stop no perfil de controle. A revisão começa em zero e avança uma vez por transição aceita. O ID de pedido correlaciona a resposta, sem deduplicação durável. history.list e Engine::events mostram as mesmas transições locais, sem histórico de projeto ou Undo.

Desserialize o JSON abaixo como `Request` e passe-o a `Engine::execute` para iniciar uma instância pronta.

```json
{"api_version":1,"operation":"engine.start","version":1,"args":{},"request_id":"inicio-1","expected_revision":0}
```

Resultado esperado em caso de sucesso.

```json
{"ok":true,"revision":1,"request_id":"inicio-1","result":{"phase":"running"}}
```

Em falha, examine error.code, error.path e error.message. A revisão e os eventos permanecem intactos. Para publicar uma revisão deliberada de schemas, execute `cargo test --locked -p engine_authoring --test compatibility -- --ignored publish_schema`, revise o diff e rode a suíte normal. Uma quebra de contrato requer nova versão.

## API de cenas em memória (M2)

Consulte o [catálogo atual](docs/contracts/m2.json) e o [teste do agente simulado](crates/engine_authoring/tests/scenes.rs). Execute `cargo test --locked --offline -p engine_authoring --test scenes`. Não há servidor, renderização ou persistência em disco.

Em uma instância com `Access::Control`, envie a primeira mensagem a `Engine::execute`. Para a segunda, use `Engine::query` para prévia. Para confirmar, troque a operação por `changes.apply` e envie a `execute`.

```json
{"api_version":1,"version":1,"operation":"scene.create","args":{"id":"50000000-0000-4000-8000-000000000001","name":"Exemplo"},"expected_revision":0,"request_id":"cena"}
```

```json
{"api_version":1,"version":1,"operation":"changes.preview","expected_revision":1,"request_id":"lote","args":{"scene_id":"50000000-0000-4000-8000-000000000001","commands":[{"operation":"entity.create","version":1,"args":{"id":"50000000-0000-4000-8000-000000000002","name":"Cubo","mesh":{"mesh":"builtin:cube","material":"builtin:default"},"transform":{"position":[0,0.5,0]}}}]}}
```

- A revisão global de autoria começa em zero e é independente de start/stop. Consulte `scene.list` para obter revisão e topos de Undo/Redo mesmo sem cenas. A prévia exige controle e revisão. O perfil é fixo por instância.
- Cada lote de 1 a 500 passos usa uma cena. A criação direta aceita UUID explícito ou gera UUID v4. Em lote, forneça UUIDs para repetir a prévia e referenciar objetos novos. A prévia mostra diferenças locais. Consulte `transform.get` após confirmar para verificar descendentes. Sem diferença a revisão permanece.
- Repita exatamente o pedido de escrita confirmado para recuperar a resposta original. Em conflito releia o estado e reconstrua o pedido com outra chave. Recibos e UUIDs reservados permanecem em memória até descartar a instância e podem crescer com o uso.
- `history.undo` e `history.redo` recebem o `transaction_id` do topo esperado e avançam a revisão. Nova edição descarta Redo. `Engine::with_history_limits` configura retenção, por padrão 1.000 entradas ou 64 MiB de dados reversíveis, excluindo estruturas auxiliares. Uma inversa grande demais impede a confirmação.
- `scene.query` ordena por UUID, retorna 50 entidades por padrão e aceita até 200. Passe `next_cursor` em `cursor`. Reinicie a consulta se mudar a revisão.
- O hecs guarda os componentes em privado. Nome e transformação são obrigatórios. Nomes podem repetir. Edite o pai com `entity.reparent` preservando a pose local, ou use `parent: null` para soltar. Filhos são derivados. Para excluir um pai, remova ou realoque seus filhos no mesmo lote. Ciclos e referências ausentes invalidam a confirmação.
- O glam compõe matrizes globais por colunas em sistema destro, Y acima e frente local −Z. Unidades em metros e segundos. A transformação local começa com posição zero, quaternion XYZW [0,0,0,1] e escala unitária. Campos omitidos em alterações preservam os anteriores. Escala negativa é válida, zero é inválido.
- Visibilidade e MeshRenderer são opcionais. Malha e material são referências lógicas. Apenas `builtin:cube` e `builtin:plane` têm limites calculados, com dimensões unitárias e plano em XZ. A resposta usa `world_bounds` em ordem mínimo, máximo.

## Desenvolvimento no Windows

Com o cache preparado, execute na raiz durante o desenvolvimento.

```powershell
cargo fmt --all
cargo check --workspace --locked --offline
cargo test --workspace --locked --offline
```

Use o mesmo comando para a verificação local e automatizada em um executor Windows.

```powershell
powershell.exe -NoProfile -NonInteractive -File scripts/verify.ps1
```

O script verifica a estrutura do workspace, a formatação, `cargo check`, Clippy sem avisos, os testes, o build release e a listagem de versões duplicadas na árvore de dependências. A saída padrão recebe um evento JSON por linha com o início de cada etapa e `PASS verify` quando todas terminam com sucesso. O processo retorna `0` nesse caso. Uma falha interrompe a cadeia e retorna `1`. A saída de erro recebe os diagnósticos das ferramentas e um evento JSON `FAIL <etapa>` com o detalhe e o código de saída nativo, quando disponível. A listagem de duplicatas é diagnóstica.

Após o commit, execute o ensaio de aceitação para verificar o conteúdo de `HEAD` em um clone temporário local com espaços no caminho.

```powershell
powershell.exe -NoProfile -NonInteractive -File scripts/test-verify.ps1
```

O ensaio retorna `0` quando o clone limpo passa e uma fonte Rust mal formatada inserida apenas no clone produz `FAIL fmt` sem iniciar outra etapa. Violações desse contrato retornam `1`. Antes do commit, `-Candidate` aplica ao clone apenas a cópia de trabalho de `scripts/verify.ps1`.

As bibliotecas usam o cache de pacotes para a verificação offline. O [guia de desenvolvimento](docs/desenvolvimento.md) descreve os critérios de qualidade do projeto.

## Comunidade e licença

Consulte o [guia de contribuição](CONTRIBUTING.md), o [código de conduta](CODE_OF_CONDUCT.md) e o [histórico de mudanças](CHANGELOG.md). Relate vulnerabilidades em privado seguindo a [política de segurança](SECURITY.md).

O projeto é distribuído sob a [Apache License 2.0](LICENSE).

## Guias históricos

Estes guias registram propostas iniciais. Em caso de divergência, siga a especificação 0.1.

| Ordem | Guia | Decisão principal |
|---|---|---|
| 1 | [Ambiente e dependências](docs/01-ambiente.md) | Como preparar e verificar o primeiro build |
| 2 | [Arquitetura](docs/02-arquitetura.md) | Quem controla a cena e como os dados chegam à GPU |
| 3 | [Renderização](docs/03-render.md) | Como sair da janela vazia até o cubo e a grade |
| 4 | [Editor](docs/04-editor.md) | Como navegar, selecionar e editar |
| 5 | [Cenas e assets](docs/05-cenas.md) | Como salvar e importar do Blender |
| 6 | [Marcos e testes](docs/06-validacao.md) | Como comprovar cada entrega |
| 7 | [Evolução e distribuição](docs/07-runtime.md) | Como chegar a um jogo independente |
| 8 | [Integração com IA](docs/08-ia.md) | Como automatizar a autoria |
