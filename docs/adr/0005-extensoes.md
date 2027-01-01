# ADR 0005 — Registro estático com descoberta dinâmica

Proposta de 01/01/2027 · [Arquitetura técnica](../superpowers/specs/2027-01-01-arquitetura-tecnica-design.md) · [Base aprovada](../superpowers/specs/2027-01-01-engine-3d-ai-native-design.md)

## Contexto

A mesma operação precisa ser encontrada, executada e testada por clientes diferentes. O núcleo deve funcionar sem SDK de IA.

## Alternativas

Operações por widget duplicam regras. Componentes universais em JSON retiram garantias estáticas. DLLs ou scripts externos exigem compatibilidade, autorização e isolamento próprios.

## Decisão

Tipos Rust públicos definem schemas versionados. Provedores compilados registram IDs, propriedades, regras, efeitos e executores antes de servir. Filtrar a descoberta por capacidade e disponibilidade. Adaptadores traduzem o contrato.

## Consequências

Extensões exigem recompilação. Testar conflitos de nome, diferenças de schema, paridade de erros e impossibilidade de contornar invariantes com atualização genérica.

## Critérios para reconsideração

Avaliar carga externa somente quando houver necessidade de extensão sem rebuild e proposta verificável de isolamento, compatibilidade, revogação e recuperação.
