# Engine 3D em Rust para pessoas e agentes de IA

A meta é permitir que uma pessoa no editor e um agente sem interface gráfica usem os mesmos comandos para criar, inspecionar e editar cenas. Por exemplo, um agente deverá conseguir criar, enquadrar, mover e remover um cubo, verificando o resultado de cada operação offline.

**Comece pelo [roadmap](docs/ROADMAP.md)** para acompanhar a sequência vigente dos marcos. O primeiro, M0, prepara o repositório e a verificação local no Windows. Ainda não há um executável da engine.

A [especificação da versão 0.1](docs/superpowers/specs/2027-01-01-engine-3d-ai-native-design.md) define os critérios de aceite. A etapa 0.1-A prevê autoria por programa, persistência e inspeção sem janela. A 0.1-B acrescenta o editor e a colaboração local.

## M1 — sessão em memória

O [catálogo v1](docs/contracts/m1.json) descreve os envelopes e os schemas de argumentos e resultados. [Exemplos executáveis](crates/engine_authoring/tests/execution.rs) usam apenas as bibliotecas locais. Não há servidor, ECS, janela ou GPU.

- `engine_core` controla as fases ready → running → stopped. Para reiniciar, crie outra instância.
- `engine_contracts` define Request, Response, erros e descritores. `engine_authoring` oferece Engine e um registro ordenado. O integrador confiável escolhe Access::Read ou Access::Control ao criar a instância. Esse filtro local não autentica processos.
- `Engine::query` aceita engine.version, engine.describe, engine.status, engine.capabilities, commands.list, commands.describe e history.list. Use args vazio, exceto em commands.describe, que recebe name. As consultas continuam disponíveis após encerramento.
- `Engine::execute` aceita engine.start e engine.stop no perfil de controle. A revisão começa em zero e avança uma vez por transição aceita. O ID de pedido correlaciona a resposta, sem deduplicação durável. history.list e Engine::events mostram as mesmas transições locais, sem histórico de projeto ou Undo.

Exemplo de entrada Rust desserializável como Request para iniciar uma instância pronta.

```json
{"api_version":1,"operation":"engine.start","version":1,"args":{},"request_id":"inicio-1","expected_revision":0}
```

Resultado esperado em caso de sucesso.

```json
{"ok":true,"revision":1,"request_id":"inicio-1","result":{"phase":"running"}}
```

Em falha, examine error.code, error.path e error.message. A revisão e os eventos permanecem intactos. Para publicar uma revisão deliberada de schemas, execute `cargo test --locked -p engine_authoring --test compatibility -- --ignored publish_schema`, revise o diff e rode a suíte normal. Uma quebra de contrato requer nova versão.

## Desenvolvimento no Windows

Use Windows x64, Git, Windows PowerShell 5.1, as ferramentas de build MSVC x64 com o Windows SDK e a toolchain Rust estável `x86_64-pc-windows-msvc` com Cargo, rustfmt e Clippy no `PATH`. Rust e Cargo 1.100.1 são a referência usada no M0. O repositório não fixa uma versão de toolchain nem estabelece uma versão mínima do Rust.

Em um ambiente novo, prepare o cache uma vez com `cargo fetch --locked`. Depois execute na raiz estes comandos durante o desenvolvimento.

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

O núcleo permanece sem dependências externas. As outras duas bibliotecas usam o cache de pacotes para a verificação offline. O [guia de desenvolvimento](docs/desenvolvimento.md) descreve os critérios de qualidade do projeto.

## Guias históricos

O texto a seguir registra as propostas iniciais de 01/01/2027. Consulte o roadmap para os marcos vigentes.

**Comece pela [integração com IA](docs/08-ia.md).** A IA e o usuário controlam a mesma engine. Cada recurso deve ter comandos consultáveis, resultados verificáveis e testes. A primeira demonstração deve permitir que um agente crie, enquadre, edite e remova um cubo sem clicar na interface.

O primeiro objetivo é abrir um editor nativo no Windows, selecionar um cubo e mudar sua posição pelo Inspector enquanto a câmera navega pela cena. A versão 0.1 será considerada pronta quando esse fluxo passar nos [testes de aceitação](docs/06-validacao.md).

A pasta do projeto estava vazia antes desta pesquisa. Estes documentos descrevem o projeto proposto. Ainda não existe um executável da engine.

| Ordem | Guia | Decisão principal |
|---|---|---|
| 1 | [Ambiente e dependências](docs/01-ambiente.md) | Como preparar e verificar o primeiro build |
| 2 | [Arquitetura](docs/02-arquitetura.md) | Quem controla a cena e como os dados chegam à GPU |
| 3 | [Renderização](docs/03-render.md) | Como sair da janela vazia até o cubo e a grade |
| 4 | [Editor](docs/04-editor.md) | Como navegar, selecionar e editar |
| 5 | [Cenas e assets](docs/05-cenas.md) | Como salvar e importar do Blender |
| 6 | [Marcos e testes](docs/06-validacao.md) | Como comprovar cada entrega |
| 7 | [Evolução e distribuição](docs/07-runtime.md) | Como chegar a um jogo independente |

Em M1, validar a descoberta de comandos sem interface e testar o driver com uma janela simples. Em M2, conectar o primeiro cliente MCP antes de desenvolver os painéis.

Pesquisa de 01/01/2027. Os links em cada guia apontam para as fontes técnicas. Controles, formatos internos, nomes e metas são propostas para este projeto.
