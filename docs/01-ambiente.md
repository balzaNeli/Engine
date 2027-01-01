# Ambiente de desenvolvimento

Em 01/01/2027, o terminal do projeto reconheceu Rust e Cargo 1.100.1, rustfmt e Clippy no alvo `stable-x86_64-pc-windows-msvc`. Um programa temporário compilou, vinculou e imprimiu `ok`. Falta testar o acesso às dependências e à GPU.

Em outra máquina, instalar [Rust via rustup](https://www.rust-lang.org/tools/install) e os [pré-requisitos MSVC](https://rust-lang.github.io/rustup/installation/windows-msvc.html), incluindo ferramentas de C++ e Windows SDK. Usar um driver com suporte ao backend escolhido. Blender e RenderDoc são opcionais.

## Inicialização proposta

> Sequência histórica. O [plano de M0](superpowers/plans/2027-01-01-m0-fundacao-do-repositorio.md) começa apenas com engine_core. Consulte o [roadmap](ROADMAP.md) antes de criar pacotes.

Na raiz, executar uma vez quando começar a implementação. Os comandos pressupõem que ainda não exista um Cargo.toml.

```powershell
cargo new --bin --vcs none crates/engine_editor
cargo new --lib --vcs none crates/engine_core
cargo new --lib --vcs none crates/engine_render
```

Criar o Cargo.toml da raiz com este conteúdo.

```toml
[workspace]
members = ["crates/engine_core", "crates/engine_render", "crates/engine_editor"]
resolver = "3"

[workspace.dependencies]
engine_core = { path = "crates/engine_core" }
engine_render = { path = "crates/engine_render" }
winit = "0.30.13"
wgpu = "30.0"
egui = "0.38.1"
egui-winit = "0.38.1"
egui-wgpu = "0.38.1"
```

Usar edição 2024 nos três pacotes. Cada pacote deve herdar explicitamente o que usa. Por exemplo, em `[dependencies]` do editor colocar `winit.workspace = true` e `engine_render.workspace = true`. No renderizador colocar `wgpu.workspace = true`. Adicionar egui e as duas integrações ao editor no marco M4. Centralizar também as versões de glam e hecs quando entrarem.

A [lista de dependências de egui-wgpu](https://docs.rs/crate/egui-wgpu/latest) consultada para 0.38.1 declara wgpu ^30.0 e winit opcional ^0.30.13. São faixas candidatas. Confirmar a resolução real antes de usar exemplos de outras versões.

```powershell
cargo check --workspace
cargo tree -d
cargo run -p engine_editor
```

Se aparecerem tipos incompatíveis com nomes iguais, procurar duas versões de wgpu, winit ou egui na árvore e alinhar as dependências diretas. Versionar Cargo.lock junto com os aplicativos e ignorar /target/. Usar `cargo fetch --locked` para preparar uma máquina com o lock existente.

Referências adicionais — [workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [resolver 3](https://doc.rust-lang.org/edition-guide/rust-2024/cargo-resolver.html), [integração de janela](https://docs.rs/egui-winit/0.38.1/egui_winit/).
