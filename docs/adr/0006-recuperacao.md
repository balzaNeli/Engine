# ADR 0006 — Distinguir commit durável, salvamento e recuperação

Proposta de 01/01/2027 · [Arquitetura técnica](../superpowers/specs/2027-01-01-arquitetura-tecnica-design.md) · [Base aprovada](../superpowers/specs/2027-01-01-engine-3d-ai-native-design.md)

## Contexto

Clientes podem desaparecer antes da resposta. O projeto deve permanecer legível no Git. O histórico pode expirar antes da auditoria ou dos recibos.

## Alternativas

Autosave deixa uma janela de perda. Banco principal dificulta diffs. Um arquivo por cena exige publicação coordenada. Journal próprio transfere a responsabilidade de recuperação ao projeto.

## Decisão

Salvar manifesto e cenas em project.json por substituição com backup e intenção durável contendo hashes das bases. Manter journal local com delta, recibo e revisão atômicos. Retenções distintas para inversas, auditoria e recibos. Comparar SQLite WAL FULL e redb com durabilidade imediata antes de escolher.

## Consequências

Na abertura, reconciliar intenção com o hash encontrado. Divergência interrompe replay e preserva cópias. Compactar somente após validar e publicar snapshot recuperável. Testar disco cheio, corrupção e interrupção em cada fase.

## Critérios para reconsideração

Eliminar backend que perca ou duplique transações confirmadas. Comparar P95 e P99 duráveis, recuperação, amplificação de escrita e memória. Reabrir particionamento se tamanho ou conflitos de Git forem gargalos demonstrados.
