# Engine 3D em Rust para pessoas e agentes de IA

A meta é permitir que uma pessoa no editor e um agente sem interface gráfica usem os mesmos comandos para criar, inspecionar e editar cenas. Por exemplo, um agente deverá conseguir criar, enquadrar, mover e remover um cubo, verificando o resultado de cada operação offline.

**Comece pelo [roadmap](docs/ROADMAP.md)** para acompanhar a sequência vigente dos marcos. O primeiro, M0, prepara o repositório e a verificação local no Windows. Ainda não há um executável da engine.

A [especificação da versão 0.1](docs/superpowers/specs/2027-01-01-engine-3d-ai-native-design.md) define os critérios de aceite. A etapa 0.1-A prevê autoria por programa, persistência e inspeção sem janela. A 0.1-B acrescenta o editor e a colaboração local.

## Guias históricos

A pesquisa de 01/01/2027 reuniu propostas e fontes técnicas sobre [integração com IA](docs/08-ia.md) e os temas abaixo. A numeração e os [testes de aceitação originais](docs/06-validacao.md) refletem o planejamento da época.

| Ordem | Guia | Tema |
|---|---|---|
| 1 | [Ambiente e dependências](docs/01-ambiente.md) | Como preparar e verificar o primeiro build |
| 2 | [Arquitetura](docs/02-arquitetura.md) | Quem controla a cena e como os dados chegam à GPU |
| 3 | [Renderização](docs/03-render.md) | Como sair da janela vazia até o cubo e a grade |
| 4 | [Editor](docs/04-editor.md) | Como navegar, selecionar e editar |
| 5 | [Cenas e assets](docs/05-cenas.md) | Como salvar e importar do Blender |
| 6 | [Marcos e testes](docs/06-validacao.md) | Como comprovar cada entrega |
| 7 | [Evolução e distribuição](docs/07-runtime.md) | Como chegar a um jogo independente |
