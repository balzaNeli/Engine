# ADR 0001 — Pacotes por fronteira de dependência

Proposta de 01/01/2027 · [Arquitetura técnica](../superpowers/specs/2027-01-01-arquitetura-tecnica-design.md) · [Base aprovada](../superpowers/specs/2027-01-01-engine-3d-ai-native-design.md)

## Contexto

O editor é descartável, o host é único por projeto e o futuro player não pode herdar autoria. Os três pacotes do guia original misturam responsabilidades.

## Alternativas

Um pacote monolítico reduz configuração mas exige controlar isolamento por convenção. Uma biblioteca por responsabilidade aumenta conversões e estabiliza interfaces ainda voláteis.

## Decisão

Iniciar com contracts, core e authoring. Adicionar host e client em A2, draw e render em A3 e editor em B1. CLI e MCP são binários do cliente. Captura é binário de render. Dependências opcionais por alvo.

## Consequências

O teste da autoria roda em memória. Há mais manifestos e necessidade de verificar features isoladas. A CI deve rejeitar dependência gráfica no núcleo e SDK no cliente mínimo.

## Critérios para reconsideração

Separar alvo se o build mínimo incluir SDK, GUI ou autoria indevidos. Extrair módulo quando existir segundo consumidor independente ou requisito real de isolamento.
