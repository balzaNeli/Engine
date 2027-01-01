# ADR 0004 — Projeção de desenho autorizada e descartável

Proposta de 01/01/2027 · [Arquitetura técnica](../superpowers/specs/2027-01-01-arquitetura-tecnica-design.md) · [Base aprovada](../superpowers/specs/2027-01-01-engine-3d-ai-native-design.md)

## Contexto

O editor precisa navegar localmente e o agente precisa verificar imagens sem editor. Dados indiretos de hierarquia ou material também podem ser protegidos.

## Alternativas

Transmitir pixels continuamente consome banda. Compartilhar handles da GPU depende do backend. Consultar ECS diretamente impede o isolamento do renderer.

## Decisão

Usar draw sem dispositivo nem ECS. Extrair e filtrar no lado autoritativo, transferir snapshot e deltas versionados e renderizar no editor ou auxiliar headless. Converter mensagens na fronteira. Validar capacidade novamente na entrega.

## Consequências

Há caches duplicados e custo de conversão. Escopo revogado exige invalidar derivados. Testar perda de delta, reset de dispositivo, metadados da captura e omissão de dependências protegidas.

## Critérios para reconsideração

Medir bytes por atualização, memória de GPU, custo de partida e P95 de frame. Investigar compartilhamento ou worker persistente apenas se esses custos explicarem violação em A3 ou B1.
