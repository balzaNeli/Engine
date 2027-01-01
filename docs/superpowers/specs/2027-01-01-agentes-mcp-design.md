# Agentes de desenvolvimento de jogos — API de autoria, MCP e verificação

Proposta de 01/01/2027 para revisão. Complementa a [constituição](../../../AGENTS.md), o [design 0.1](2027-01-01-engine-3d-ai-native-design.md), a [arquitetura técnica](2027-01-01-arquitetura-tecnica-design.md) e o [guia inicial de IA](../../08-ia.md). As decisões abaixo são de design. Exemplos, identificadores, medições ilustrativas e limites propostos não são resultados de execução.

**Objetivo.** Um cliente com autoridade suficiente consegue descobrir, modificar, executar, medir e corrigir um jogo sem dirigir o mouse, ler memória privada ou depender de um fornecedor de IA. A engine prova o efeito de cada operação com estado observado, artefatos ou diagnósticos. O agente escolhe a intenção. O host valida e exerce a autoridade. O jogo exportado funciona sem nenhum dos dois.

**Escopo.** A1 define contratos e autoria em memória. A2 acrescenta host, CLI e MCP locais, com criação, salvamento atômico de project.json, abertura real e recuperação pelo journal. O aceite A2 exige reabrir uma revisão salva sem journal em cópia limpa e recuperar no original uma revisão posterior ainda não salva após reinício. A3 completa o ciclo de autoria persistente com inspeção virtual e captura. B1 comprova paridade com o editor. Os perfis futuros Conteúdo, Play e Entrega são independentes, sem datas ou compromisso de inclusão na 0.1. Operações futuras ficam ausentes do registro em produção até implementação, autorização e testes. Os [ADRs de fronteiras](../../adr/0001-fronteiras.md), [mundo](../../adr/0002-mundo.md), [coordenação](../../adr/0003-coordenacao.md), [projeção](../../adr/0004-projecao.md), [extensões](../../adr/0005-extensoes.md) e [recuperação](../../adr/0006-recuperacao.md) continuam válidos.

## 1. Pesquisa oficial e decisões de integração

Fontes consultadas em 01/01/2027. A revisão [estável do MCP](https://modelcontextprotocol.io/specification/2026-07-28) é 2026-07-28. A referência 2025-06-18 do guia inicial é histórica. Fixar testes por data de protocolo, sem seguir automaticamente a URL latest.

| Opções examinadas | Recomendação e custo |
|---|---|
| [SDK oficial Rust](https://github.com/modelcontextprotocol/rust-sdk), [rust-mcp-sdk 2.4.0](https://docs.rs/rust-mcp-sdk/latest/rust_mcp_sdk/) comunitário ou JSON-RPC próprio | Priorizar [rmcp 3.17.1](https://docs.rs/rmcp/3.17.1/rmcp/), listado como Rust Tier 1 no [catálogo oficial](https://modelcontextprotocol.io/docs/sdk). O [tipo de versão](https://docs.rs/rmcp/latest/rmcp/model/struct.ProtocolVersion.html) contempla as duas revisões alvo. A alternativa comunitária oferece outra superfície de handlers e transporte, exigindo a mesma bateria de conformidade. Implementar o protocolo manualmente transfere compatibilidade e manutenção para a equipe. |
| stdio ou Streamable HTTP | [stdio](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio) local por cliente, sem porta aberta. HTTP só se um requisito remoto justificar autenticação e operação adicionais. O IPC interno independe dessa opção. |
| Uma ferramenta por campo, executor universal ou famílias tipadas | Famílias tipadas e descoberta sob demanda. Reduzir ferramentas carregadas no modelo sem esconder escrita, execução ou publicação dentro de uma chamada genérica. Exige catálogo e roteamento gerados e testados. |
| Estado em MCP ou no host | O host mantém identidade, projeto, autorização, revisões e tarefas. O adaptador mantém apenas vínculo local, traduções e correlação transitória. Substituir o processo MCP não reinicia o projeto. |
| Push obrigatório ou consulta incremental | Consulta por cursor é o caminho mínimo universal. Assinaturas opcionais reduzem latência, mas exigem cancelamento, controle de fluxo e recuperação de lacunas. |

Antes de fixar SDK e runtime assíncrono, verificar build em Windows MSVC com Rust 2024, dependências mínimas, licença, recursos stdio, schemas próprios, cancelamento e ambos os perfis com cliente independente. Validar que CLI, core e renderer continuam sem SDK. Não usar macros que criem uma segunda fonte de schemas. Se o SDK falhar, comparar a alternativa nas mesmas fixtures e registrar o desvio. Nenhuma instalação faz parte deste design.

## 2. Arquitetura e propriedade do estado

```mermaid
flowchart LR
  A[Agente externo ou cliente de teste] -->|stdio| M[engine_agent MCP]
  T[Automação local] --> J[engine_cli JSON]
  E[Editor] --> C[engine_client]
  J --> C
  M --> C
  C -->|IPC autenticado| H[engine_host]
  H --> P[Política e catálogo autorizado]
  P --> Q[Consultas e eventos]
  P --> X[Executor de autoria]
  X --> W[Mundo nativo]
  X --> D[Journal e recibos]
  Q --> W
  P --> F[Coordenador de tarefas]
  F --> V[Captura headless]
  F --> R[Play e build futuros isolados]
  W --> S[Extração autorizada]
  S --> V
  S --> E
```

Setas representam fluxo lógico. A entrega ao editor passa pelo host e cliente. Trabalhadores recebem snapshots filtrados, não referências ao mundo. O diagrama de dependências físicas permanece na arquitetura técnica. As 16 camadas são responsabilidades internas, sem novas crates obrigatórias.

| Camada | Dono e contrato | Invariante e prova mínima |
|---|---|---|
| 1. Engine Command API | contracts define pedidos, respostas, IDs e erros. authoring despacha intenções tipadas. | Funciona em memória sem MCP. Mesmo pedido autorizado produz mesmo efeito em todas as interfaces. |
| 2. Command Registry | authoring associa nome, versão, efeitos e executor. | Rejeitar duplicatas ou metadados incompletos antes de servir. Nenhum botão altera estado por fora. |
| 3. Query API | authoring lê projeção filtrada da última revisão publicada. | Sem mutação. Cursor vinculado à consulta e revisão. Rejeitar mistura de páginas inconsistentes. |
| 4. Reflection System | Adaptadores expõem componentes, propriedades, unidades, valores padrão, limites, leitura e escrita. | IDs públicos estáveis independem de hecs. Operação parcial preserva dados omitidos. |
| 5. Schema Registry | contracts publica entrada, saída e erros derivados dos tipos Rust. | JSON Schema 2020-12 autocontido, IDs imutáveis por versão, referências locais limitadas, sem downloads. |
| 6. Transaction Manager | authoring prepara diferenças e inversas. Host serializa commits duráveis. | Uma revisão por lote alterado, zero alteração parcial, recibo persistente. |
| 7. History Manager | authoring mantém topo, barreiras, autor, inversas e retenção. | Undo/Redo são novas transações, sem reutilizar revisões. |
| 8. Event Stream | Host mantém sequência, deltas e assinaturas privadas limitadas. | Eventos confirmados, sem entrega única presumida. Lacuna força ressincronização. |
| 9. MCP Server | Binário engine_agent traduz ferramentas, recursos e erros. | Não interpreta permissões nem executa lógica de domínio. Fecha associação ao sair. |
| 10. JSON CLI | Binário engine_cli consome o mesmo envelope sem JSON-RPC. | Saída previsível para CI, sem texto decorativo ou modelo. |
| 11. Headless Runtime | Host lógico, contexto virtual e auxiliar gráfico sob demanda. Play futuro usa mundo separado. | Sem GPU, autoria e testes lógicos continuam. Encerrar o editor não encerra tarefas destacadas. |
| 12. Visual Feedback System | Render produz evidências imutáveis a partir da projeção. | Cada captura identifica revisão, câmera, configuração e origem. Validar escopo novamente na entrega. |
| 13. Diagnostics API | Host correlaciona pedido, transação, job, tick e quadro. | Logs, métricas e auditoria separados, paginados e sanitizados. |
| 14. Automated Testing API | Coordenador executa verificações registradas, sem aceitar comandos de terminal. | Fixture isolada, semente e esperado explícitos. Distinguir sucesso, falha, erro e etapa pulada. |
| 15. Capability Registry | Host combina operações registradas, recursos presentes, perfil de execução e direitos. | Uma GPU disponível não confere acesso. Mudanças de ambiente ou concessão invalidam descoberta. |
| 16. Permission System | Host resolve principal e concessões vigentes por projeto e recurso. | Negação por padrão, inclusive dependências indiretas, repetição de recibo e captura concluída. |

Separar capacidade de protocolo MCP, disponibilidade do subsistema e autoridade de uso. O catálogo efetivo é a interseção das três condições pertinentes ao canal. A falta de uma extensão opcional de transporte não elimina uma capacidade se existir forma equivalente de consultá-la.

## 3. Contrato público v1

Tipos Rust dedicados são a fonte de verdade. Nomes externos usam domínio e verbo, versão inteira explícita. A API aceita operações tipadas de leitura, interação, autoria, administração e tarefa. Cada descritor declara efeitos, pré-condições, limites, reversibilidade, erros, exemplos, custo aproximado, dependências e método de verificação. Um ID desconhecido nunca resolve dinamicamente para um símbolo ou caminho de código.

### Envelope e respostas

| Campo | Regra |
|---|---|
| api_version, operation, version, args | Obrigatórios. Versões inteiras positivas. args é objeto fechado conforme o schema específico. |
| project_id | UUID obrigatório após criar ou abrir vínculo local. project.create recebe destino relativo a uma raiz concedida e gera UUID. Repetição de criação usa recibo do escopo local de bootstrap. |
| context_id | Handle opaco emitido pelo host para seleção, câmera ou viewport. Nunca substitui scene_id em escrita persistente. |
| request_id | Chave opaca criada pelo cliente, obrigatória para operações com efeitos, inclusive admissão de job. Distinta do ID JSON-RPC, da sessão, da transação e do trace. |
| window_id | Janela de deduplicação emitida pelo host e consultável pelo principal. Obrigatória para efeitos duráveis e admissão de jobs. |
| expected_revision | Obrigatória para mutação persistente, histórico, salvamento direcionado e preview. Revisões são inteiros seguros em JSON no contrato v1. Rejeitar overflow, nunca arredondar. |
| ok, revision, request_id, result ou error | União discriminada por ok. Ecoar ID se enviado. Omitir revisão se inexistente ou não autorizada. Resultado de escrita inclui mudança efetiva, IDs, revisão e recibo. |
| Principal e concessões | Derivados do vínculo autenticado fora de args. Rejeitar campos de autoria ou autoridade injetados pelo cliente. |

Para vínculo inicial o launcher local autoriza raiz e projeto, sem aceitar credenciais em argumentos enviados pelo modelo. A sessão de autoria é independente da conexão de transporte. Contextos privados expiram ao desconectar. Uma CLI em processo único pode abrir nova sessão para cada pedido persistente. Para sequências dependentes de contexto usar modo contínuo. Não confiar no diretório de trabalho como prova de autorização.

**Exemplo de consulta espacial** em metros, AABB global fechada, interseção inclusive nas faces, componentes em conjunção. Ordenação estável por UUID. Entradas numéricas finitas e mínimos menores ou iguais aos máximos. Entidades sem geometria exigem modo explícito por origem.

```json
{
  "api_version": 1,
  "operation": "scene.query",
  "version": 1,
  "project_id": "50000000-0000-4000-8000-000000000001",
  "args": {
    "scene_id": "50000000-0000-4000-8000-000000000002",
    "components_all": ["engine.transform", "engine.mesh_renderer"],
    "region": {"mode": "bounds_intersect", "min": [-4, -1, -4], "max": [4, 3, 4]},
    "fields": ["id", "name", "world_bounds"],
    "detail": "summary",
    "limit": 20
  }
}
```

**Exemplo de lote atômico.** commands contém intenções com operação, versão e argumentos. O projeto e a cena são herdados do envelope e do lote. Referências a IDs recém-criados são válidas na mesma transação. Um contrato de escrita individual é normalizado para lote unitário. Nenhum lote aninhado ou efeito externo.

```json
{
  "api_version": 1,
  "operation": "changes.apply",
  "version": 1,
  "project_id": "50000000-0000-4000-8000-000000000001",
  "request_id": "platform-42",
  "window_id": "w7",
  "expected_revision": 7,
  "args": {
    "scene_id": "50000000-0000-4000-8000-000000000002",
    "commands": [
      {"operation": "entity.create", "version": 1, "args": {
        "id": "50000000-0000-4000-8000-000000000003",
        "name": "Plataforma",
        "components": {"engine.transform": {"position": [0, -0.1, 0], "rotation": [0, 0, 0, 1], "scale": [6, 0.2, 4]}}
      }},
      {"operation": "component.add", "version": 1, "args": {
        "entity_id": "50000000-0000-4000-8000-000000000003",
        "component": "engine.mesh_renderer",
        "value": {"mesh": "builtin:cube", "material": "builtin:default"}
      }}
    ]
  }
}
```

```json
{
  "ok": true,
  "request_id": "platform-42",
  "revision": 8,
  "result": {
    "changed": true,
    "transaction_id": "tx8",
    "created": ["50000000-0000-4000-8000-000000000003"],
    "reversibility": "reversible",
    "receipt": "receipt-42"
  }
}
```

Verificação independente por entity.get com world_bounds calculado. Para o cubo unitário centrado, limites esperados de [-3, -0.2, -2] a [3, 0, 2] com tolerância de 0,0001 m. MeshRenderer sozinho não cria colisão. changes.preview consome os mesmos argumentos de lote e revisão, devolve impacto, diferenças autorizadas e avisos, sem alocar identidades definitivas, gravar recibo de escrita ou reservar revisão.

## 4. Adaptadores MCP e CLI

### MCP em stdio

O cliente lança um processo por vínculo local. Mensagens JSON-RPC em UTF-8, uma linha por mensagem, sem logs em stdout. Encerrar entrada cancela esperas e libera recursos transitórios. Uma transação já confirmada continua válida. Não anunciar prompts, sampling, elicitation, tarefas de protocolo ou assinaturas sem implementá-los. O host nunca pede a um modelo que decida uma permissão.

- **Perfil atual 2026-07-28.** Implementar server/discover e aceitar diretamente pedidos modernos válidos, sem exigir initialize. Em cada pedido exigir versão e capacidades do cliente em params._meta. clientInfo é opcional e descritivo. Ausência de metadados obrigatórios resulta em -32602. Versão incompatível usa o erro de versão e lista suportada previstos pelo protocolo. [Campos comuns](https://modelcontextprotocol.io/specification/2026-07-28/basic) e [compatibilidade](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning).
- **Compatibilidade 2025-11-25.** Se o cliente iniciar com initialize, tratar processo stdio conforme [ciclo legado](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle), negociar a data, aguardar notifications/initialized e usar envelopes compatíveis. Não misturar semânticas nem fazer downgrade por erro de permissão. Datas anteriores não fazem parte da matriz garantida.
- **Catálogo e cache.** tools/list em ordem determinística e paginada. Resultados modernos de descoberta, listagens e recursos que exigem cacheScope e ttlMs recebem escopo private e ttlMs igual a zero para conteúdo personalizado. Nenhum cache autoriza acesso. [Mudanças oficiais](https://modelcontextprotocol.io/specification/2026-07-28/changelog).
- **Dados.** tools/call devolve structuredContent conforme outputSchema e content textual JSON compacto equivalente para compatibilidade. Objetos em ambos os perfis. Recursos por URI opaca, leitura via resources/read, conteúdo binário em blob quando suportado. Clientes sem suporte a recursos podem solicitar páginas limitadas por artifact.read. Imagem inline somente mediante pedido e orçamento. [Ferramentas](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) e [recursos](https://modelcontextprotocol.io/specification/2026-07-28/server/resources).
- **Cancelamento.** [notifications/cancelled no stdio](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports) abandona a chamada em trânsito. Cancelar job persistente exige job.cancel autorizado. Não confundir encerramento da espera com rollback. Em versões futuras mapear [assinaturas](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/subscriptions) após testes. A consulta events.read continua obrigatória.

**Exemplo MCP moderno**, já associado ao projeto local. O adaptador injeta o vínculo verificado, resolve a versão v1 publicada e normaliza para a API. A apresentação multilinha é apenas documental.

```json
{
  "jsonrpc": "2.0",
  "id": 91,
  "method": "tools/call",
  "params": {
    "_meta": {
      "io.modelcontextprotocol/protocolVersion": "2026-07-28",
      "io.modelcontextprotocol/clientCapabilities": {},
      "io.modelcontextprotocol/clientInfo": {"name": "cliente-de-teste", "version": "1.0.0"}
    },
    "name": "scene.summary",
    "arguments": {"scene_id": "50000000-0000-4000-8000-000000000002"}
  }
}
```

```json
{
  "jsonrpc": "2.0",
  "id": 91,
  "result": {
    "isError": false,
    "structuredContent": {"ok":true,"revision":8,"result":{"entities":1}},
    "content": [{"type":"text","text":"{\"ok\":true,\"revision\":8,\"result\":{\"entities\":1}}"}]
  }
}
```

### CLI JSON

Uma invocação lê um envelope UTF-8 em stdin, grava uma resposta JSON em stdout e usa stderr para diagnóstico sanitizado. Modo contínuo NDJSON processa sequencialmente um pedido por linha, preserva sessão e contextos e responde por linha. Entradas inválidas recuperáveis não encerram o fluxo. No modo único, saídas 0 sucesso, 2 entrada inválida, 3 autorização, 4 conflito, 5 recurso indisponível, 6 falha de execução, 7 transporte ou resultado incerto. No modo contínuo o status por pedido é o envelope, o código final descreve o processo. Aceitar um job não comprova seu sucesso. O cliente de CI deve aguardar o estado terminal e examinar o veredito.

## 5. Catálogo planejado e descoberta progressiva

Um cliente começa por engine.describe, domain.list, operation.list e operation.describe. A resposta inicial contém versão, limites efetivos, perfis e referências ao catálogo. Por domínio, listar nomes, efeitos e custo. Só então carregar exemplos, erros e schemas de operações escolhidas. tools/list deve enumerar o conjunto completo exposto ao cliente por páginas, mesmo que o consumidor escolha carregar tudo. Não depender de mudanças de catálogo provocadas por chamadas anteriores. Um adaptador não controla sozinho o contexto que o cliente injeta no modelo.

Nome lógico e nome de ferramenta coincidem para operações diretas. Intenções transacionais aparecem no catálogo de comandos e, no MCP, são variantes discriminadas de changes.preview/apply, inclusive para um único comando. Não aceitar nomes livres, scripts embutidos ou permissão implícita do lote. Publicar somente variantes autorizadas, com schemas autocontidos. Quando o limite de schema for atingido, dividir por domínio e manter a superfície de lote misto com referências de intenção preparadas, tipadas, de uso privado, vinculadas à revisão e revalidadas no commit. O registro continua aceitando o lote lógico independentemente do transporte. Demais ferramentas são diretas, com args especializados. Formas expandidas incluem cada nome separado por vírgula no mesmo domínio.

| Perfil | Domínio e operações planejadas | Entrada essencial e prova de resultado |
|---|---|---|
| A1 | engine.describe, domain.list, operation.list, operation.describe, schema.get, error.describe | Perfil, filtro ou ID e versão → catálogo autorizado, documentação e limites |
| A1 | component.list_types, component.describe, component.list, component.get, component.validate | Entidade ou tipo → campos, unidades, leitura, edição e violações |
| A1 | entity.create, entity.delete, entity.reparent, component.add, component.update, component.replace, component.remove | Intenções de lote por UUID → diferenças, referências preservadas e revisão |
| A1 | changes.preview, changes.apply, history.read, history.preview, history.undo, history.redo | Lote ou topo esperado → recibo ou diferenças sem commit |
| A2 | project.create, project.open, project.inspect, project.save, project.close, scene.create, scene.load | Raiz concedida, identificação e revisão → manifesto, base salva, cena ativa do contexto. Criar cena é intenção no projeto |
| A2 | scene.list, scene.query, scene.summary, scene.diff, entity.get | Cena, volume, projeção ou revisão → páginas, contagens, alterações e limites |
| A2 | session.list, context.create, context.close, selection.get, selection.set, capability.list | Identidade autenticada e contexto → escopo efetivo, seleção e geração |
| A2 | permissions.grant, permissions.revoke, audit.read | Administrador, alvo, escopo e validade → decisão auditável e época de permissões |
| A2 | receipt.get, events.read, job.status, job.cancel, logs.read, metrics.read, diagnostics.get | Cursor ou correlação → avanço, falhas e resultado confirmado. engine.describe entrega a janela vigente de repetição após autenticação, inclusive no bootstrap local |
| Conteúdo | approval.request, approval.inspect, approval.decide | Ação, lote ou tarefa e resumo de impacto → decisão do supervisor, validade, vínculo ao conteúdo e trilha de auditoria |
| A3 | asset.inspect, material.create, material.set, camera.set, light.set | Primitivas, cor base, câmera persistente e parâmetros da luz direcional simples → propriedades e imagem. Criação e edição são intenções |
| A3 | viewport.list, camera.frame, camera.get_pose, camera.set_pose, render.info, viewport.capture, artifact.read | Contexto e pose temporários, revisão e perfil → PNG, evidência e dispositivo |
| A3/B1 | test.list, test.run, test.result | Verificações internas registradas de cena e regressão → relatório, sem execução de código do projeto |
| Conteúdo | mesh.generate, asset.import, asset.reimport, shader.write, shader.validate, material.bind | Receita parametrizada, fonte autorizada, hash e limites → vértices, triângulos, bounds, reflexão e diagnósticos de compilação |
| Conteúdo | light.create, light.configure, ui.create, ui.layout, ui.inspect | Propriedades de luz e árvore da UI do jogo → layout calculado, vínculos, captura |
| Conteúdo | script.create, script.validate, code.read, code.patch, code.diff | Caminho relativo, hash da base e alteração limitada → diff, diagnóstico e novo hash. Escrita não autoriza execução |
| Play | physics.configure, collider.add, physics.raycast, collision.list, animation.play, animation.seek, animation.inspect | Corpos, canais, tempo e tick → contatos, poses e eventos |
| Play | play.start, play.pause, simulation.step, input.inject, play.stop | Snapshot, semente, ações e ticks → run_id, relógio e estado de execução |
| Play | capture.series, visibility.query, render.stats, visual.compare, checkpoint.create, checkpoint.restore | Vistas, passes, tolerâncias e ponto de restauração → artefatos e diferenças ou novo commit |
| Entrega | test.run para suítes do projeto, build.run, package.create, package.verify, publish.request | Alvo, snapshot, perfil e manifesto → resultados isolados, hashes, pacote e autorização específica de publicação |

Perfis indicam disponibilidade inicial proposta. A1 usa a biblioteca, sem servidor. A2 pode inspecionar o estado lógico das cenas. Em A3 a luz simples é configuração versionada da cena. Luzes arbitrárias ficam no perfil Conteúdo. Interfaces do editor pertencem à autoria, enquanto ui.* descreve interfaces do jogo. Toda ação pública de desenvolvimento futura, inclusive depuração, deve entrar no registro e cumprir a mesma matriz de evidências.

### Leituras e custo de contexto

1. scene.summary retorna revisão, contagens autorizadas por tipo, limites agregados e avisos. scene.list pagina cenas. scene.query sem filtros percorre toda a cena autorizada com cursor até next_cursor nulo. Para inspecionar todos os dados, pedir detail full e seguir referências de recursos paginadas.
2. Projetar apenas campos solicitados. Níveis ids, summary e full. Filtros por componentes, ancestral, conjunto de IDs, AABB ou raio. Em 0.1 usar varredura tipada e limites derivados. Índice espacial somente após medir. Coordenadas globais exigem permissão para toda a cadeia.
3. Ordenar por UUID, vincular cursor opaco a projeto, principal, autorização, revisão, ordenação, filtros e campos. Se a cena mudar, retornar STALE_CURSOR e nova revisão. Não misturar páginas. Sob contenção, usar checkpoint de leitura autorizado quando o perfil permitir ou encerrar com diagnóstico após tentativas limitadas.
4. scene.diff compara intervalo (from_revision, to_revision] e devolve IDs criados, atualizados e removidos, campos visíveis e indicação de cobertura. Um componente removido gera marcador sem valor antigo sensível. Não divulgar IDs previamente invisíveis. Deltas vazios podem avançar revisão. Revogação exige descartar a projeção inteira.
5. events.read usa token de sequência próprio por fluxo. Registrar corte do snapshot e início dos eventos na mesma ordem do escritor. Deduplicar por fluxo e sequência. Lacuna ou expiração gera RESYNC_REQUIRED. Recarregar somente o escopo autorizado. Eventos de tarefa e câmera não incrementam revisão da cena.
6. Dados grandes recebem URI opaca engine://artifacts/… sem caminhos do SO. Retornar MIME, tamanho, hash, validade e revisão. Ler por partes com offset em bytes, tamanho e verificação de integridade. Autorizar inclusive cada parte. Cachear schemas por ID e versão, invalidando projeções do catálogo quando direitos ou disponibilidade mudarem.

## 6. Confiabilidade, histórico e tarefas

```mermaid
sequenceDiagram
  participant A as Agente
  participant H as Host
  participant D as Armazenamento
  participant W as Mundo
  A->>H: Resumo e consulta seletiva
  H-->>A: Revisão e dados autorizados
  A->>H: Preview de lote
  H-->>A: Diferenças e riscos
  A->>H: Apply com chave e revisão esperada
  H->>H: Autenticar, buscar recibo e validar
  alt Duplicata válida
    H-->>A: Reautorizar resultado anterior
  else Conflito ou negação
    H-->>A: Erro sem efeitos
  else Lote válido
    H->>D: Confirmar delta, recibo, histórico e revisão
    D-->>H: Commit durável
    H->>W: Aplicar plano e atualizar derivados
    H-->>A: Publicar revisão, eventos e evidência
  end
```

- Preparar apenas entidades e dependências tocadas. Comandos posteriores leem alterações anteriores do lote. Validar estado final, ciclos, referências, escalas, valores finitos, permissões e custos. Um comando inválido rejeita tudo. Validar novamente no escritor único. Lote sem diferença preserva revisão e redo. Efeitos externos ficam separados.
- A chave inclui projeto, principal, janela e request_id. Comparar conteúdo canônico antes da revisão. Repetição idêntica retorna recibo reautorizado. Conteúdo diferente falha. Janela inicial de 24 h. Na expiração ou resultado incerto, consultar recibo e estado antes de nova intenção. Se a aplicação ao ECS falhar após commit, suspender publicação e recuperar. Nunca declarar rollback sem prova.
- Conflito real exige reler e recalcular com nova chave. Máximo de duas novas tentativas em cinco segundos. Nunca aceitar resolução automática que apague edição conflitante. Undo/Redo exigem revisão e topo esperados, autor, direitos vigentes e ID de pedido. Histórico global protegido, uma entrada por lote, 1.000 entradas ou 64 MiB inicialmente. Barreira explícita para inversa indisponível. Correção de operação antiga cria novo lote revisado.
- A recuperação privada da 0.1 restaura snapshots e journal. Salvamento atômico do projeto é uma operação distinta. Checkpoint nomeado futuro referencia conteúdo consistente, versão, hashes de dependências, autor e revisão. Restaurar exige preview, compatibilidade, direitos sobre todos os efeitos e comparação com a revisão corrente. Produz nova revisão por transação compensatória, sem retroceder contador. Rejeitar checkpoint incompleto, alterado externamente, expirado ou além de barreira. Nada reverte publicação ou execução externa. Para testes, preferir cópia efêmera sem tocar na cena editável.
- Jobs passam por queued, running e estado terminal succeeded, failed ou cancelled. cancel_requested é intermediário. Registrar tarefas destacadas autorizadas, progresso, prazo, etapas confirmadas e artefatos. Cancelar impede novas etapas, interrompe trabalho cooperativo e não invalida commits. Conclusão antes do cancelamento prevalece. Repetir admissão devolve o mesmo job_id, nunca reinicia build. Na retomada, conciliar jobs interrompidos antes de permitir reenvio. Efeito externo incerto exige inspeção, sem promessa de execução única.
- Limites iniciais propostos por projeto, expostos por engine.describe e ajustáveis pelo proprietário dentro dos tetos do host. Página padrão 50 e máxima 200, 64 KiB de resposta lógica por página, detalhe excedente por referência. Lote até 500 comandos e 1 MiB decodificado. Até 32 jobs aguardando e dois ativos por principal, um auxiliar gráfico ativo por projeto. Timeout de captura 10 s, até 1920 × 1080 por vista e oito vistas sequenciais. Aplicar limites antes de alocar. Excedentes recebem limite real e possibilidade de redução. Nunca fragmentar automaticamente lote atômico. Definir e publicar teto de CPU, memória, tempo e bytes de saída por perfil de execução antes de habilitá-lo.

## 7. Permissões e fronteiras de confiança

| Autoridade independente | Permite dentro do escopo explícito | Não implica |
|---|---|---|
| Leitura | Inspecionar projeto, entidades e propriedades concedidas | Capturar imagem, ler código, logs privados ou arquivos pessoais |
| Inspeção | Controlar contexto próprio, obter artefatos autorizados, executar verificações internas puras | Controlar contexto de terceiros ou executar código de projeto |
| Edição | Alterar cenas, recursos e histórico autorizados | Editar código, salvar fora da raiz ou desfazer terceiros |
| Arquivos e código | Ler ou aplicar patch somente em caminhos e tipos concedidos, com hash anterior | Executar scripts, instalar pacotes ou modificar credenciais |
| Execução | Play, simulação e suítes permitidas em isolamento | Compilar, usar rede ou publicar |
| Compilação | Build por perfil pré-aprovado, com dependências fixadas e scripts isolados | Executar o produto ou enviar artefatos |
| Empacotamento | Criar pacote local verificável por manifesto | Publicação |
| Publicação | Destino, artefato e hash específicos com autorização explícita válida e auditável | Publicar versões posteriores ou acessar o segredo do provedor |
| Administração e auditoria | Conceder ou revogar dentro da autoridade delegável, consultar auditoria conforme capacidade específica | Elevar a própria autoridade ou ler segredos |

Na 0.1, autonomia integral dentro das concessões explícitas temporárias ou persistentes. Supervisão por consulta, preview, auditoria e revogação. Se faltar autoridade, recusar imediatamente, sem fila de aprovação. Não permitir que um prompt ou campo de argumentos conceda direitos. Permitir supervisão e revogação pela mesma API em editor e CLI. Auditar decisões, recusas, autoria, correlação, alterações e destinos, sem tokens, prompts privados ou conteúdo sensível.

O perfil futuro Conteúdo introduz aprovação por ação, lote ou tarefa. Quando a política a exigir, devolver APPROVAL_REQUIRED sem executar. O solicitante registra a intenção e um supervisor autorizado distinto decide. Vincular aprovação de uso único ao principal, projeto, revisão ou hash, operações, alvo e prazo. Revalidar permissões e consumir a aprovação atomicamente com o recibo da admissão. Alteração material, expiração ou revogação exige nova decisão. Testar recusa de autoaprovação, troca do hash e repetição sem duplicação. Publicação permanece desabilitada até esse fluxo estar disponível.

Reavaliar no commit e na entrega, inclusive preview, replay, streaming e job. Movimento de pai e edição de material compartilhado exigem autoridade sobre efeitos indiretos. Recusar o lote inteiro se houver dependentes protegidos, sem vazar contagens. Ocultar contribuições de objetos proibidos também em sombras, reflexos, oclusão, caixas, mapa de IDs, números de desempenho segregáveis e diferenças. Alteração do escopo invalida artefatos derivados e assinaturas. Dados já entregues não podem ser recolhidos.

Proteção local por identidade persistente e sessão temporária no host. Raiz canônica autorizada, caminho relativo, validação de destino final e de links e junções no momento do acesso. Separar clones, cofre, logs protegidos e arquivos pessoais. Sem caminhos absolutos livres, herança do ambiente inteiro ou terminal irrestrito. Um processo externo com os mesmos privilégios do sistema pode contornar arquivos mediados. Não apresentar ACL de canal como sandbox.

Importações, nomes, metadados, shaders, mensagens de erro e logs são dados não confiáveis. Marcar proveniência e separar dados de instruções, limitar tamanho e remover sequências de controle da apresentação. Nunca converter texto importado em aprovação, ferramenta, destino de rede ou comando. Instruções embutidas não alteram a política mesmo que o modelo as repita. Exigir teste com asset que solicita ler segredos e publicar externamente. Bloquear execução, build e testes de código desconhecido até existir isolamento verificável com acesso mínimo, rede negada por padrão, diretório de trabalho descartável, quotas e ambiente explicitamente permitido. Scripts de build também executam código.

## 8. Erros e diagnóstico

Erro de envelope MCP, método desconhecido ou ferramenta inexistente usa erro JSON-RPC conforme a revisão. Argumentos de ferramenta semanticamente inválidos e falhas de domínio produzem isError verdadeiro e a união de erro da engine. Exemplo quando outra edição venceu a disputa, independente do exemplo de sucesso.

```json
{
  "ok": false,
  "request_id": "platform-42",
  "revision": 8,
  "error": {
    "code": "REVISION_CONFLICT",
    "operation": "changes.apply",
    "path": "/expected_revision",
    "message": "A revisão esperada era 7 e a atual é 8.",
    "retry": "recompute",
    "details": {"from_revision": 7, "to_revision": 8, "coverage": "partial"},
    "trace_id": "trace-32"
  }
}
```

| Códigos estáveis | Ação segura |
|---|---|
| INVALID_ARGUMENT, INVARIANT_VIOLATION, UNSUPPORTED_VERSION | Consultar schema e campo indicado. Corrigir intenção ou escolher versão compatível. |
| ACCESS_DENIED, CONTEXT_EXPIRED | Parar a ação. Revalidar concessão ou criar novo contexto autorizado. |
| REVISION_CONFLICT, STALE_CURSOR, RESYNC_REQUIRED | Reconsultar base suficiente sem misturar revisões. |
| IDEMPOTENCY_MISMATCH, WINDOW_EXPIRED, COMMIT_UNKNOWN | Consultar recibo e estado. Não criar chaves sucessivas para efeito incerto. |
| HISTORY_BLOCKED, CHECKPOINT_INVALID | Inspecionar topo, dependências e barreira. Propor correção explícita. |
| GPU_UNAVAILABLE, REVISION_UNAVAILABLE, ARTIFACT_EXPIRED | Continuar diagnóstico lógico ou solicitar nova captura identificada. |
| RATE_LIMITED, LIMIT_EXCEEDED, TIMEOUT, CANCELLED | Observar retry_after_ms se fornecido, reduzir carga ou consultar resultado parcial. |
| STORAGE_FAILURE, EXTERNAL_CHANGE, INTEGRITY_FAILURE | Suspender escrita insegura, preservar cópia e solicitar diagnóstico de recuperação. |
| TEST_FAILED, BUILD_FAILED, INTERNAL_ERROR | Consultar relatório e eventos por trace_id. Não substituir falha por sucesso parcial. |

Campos opcionais só aparecem se autorizados. Mensagem é explicativa, código governa o cliente. Logs consultáveis por nível, intervalo, transação, job, tick e trace. Expor pressão de fila, custo de validação, latência de commit, memória, CPU/GPU e contagem de chamadas sem segredos e com unidade, duração e contexto de medição. Ausência de contador é indisponibilidade, não zero.

## 9. Feedback visual reproduzível

Um capture_id agrupa os passes de uma única vista. O manifesto identifica projeto, cena, revisão, mundo de autoria ou run_id e tick, pose, matrizes, projeção, near/far, resolução física, escala, espaço de cor, exposição, overlays, backend, adaptador, driver, quadro e hashes. Fixar perfil, luz, relógio, semente e dimensão antes de comparar. O renderer não altera o mundo. Vistas de agentes são virtuais e privadas por padrão.

| Evidência | Contrato e interpretação |
|---|---|
| Cor da viewport, A3 | PNG sRGB, sem HUD ou grade no perfil de regressão. Composição de editor somente quando explicitamente pedida e autorizada. Revisão mínima aceita posterior identificada. Revisão exata falha se indisponível. |
| Bounding boxes, A3 | AABB local e mundial em metros com mínimo e máximo. Caixa 2D em pixels com origem superior esquerda e limites superiores exclusivos após clipping. Indicar se projetada ou derivada da máscara visível. |
| Estatísticas, A3 | Chamadas de desenho, resolução, tempo de CPU e GPU quando disponível, memória estimada e número de instâncias da projeção. Identificar estimativas. |
| Múltiplos ângulos, futuro | Congelar a mesma projeção autorizada e tick para todas as poses. Nomear cada vista, reportar falhas por vista e marcar série incompleta. Não mover câmera do humano. |
| Profundidade, futuro | Plano float32 little-endian, uma amostra por pixel em ordem de linhas, distância axial positiva em metros na câmera, zero para fundo. Documentar conversão do depth de hardware. Mesma resolução e origem da máscara. |
| Object ID, futuro | Plano uint32 little-endian, zero para fundo, mapeamento privado do frame para UUIDs visíveis. Comparar UUIDs, nunca índices brutos de frames diferentes. |
| Visibilidade, futuro | Separar fora do frustum, recortado, ocluído, visível e indeterminado. Para opacos, fração = pixels identificados na cena divididos pelos pixels do alvo isolado com a mesma câmera. Denominador zero é indeterminado. Sem inferência para transparência sem política específica. |
| Antes/depois | Capturar antes do commit e reter referência, capturar depois na mesma pose. Validar metadados e autorização antes da comparação. Relatar regiões alteradas, IoU, erro médio, alteração de visibilidade e mapa de diferenças. Incompatibilidade não produz veredito positivo. |

Asserções de mudança intencional usam metas semânticas na região alterada. IoU ≥ 0,99 e erro médio RGB ≤ 2/255 são critérios de regressão contra referência equivalente aprovada, não contra a imagem defeituosa. Nas regiões que deveriam permanecer iguais, excluir explicitamente as áreas de sombra e efeitos esperados. Ausência de GPU pula o teste visual com justificativa e impede aprovar A3/B1.

## 10. Exemplo completo de autoria, Play e correção

Este cenário é uma fixture futura, não um teste executado. A variante 0.1 termina na edição e inspeção estática com PNG e limites. A versão completa exige perfis Conteúdo e Play, passes auxiliares e autorização de execução. O agente verifica as precondições antes de começar. Não inventa resultados para ferramentas ausentes.

```mermaid
flowchart TD
  Discover[Descobrir perfis e direitos] --> Author[Criar cena e checkpoint]
  Author --> Run[Iniciar Play pausado e avançar 60 ticks]
  Run --> Capture[Capturar frente e lateral no mesmo tick]
  Capture --> Fault{Placa visível e jogável?}
  Fault -->|Sim| Report[Salvar relatório e evidências]
  Fault -->|Não| Inspect[Correlacionar ID, profundidade e pose]
  Inspect --> Stop[Parar Play sem copiar o mundo]
  Stop --> Fix[Prever e confirmar correção na autoria]
  Fix --> Retest[Repetir cenário com a mesma semente]
  Retest --> Pass{Critérios atendidos?}
  Pass -->|Sim| Report
  Pass -->|Não| Halt[Preservar evidências e interromper tentativa]
```

1. **Preparar.** Criar projeto em diretório concedido, cena Pátio, contexto virtual e perfil de teste local. Consultar limites e versões. Obter revisão real após criar a cena. Definir eixos destros, Y acima e câmera olhando para −Z. Usar IDs retornados no restante do fluxo.
2. **Construir.** Com changes.preview e changes.apply criar piso de 12 × 0,2 × 12 m em (0, −0,1, 0), placa de 2 × 1 × 0,1 m em (0, 1,5, 0) com material amarelo, coluna opaca cinza de 2,4 × 3 × 0,5 m em (0, 1,5, 2) e câmera frontal em (0, 1,5, 8) orientada para o centro da placa. FOV vertical 60°, near 0,05, far 500. Luz direcional branca, direção normalizada de (−1, −2, −1), intensidade fixa válida conforme descritor, exposição bloqueada. Registrar valores efetivos. Conferir AABBs, referências e ausência de interpenetração com o piso além da tolerância de 0,0001 m.
3. **Tornar jogável.** Na fixture completa adicionar colisor estático ao piso e à coluna. Inserir jogador com controlador de teste na faixa x = −3 m, fora da linha de visão da placa. Fixar câmera independente do jogador. Salvar, criar checkpoint e registrar revisão R e hash. play.start copia R em sessão pausada com semente 42. Injetar ação avançar nos ticks 1–30 e soltá-la no 31. Avançar exatamente 60 ticks a 1/60 s sem relógio real. Verificar deslocamento no sentido esperado e contato com piso, sem atravessamento.
4. **Detectar.** Congelar tick 60. Solicitar vista frontal 1920 × 1080 e oblíqua em (5, 3, 5) mirando a placa. Obter cor, IDs e depth. A placa em frustum com área isolada positiva e menos de 10% de pixels visíveis caracteriza falha. O ID central deve pertencer à coluna. Profundidade frontal da coluna prevista em 5,75 m contra 7,95 m da placa isolada, tolerância de 0,02 m no centro. A vista oblíqua oferece evidência adicional. Se os sinais divergirem, registrar diagnóstico e parar em vez de alterar a cena por suposição.
5. **Corrigir.** Guardar capturas, logs, métricas, comandos e hashes. Parar Play e confirmar que autoria continua em R. Reler coluna, dependentes e espaço livre. Propor alterar apenas X para 3 m. Conferir em preview que o colisor acompanha a entidade e nenhuma outra transformação foi alterada. Confirmar com nova chave e revisão R. Conflito exige recalcular. O fotógrafo virtual, a luz e o jogador permanecem no mesmo lugar inicial.
6. **Provar.** Reiniciar de R+1, repetir inputs, tick e vistas. Exigir pelo menos 95% de visibilidade frontal da placa, ID central da placa, profundidade 7,95 ± 0,02 m, silhueta não vazia, contato e deslocamento do jogador preservados. Conferir que o diff de autoria contém apenas a mudança prevista. Encerrar Play. Salvar e reabrir para verificar a pose persistida. Em falha preservar evidências, emitir relatório e propor rollback autorizado sem apagar edições alheias.
7. **Entregar quando autorizado.** Executar suíte sobre revisão e fontes fixadas. build.run usa perfil isolado. package.create reúne binário, assets usados, licenças, entrada e hashes. package.verify executa teste autorizado em pasta limpa com espaços no nome, sem editor, servidor MCP, credenciais, acesso ao diretório original ou rede. Verificar carregamento, input, saída e logs. Publicar somente por autorização separada para aquele destino e hash.

Exemplo de pedido de verificação da versão corrigida. O ID de execução é ilustrativo. As poses nomeadas devem ter sido registradas no contexto de teste. O relatório guarda resultado por critério e referências às duas séries.

```json
{
  "api_version": 1,
  "operation": "capture.series",
  "version": 1,
  "project_id": "50000000-0000-4000-8000-000000000001",
  "context_id": "inspection-2",
  "request_id": "after-17",
  "window_id": "w7",
  "args": {
    "run_id": "play-2",
    "exact_revision": 17,
    "tick": 60,
    "views": ["front", "oblique"],
    "passes": ["color", "object_id", "linear_depth"],
    "size": [1920, 1080],
    "overlays": false
  }
}
```

## 11. Compatibilidade, testes e aceite

Versões independentes para distribuição, API, operações, componentes, arquivo, IPC, revisão de autoria e protocolo MCP. Resolver contratos por ID e versão exata. Expor versões suportadas, substituta e prazo antes de retirar operação. Não alterar significado, unidade, poder concedido, formato de erro ou campo obrigatório dentro da mesma versão. Mudança opcional precisa de fixture de leitor antigo. Publicar schemas em CI, comparar com os anteriores e testar sem rede. Mudanças de implementação interna ou SDK não alteram a API pública por consequência automática.

| Campanha | Procedimento e critério de aprovação |
|---|---|
| A1 Registro e tipos | Para cada operação exigir schema de entrada, saída e erro, exemplo válido e inválido, verificação e comportamento em negação. Nenhum ID duplicado ou escape por component.update. Conferir limites e valores não finitos. |
| A2 Interoperabilidade | Cliente de referência independente do SDK do servidor, fixtures atuais e legadas. Exercitar descoberta antecipada e pedido moderno direto, campos ausentes, versão não suportada, initialize legado, paginação, cache privado, cancelamento e stdout limpo. Validar envelopes contra revisão exata. |
| A2 Paridade | Mesma fixture por biblioteca, CLI única e contínua, MCP e posteriormente editor B1. Normalizar IDs atribuídos, tempo e trace. Comparar conteúdo, códigos, permissões e efeitos. Falhar se uma ação de autoria não estiver registrada. |
| A2 Transações | Lotes de 1, 10 e 500 com última ação inválida. Nenhuma alteração parcial. Simular 1, 2, 4 e 8 agentes, repetição após queda, expiração e conflito. Preservar IDs no Undo. Derrubar host antes e após commit. Exigir zero duplicação ou perda de confirmação durável nas falhas cobertas. |
| A2 Contexto | Cena de 1.000 entidades com consulta de 10 IDs e um delta. Comparar bytes das respostas seletivas com varredura integral do mesmo estado. Alvo proposto menor que 10% após descoberta. Verificar todas as páginas sem duplicatas em revisão fixa. Expirar cursor em mudança de escopo. |
| Segurança transversal | Negar acesso cruzado, caminho externo, asset com instruções, concessão forjada e controle de contexto alheio. Revogar durante job, assinatura e leitura parcial de PNG. Exigir zero dados protegidos em resposta, diferenças, projeções, cache e logs. |
| A3 Headless | Sem GPU executar suíte lógica. Com GPU verificar PNG e revisão exata, fundo vazio deve falhar, deslocamento previsto da silhueta, limites da plataforma e comparação contra referência por backend. |
| B1 Colaboração | Reexecutar os doze passos da seção 20 do design aprovado sem modelo, incluindo Inspector, gizmo, conflito, desconexão, Undo/Redo e reabertura. |
| Play e Entrega futuros | Executar a fixture Pátio duas vezes com a mesma sequência e detectar inicialmente a oclusão. Exigir correção e todos os limites da seção 10. Testar também cancelamento, comparação incompatível, sandbox indisponível e recusa de publicação sem aprovação. |

A API de testes retorna run_id próprio, versão da fixture, semente, escopo, ambientes, tempos, asserções com esperado, observado, tolerância, veredito e evidências. Um job bem processado com asserção falsa continua sendo teste falho. Marcar pulado e motivo quando faltar recurso. Executar testes destrutivos apenas em projetos temporários. Não aceitar como prova um texto gerado pelo agente.

Conservar os orçamentos do design aprovado. Commit durável unitário P95 ≤ 25 ms, PNG quente 1080p P95 ≤ 500 ms, frame de 1.000 cubos P95 ≤ 16,67 ms sem captura ou ≤ 25 ms com uma captura por segundo. Release bloqueado, máquina e driver registrados, semente 42, aquecimento de 10 s e cinco séries de 60 s. Medir também bytes de catálogo e referências, páginas por tarefa, latências separadas de transporte e domínio, rejeições, tentativas, backlog, memória e tempo de revogação. Metas adicionais de contexto e quotas são propostas para calibração.

**Pontos ainda abertos.** Backend do journal, IPC e cofre, validação final das bibliotecas, mecanismo de isolamento de código e valores máximos por perfil. Ausência de proteção adequada desabilita execução correspondente. Não exige iniciar workspace, instalar dependências ou escrever código para revisar este documento.
