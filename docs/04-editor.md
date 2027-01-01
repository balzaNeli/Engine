# Editor e interação com agentes

O editor é um cliente da [API de comandos](08-ia.md). Os painéis leem o estado atual e enviam as mesmas operações que a IA. A IA pode trabalhar com o editor fechado em tarefas que dispensam GPU ou janela.

| Área | Interação | Operação equivalente |
|---|---|---|
| Hierarquia | Listar, criar, selecionar e excluir | scene.list, entity.create, selection.set, entity.delete |
| Inspector | Alterar componente | component.set |
| Viewport | Enquadrar e fotografar | camera.frame, viewport.capture |
| Histórico | Desfazer e refazer | history.undo, history.redo |
| Console | Filtrar erros por operação | logs.read |
| Painel de IA | Revisar alterações e interromper tarefa | changes.preview, job.cancel |

## Navegação

Botão direito pressionado na viewport controla a visão. WASD move, Q/E desce e sobe, Shift acelera e F enquadra a seleção. Usar delta de tempo para movimento contínuo e delta bruto para rotação do mouse. Limitar a inclinação a ±89°. Soltar a captura ao perder foco. Ao digitar no Inspector, atalhos de jogo ficam inativos.

Para seleção com clique, converter o ponteiro para coordenadas relativas ao painel, inverter Y e aplicar a inversa da matriz projeção × visão nos pontos de profundidade 0 e 1. Intersectar o raio com as caixas locais e escolher o acerto mais próximo no espaço global.

## Edição simultânea

Mostrar posição em metros, rotação em graus e escala por eixo. Manter quaternion internamente. Rejeitar números não finitos e escala nula. Durante um arraste, manter uma prévia local e emitir um único comando ao soltar. Escape descarta a prévia.

Se a IA alterar a mesma cena durante o arraste, comparar a revisão inicial com a atual e mostrar os valores em conflito antes de reaplicar. Exibir no histórico autor, alvo, campos anteriores e novos. O painel da IA deve permitir inspecionar as chamadas mesmo quando o agente estiver conectado por outro programa.
