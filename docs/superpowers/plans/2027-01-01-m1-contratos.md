# M1 — Contratos e descoberta Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Descobrir e executar em memória sete consultas e duas transições de ciclo sem dispositivos.

**Architecture:** engine_core contém somente a máquina de estados. engine_contracts descreve dados v1. engine_authoring valida, executa e expõe catálogo único com visões separadas por efeito.

**Tech Stack:** Rust 2024, resolver 3, serde 1.0.230, serde_json 1.0.158 e schemars 1.2.3.

**Spec:** [API v1](../specs/2027-01-01-agentes-mcp-design.md), [M1](../../ROADMAP.md), [arquitetura](../specs/2027-01-01-arquitetura-tecnica-design.md).

## Global Constraints

Windows x64 MSVC, offline após fetch. Sem entidades, persistência, transporte, GPU ou SDK. Revisão de sessão volátil independente da futura revisão de projeto. Histórico de transições não é Undo. Perfis locais fornecidos pelo chamador confiável. Executar os passos em sequência, registrar vermelho pelo motivo indicado, verde e suíte completa em cada commit local. Para novos alvos, falhas de compilação por API ausente são evidência de contrato ausente, sem stubs.

## Review Focus

1. Comando repetido preserva fase e revisão (T1 e T3).
2. Nome duplicado não sobrescreve executor (T2).
3. Consulta indisponível não vaza no catálogo (T2 e T3).
4. Argumento extra ou versão inválida não produz evento (T3).
5. Compatibilidade de schemas e serialização de respostas (T2 e T4).

### Task 1: Ciclo explícito
**Files:** crates/engine_core/src/lib.rs e crates/engine_core/tests/lifecycle.rs.
**Interfaces:** Lifecycle::transition(Action) retorna Result de nova fase ou erro tipado.
- [ ] Testar sequência Ready → Running → Stopped e transições inválidas preservando a fase. Rodar cargo test -p engine_core --test lifecycle antes da API.
- [ ] Implementar só as duas transições. Repetir teste e cargo test --workspace. Commit feat(core).

### Task 2: Tipos e registro
**Files:** Cargo.toml, Cargo.lock, crates/engine_contracts/{Cargo.toml,src/lib.rs}, crates/engine_authoring/{Cargo.toml,src/lib.rs,tests/registry.rs}.
**Interfaces:** Registry::register(Operation), list e describe por perfil. Request com args, Response com resultado ou erro.
- [ ] Testar registro, duplicata, perfis, ordenação e schemas dos metadados com cargo test -p engine_authoring --test registry antes da implementação.
- [ ] Derivar schemas dos DTOs e usar tabela ordenada de operações compiladas. Confirmar testes e suíte inteira. Commit feat(contracts).

### Task 3: Leitura, execução e eventos
**Files:** crates/engine_authoring/src/lib.rs e tests/execution.rs na mesma crate.
**Interfaces:** Engine::query, execute e events. Validar envelope e argumentos antes de aplicar.
- [ ] Testar sete leituras sem mutação, serialização, conflitos, negação, repetição e lote de casos inválidos. cargo test -p engine_authoring --test execution deve falhar sem executor.
- [ ] Preparar a transição em cópia pequena, publicar revisão e evento juntos. Repetir teste e suíte. Commit feat(authoring).

### Task 4: Compatibilidade e uso
**Files:** crates/engine_authoring/tests/compatibility.rs, docs/contracts/m1.json, README.md e scripts/test-verify.ps1 se necessário.
**Interfaces:** snapshot público v1 conferido no cargo test normal.
- [ ] Comparar catálogo com artefato ausente, confirmar falha e publicar JSON gerado. Testar exemplos positivos e negativos e documentar regeneração.
- [ ] Verificar fmt, clippy, test, release, árvore e clone limpo. Commit test(contracts). Revisar paridade, segurança e escopo antes da integração local.
