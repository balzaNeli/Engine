# Roteiro e critérios de entrega

> A tabela M1–M7 abaixo é histórica. Para novos planos, use o [roadmap M0–M18 e a tabela de correspondência](ROADMAP.md). Os critérios cumulativos A1, A2, A3 e B1 permanecem vigentes.

Cada marco depende dos anteriores. Tratar os itens como pendentes até existirem testes ou uma demonstração reproduzível.

| Marco | Entrega | Teste para avançar |
|---|---|---|
| M1 | Workspace, registro de comandos e janela | engine.describe funciona sem janela. A janela limpa a tela, minimiza, restaura e fecha sem erro |
| M2 | Mundo e ponte MCP local | Cliente lista ferramentas, cria cubo, consulta, desfaz e refaz. Repetir request_id não duplica o cubo |
| M3 | Pipeline 3D, câmera, grade e captura | A IA enquadra o cubo. A captura mostra faces com profundidade e corresponde à revisão solicitada |
| M4 | Editor 0.1 | Editar pelo Inspector e ler pelo agente, depois fazer o inverso. Uma edição concorrente gera conflito sem perda de dados |
| M5 | Persistência e GLB | Reabrir cena preserva IDs, materiais e poses. Arquivo inválido deixa a cena anterior intacta |
| M6 | Play, física e scripts | O agente avança 120 ticks e verifica o repouso de uma caixa. Stop restaura a edição |
| M7 | Áudio, animação, iluminação e player | Executável independente abre uma cena com recursos empacotados e sem editor ou servidor de IA |

## Verificações automatizadas

Depois de criar o workspace e gerar Cargo.lock, rodar na raiz e repetir na integração contínua.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

Manter testes de lógica independentes do driver. Rodar testes gráficos em máquina com adaptador identificado. Registrar explicitamente se a etapa gráfica foi pulada.

### Cenário de regressão da IA

- Iniciar projeto temporário sem modelo conectado e usar um cliente MCP de teste.
- Solicitar o [exemplo da plataforma](08-ia.md) com a revisão real. Conferir limites com tolerância de 0,0001 m.
- Enviar um lote que move a plataforma e depois altera uma entidade inexistente. Confirmar que posição e revisão ficaram intactas.
- Tentar gravar fora do projeto, modificar com revisão antiga e executar build em sessão de leitura. Cada falha deve ter código específico.
- Desfazer a criação e comparar a cena com a inicial, desconsiderando a revisão. Repetir com editor conectado.

## Desempenho

Meta exploratória de 60 FPS em 1080p equivale a 16,67 ms por quadro. Medir em release, registrar CPU, GPU, backend, driver, VSync e resolução real do painel. Aquecer por 10 s e medir 60 s com 1, 100 e 1.000 cubos usando a mesma câmera. Comparar sem agente, com consultas e com captura periódica. Relatar mediana e percentil 95 do tempo de quadro, memória, chamadas de desenho e latência dos comandos. Nenhum desses números foi medido ainda.
