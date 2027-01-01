# ADR 0002 — Mundo tipado e identidade durável

Proposta de 01/01/2027 · [Arquitetura técnica](../superpowers/specs/2027-01-01-arquitetura-tecnica-design.md) · [Base aprovada](../superpowers/specs/2027-01-01-engine-3d-ai-native-design.md)

## Contexto

Agentes e arquivos precisam de identidade estável. O ECS pode mover entidades e reciclar slots. Hierarquias afetam consultas, seleção e imagens.

## Alternativas

Shipyard facilita experimentar composição variável. Flecs integra relações com dependência de C. Um ECS próprio exige resolver armazenamento e segurança dos empréstimos antes da primeira cena.

## Decisão

Manter hecs privado e UUIDs persistentes. Guardar pai local e derivar índice de filhos. Validar grafo final, preservar TRS local no reparent e propagar matrizes iterativamente. Descritores convertem valores apenas nas fronteiras.

## Consequências

Consultas críticas permanecem tipadas. Trocas de arquétipo e manutenção de índices são custos explícitos. Testar reciclagem de slots, Undo e propagação com escala negativa.

## Critérios para reconsideração

Comparar hecs e Shipyard com as cargas da seção 20. Reabrir se o orçamento falhar ou alternativa reduzir o P95 do gargalo em pelo menos 20% sem perda funcional.
