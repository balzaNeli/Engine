# Arquitetura e fluxo de dados

> Este guia registra a proposta inicial. Para a versão 0.1, consulte o [design aprovado](superpowers/specs/2027-01-01-engine-3d-ai-native-design.md) e a [proposta de arquitetura técnica com diagramas e ADRs](superpowers/specs/2027-01-01-arquitetura-tecnica-design.md). O host é o único escritor. O editor mantém a interação local e consome a API de autoria.

Começar com três crates em M1 e adicionar engine_agent em M2. O [contrato da IA](08-ia.md) orienta o núcleo desde o primeiro marco.

| Pacote | Responsabilidade | Dependências internas |
|---|---|---|
| engine_core | Mundo, componentes, comandos, tempo e matemática | Nenhuma |
| engine_render | Dispositivo, recursos da GPU, câmera de desenho e passes | engine_core |
| engine_editor | Janela, entrada, painéis, seleção e histórico | Ambos |
| engine_agent | CLI, servidor MCP e conexão com a sessão | engine_core e render opcional |

O núcleo mantém o histórico e a seleção da sessão. O editor apenas exibe e manipula esses dados pelos comandos. Usar IDs estáveis desde M2, antes de persistir arquivos.

O futuro engine_player utiliza core e render. Manter widgets, câmera do editor e grade fora da cena do jogo. Um teste do core deve rodar sem abrir janela.

## Dados da primeira cena

Usar [hecs](https://docs.rs/hecs/latest/hecs/) para armazenar componentes e [glam](https://docs.rs/glam/latest/glam/) para os cálculos. O aplicativo decide a ordem dos sistemas.

- Name contém o rótulo visível. Nomes repetidos são permitidos.
- Transform contém posição Vec3, rotação Quat normalizada e escala Vec3. A identidade tem escala unitária.
- MeshRenderer referencia uma malha e um material por identificador. Vários cubos compartilham os mesmos buffers.
- A seleção guarda Option<Entity>. Verificar se a entidade existe antes de acessar componentes. IDs persistentes entram no [formato de cena](05-cenas.md).

## Ordem de um quadro

1. Coletar eventos de janela e entrada, preservando os que a interface consumiu.
2. Ler os componentes para desenhar os painéis. Acumular comandos como SetTransform sem alterar o mundo durante uma consulta.
3. Encerrar as consultas, aplicar comandos válidos e atualizar a câmera. Em Play, avançar a simulação antes de calcular as matrizes globais.
4. Extrair uma lista compacta de malha, material e matriz global. O renderizador recebe dados de desenho sem manter empréstimos do mundo.
5. Renderizar a cena, sobrepor a interface, apresentar e limpar os deltas de entrada.

Ao adicionar hierarquia, guardar o pai e calcular global = global_do_pai × local em ordem de pais para filhos. Rejeitar ciclos antes de modificar a árvore. Definir inicialmente que mudar de pai preserva a transformação local, portanto a posição global pode mudar.

## Falhas

Propagar erros de inicialização com contexto da etapa, backend e adaptador. Para um arquivo inválido, preservar o mundo aberto e exibir caminho e causa no console. Usar logs com nível ajustável e evitar repetir a mesma falha a cada quadro.
