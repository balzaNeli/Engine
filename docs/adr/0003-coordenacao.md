# ADR 0003 — Um escritor e trabalhos limitados

Proposta de 01/01/2027 · [Arquitetura técnica](../superpowers/specs/2027-01-01-arquitetura-tecnica-design.md) · [Base aprovada](../superpowers/specs/2027-01-01-engine-3d-ai-native-design.md)

## Contexto

Comandos simultâneos, capturas e tarefas lentas competem por recursos. Uma resposta perdida não pode duplicar edições.

## Alternativas

Escritas concorrentes por componente exigem rastrear dependências de consultas. Executar toda tarefa na fila de commits expõe latência de GPU e captura ao editor.

## Decisão

Ordenar confirmação e revogação no host. Validar revisão global, autoridade e recibo antes de publicar. Executar tarefas longas com dados próprios, filas limitadas e cancelamento cooperativo. Retornar intenções de escrita pelo registro.

## Consequências

Há conflitos entre alterações independentes e custo serial de persistência. Clientes lentos recuperam a projeção por snapshot. Testar contenção com 1, 2, 4 e 8 agentes e falha após commit.

## Critérios para reconsideração

Reavaliar granularidade se conflitos independentes esgotarem o orçamento de tentativas em carga reproduzível. Adicionar workers só quando fila ou CPU for gargalo medido.
