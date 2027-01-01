# Engine 3D em Rust para agentes de IA

**Comece pela [integração com IA](08-ia.md).** A IA e o usuário controlam a mesma engine. Cada recurso deve ter comandos consultáveis, resultados verificáveis e testes. A primeira demonstração deve permitir que um agente crie, enquadre, edite e remova um cubo sem clicar na interface.

O primeiro objetivo é abrir um editor nativo no Windows, selecionar um cubo e mudar sua posição pelo Inspector enquanto a câmera navega pela cena. A versão 0.1 será considerada pronta quando esse fluxo passar nos [testes de aceitação](06-validacao.md).

A pasta do projeto estava vazia antes desta pesquisa. Estes documentos descrevem o projeto proposto. Ainda não existe um executável da engine.

| Ordem | Guia | Decisão principal |
|---|---|---|
| 1 | [Ambiente e dependências](01-ambiente.md) | Como preparar e verificar o primeiro build |
| 2 | [Arquitetura](02-arquitetura.md) | Quem controla a cena e como os dados chegam à GPU |
| 3 | [Renderização](03-render.md) | Como sair da janela vazia até o cubo e a grade |
| 4 | [Editor](04-editor.md) | Como navegar, selecionar e editar |
| 5 | [Cenas e assets](05-cenas.md) | Como salvar e importar do Blender |
| 6 | [Marcos e testes](06-validacao.md) | Como comprovar cada entrega |
| 7 | [Evolução e distribuição](07-runtime.md) | Como chegar a um jogo independente |

Em M1, validar a descoberta de comandos sem interface e testar o driver com uma janela simples. Em M2, conectar o primeiro cliente MCP antes de desenvolver os painéis.

Pesquisa de 01/01/2027. Os links em cada guia apontam para as fontes técnicas. Controles, formatos internos, nomes e metas são propostas para este projeto.
