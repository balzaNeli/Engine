# Histórico de mudanças

Este histórico segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o [Versionamento Semântico](https://semver.org/lang/pt-BR/). A versão `0.1.0` identifica o workspace em desenvolvimento. Ainda não há lançamentos registrados.

## [Não lançado]

### Adicionado

- Autoria de cenas em memória com UUIDs, hierarquias, transformações locais e globais e cálculo de limites para cubos e planos.
- Prévia e aplicação atômica de lotes com controle de revisão, recibos em memória, Undo e Redo.
- Consulta paginada de entidades e teste offline que move três cubos e desfaz a transação.
- Sessões em memória com perfis de leitura e controle, eventos e histórico de transições.
- Descoberta de operações com exemplos e schemas de entrada e saída nos catálogos [M1](docs/contracts/m1.json) e [M2](docs/contracts/m2.json).
- Workspace Rust e verificação automatizada no Windows.
- Licença Apache-2.0 e orientações para contribuição, convivência e relatos privados de segurança.

### Corrigido

- Os schemas de contratos agora rejeitam descritores incompletos e respostas ambíguas.
