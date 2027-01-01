# Engine 3D AI-native em Rust — design da versão 0.1

01/01/2027 · Proposta para aprovação · Windows x64 MSVC · Rust 2024

A engine será generalista. O primeiro produto é uma ferramenta local de autoria 3D em que uma pessoa e agentes conseguem criar, revisar e retomar trabalho sem perder alterações. O teste decisivo é concluir o mesmo ciclo com um cliente automatizado offline, sem modelo conectado ou cliques simulados pelo agente.

As decisões 01–11 foram escolhidas pelo responsável do projeto. A partir da escolha do ECS, as recomendações, limites numéricos e detalhes operacionais são decisões delegadas para revisão. Este documento propõe atualizar o roteiro de [validação](../../06-validacao.md) e as responsabilidades da [arquitetura](../../02-arquitetura.md). Nenhum benchmark ou build foi executado.

## Escopo e alternativas

| Questão | Escolha e motivo | Alternativas e custo |
|---|---|---|
| 01–02 Produto | Priorizar automação, entregar fundação 0.1-A com persistência antes do editor colaborativo 0.1-B | Parar no headless deixaria a paridade sem prova. Incluir jogo completo anteciparia física e distribuição. |
| 03 Autoridade | Um engine_host local por projeto, biblioteca de autoria executável em testes | Incorporar no primeiro cliente acopla vidas úteis. Dois modos oficiais duplicam testes. |
| 04 Imagem | Renderizador comum, local no editor e sob demanda sem janela | Transmitir RGBA8 1080p60 custaria cerca de 498 MB/s antes das cópias. Compartilhamento de GPU e servidor gráfico permanente exigiriam sincronização adicional. |
| 05 Interação | Contextos privados compartilháveis explicitamente | Seleção global interfere em tarefas simultâneas. Isolamento absoluto impede assistência contextual. |
| 06 Concorrência | Revisão global estrita com registro incremental | Só rejeitar sem detalhes dificulta correções. Versões por campo exigem rastrear consultas e dependências indiretas. |
| 07 Persistência | JSON versionado com journal local durável | Autosave pode perder confirmações. Banco como formato principal dificulta revisão em Git. |
| 08 Histórico | Pilha global protegida, autoria explícita | Undo global irrestrito afeta terceiros. Undo seletivo requer análise de dependências. |
| 09 Identidade | Identidade local persistente, sessão temporária, concessões revogáveis | A conta Windows sozinha confunde agentes. Federação adicionaria infraestrutura sem necessidade atual. |
| 10 Contratos | Tipos públicos Rust dedicados, schemas publicados | Derivar do ECS expõe refatorações. Gerar Rust de schemas externos acrescenta conversões e restrições de geração. |
| 11 Componentes | Dados nativos e reflexão registrada nas fronteiras | Operações manuais por campo repetem trabalho. Valores dinâmicos no mundo transferem checagens para execução. |

Ficam fora de 0.1 o player distribuível, Play, física, gameplay, scripts, áudio, animação, importação GLB, publicação, plugins dinâmicos, colaboração remota, CRDT e execução arbitrária de código. A API anuncia somente recursos implementados, autorizados e disponíveis. Nenhuma dependência de engine pronta ou serviço de IA.

## 12. Escolha do ECS

| Candidato pesquisado | Consultas e alterações estruturais | Integração e manutenção |
|---|---|---|
| [hecs 0.11.4](https://docs.rs/hecs/0.11.4/hecs/) | Arquétipos agrupam composições iguais em colunas. Percorrer Transform e MeshRenderer é direto. Adicionar ou remover componentes pode mover a entidade entre arquétipos. | World consultável por funções Rust. O host controla fases e escritas. [EntityRef](https://docs.rs/hecs/latest/hecs/struct.EntityRef.html) permite associar tipos a adaptadores privados. Exige rastrear alterações da autoria. |
| [Shipyard 0.11.5](https://docs.rs/shipyard/0.11.5/shipyard/) | [Conjuntos esparsos](https://docs.rs/shipyard/latest/shipyard/sparse_set/struct.SparseSet.html) favorecem investigar inserções isoladas. Junções e índices têm custos dependentes da distribuição. | Oferece workloads, rastreamento e paralelismo. Útil se composição mudar frequentemente. Ordenação e registro de transações continuam responsabilidade da engine. |
| [Flecs Rust 0.2.2](https://docs.rs/flecs_ecs/0.2.2/flecs_ecs/) | Arquétipos e relações integradas são atraentes para consultas hierárquicas complexas. | Binding para C, maior superfície de integração e sobreposição com observação e registro próprios. |
| ECS próprio | Controle total sobre layout e remoções | Exigiria implementar e testar armazenamento, empréstimos, consultas e invalidação antes da primeira demonstração. |

**Escolha delegada — hecs.** A hipótese é que leituras tipadas e edições de valores predominem sobre mudanças de composição. Não há evidência de superioridade quantitativa. Usar hecs diretamente dentro do módulo de mundo. Evitar uma interface universal de ECS, resolução por string e despacho dinâmico nos laços críticos. Manter handles transitórios privados, mapa bidirecional para UUIDs persistentes e índices de filhos e referências. Descartar handles de entidades excluídas. Undo restaura o UUID e remapeia referências, mesmo se o handle mudar.

Uma fila de escrita serializa commits. Consultas de mundo terminam antes das mutações. Ordem explícita de aplicação, propagação pai antes de filho e desempate por UUID. Nunca inferir ordem pública da iteração do ECS. Paralelismo futuro apenas em fases independentes com combinação determinística. Determinismo lógico para mesmas entradas, IDs e ordem de confirmação. Imagens e relógios têm tolerâncias próprias.

## 13. Limites dos sistemas

Os nomes indicam responsabilidades. Agrupar módulos coesos antes de criar crates adicionais.

- **engine_contracts** define DTOs públicos, identificadores, versões, erros e descritores. Sem ECS, GUI, IPC ou SDK de IA.
- **engine_core** contém mundo nativo, matemática, componentes, hierarquia e invariantes. Exporta dados de desenho por extração tipada. Desconhece autorização, arquivos, JSON, janela e GPU.
- **Autoria** é uma biblioteca que reúne registro, adaptadores dos componentes, validação, executor transacional, diferenças, histórico e consultas. Recebe identidade verificada e armazenamento por interfaces estreitas. Testes usam a mesma lógica em memória.
- **engine_host** possui a única instância gravável em produção. Coordena sessões, políticas, contextos, tarefas, eventos, limites e persistência. O módulo de armazenamento cuida de arquivos, journal, migrações e recuperação. O host inicia sob demanda, usa trava exclusiva do SO por raiz canônica e rejeita segunda abertura gravável. Um cliente novo conecta-se à instância existente. Após 60 s ocioso sem clientes ou tarefas, encerra com recuperação durável preservada. Nunca descarta alterações implicitamente.
- **engine_render** consome apenas representação de desenho, produz imagem e métricas. Editor e trabalhador headless usam a mesma implementação. O futuro player combinará core, extração e render sem autoria, credenciais, IPC ou MCP.
- **Editor, CLI e MCP** usam um cliente comum. Editor mantém janela, entrada e prévias locais. CLI oferece JSON e códigos de saída. MCP usa stdio com negociação de versão, stdout reservado ao protocolo e logs em stderr. Nenhum adaptador altera o mundo diretamente.

Cinco categorias de estado permanecem distintas. O projeto contém autoria persistente. A sessão contém autoridade, revisões, participantes e trabalhos. Contextos individuais contêm seleção, câmera, gizmo e prévias. Matrizes globais, índices e GPU são reconstruíveis. O futuro mundo de simulação será separado, descartável ao parar.

## 14. Contratos e reflexão

Registro explícito e estático na inicialização, dinamicamente consultável. Rejeitar IDs repetidos ou descritores obrigatórios incompletos. Macros próprias só se repetição mensurável justificar. Uma operação declara ID com namespace, versão, domínio, descrição, exemplos, entradas, saídas, erros, efeitos, permissões, estabilidade, limites, reversibilidade, preview, participação em lote e dependências de GPU ou contexto. Extensões futuras seguem o mesmo contrato.

Descoberta progressiva por engine.describe, domain.list, operation.list/describe, schema.get, component.list_types/describe, capability.list e error.describe. Consultas paginadas com cursor vinculado à revisão e autorização. Invalidar cursor obsoleto. Cache privado por versão do catálogo, concessões e disponibilidade. Ocultar recursos sem visibilidade. Informar limitações autorizadas, inclusive falta de adaptador gráfico.

Cada componente registra ID estável, versão, restrições, propriedades, unidades, padrões, conversores, referências e operações permitidas. Inspector genérico consome os mesmos descritores. Começar com Name, Transform, MeshRenderer, Camera e material simples de cor base. Nome repetido permitido. Primitivas mínimas são cubo unitário e plano. Componentes consultáveis por list/get, mutáveis por add/update/replace/remove conforme invariantes. validate e changes.preview não alteram estado. Update tipado preserva campos omitidos, distingue ausência de nulo e rejeita campos desconhecidos ou sem autoridade. Substituição exige acesso ao conjunto completo. Reparent exclusivamente pela operação semântica, preservando pose local e rejeitando ciclos. Recusar remoção com dependentes vivos salvo lote que resolva as referências.

Schemas de entrada e saída gerados dos tipos públicos e publicados em JSON Schema 2020-12 autocontido. CI compara artefatos normalizados, exemplos e clientes de versões suportadas. Mudança de unidade, semântica, restrição incompatível ou campo obrigatório exige nova versão. Aceitar extensão opcional somente com teste de compatibilidade. Versões da engine, catálogo, operação, componente, arquivo, IPC e MCP são independentes da revisão. Não criar múltiplas implementações antes de precisar delas.

Erros incluem código estável, operação, campo, causa sanitizada, possibilidade de recuperação e revisão quando autorizada. Mesmo contrato lógico em todas as interfaces. JSON para controle inicial, sem impor serialização a chamadas nativas. Separar artefatos grandes por referências autorizadas.

## 15. Sessões, segurança e transporte

O host mantém principal persistente, cliente, sessão, contexto e concessão como identidades distintas. O principal autenticado determina autoria. Nome MCP e PID são apenas informativos. Perfis Observer, Inspector, Author, Project Manager e Owner agrupam capacidades revogáveis. Negar por padrão. Autorizar autonomia integral apenas dentro do escopo concedido. Vincular permissões a projeto, recurso, operação e validade. Administração inicial local pelo proprietário na criação, sem herdar privilégios ao importar um clone. Manter segredos e concessões fora do projeto.

Editor, CLI e MCP passam pela mesma política. Revalidar antes do commit, entrega de artefatos, eventos, consultas em cache e repetição de resultados. Serializar revogação com confirmação. Interromper assinaturas revogadas. Não prometer apagar dados já entregues. Registrar autor, operação, revisão, resultado e correlação em auditoria local com retenção independente e sem segredos. Registrar tentativas negadas sem expor conteúdo protegido. Resolver caminhos canônicos e verificar junções, links e limites de projeto. Arquivos, mensagens e logs são dados sem autoridade.

Contextos privados, com IDs emitidos pelo host, inclusive sem janela. Ao desconectar, encerrar contexto e concessões temporárias, preservar autoria e tarefas explicitamente destacadas. Reconexão exige nova autenticação. Seleção, camera.frame, consulta de pose, compartilhamento e captura exigem direitos específicos sobre o contexto. Navegação local publica poses numeradas sob demanda ou de forma agrupada. Operações remotas em viewport viva exigem confirmação do cliente. Desconexão produz erro explícito. Prévia privada não integra a cena nem a captura de regressão.

Candidato para Windows é [named pipe com ACL restrita](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights) e autenticação adicional por cliente, em vez de porta TCP local. [DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) é candidata para proteção em repouso. Ambas dependem da conta local e não isolam processos hostis com os mesmos privilégios. A API protege acessos mediados, não arquivos acessíveis diretamente pelo SO. Validar concretamente autenticação, proteção de credenciais e IPC antes de expor escrita a clientes externos. Exigir vínculo ao host e ao projeto corretos, revogação, operação offline e testes de identidades distintas. Não improvisar criptografia. Encapsular transporte e cofre na borda de plataforma.

### Visibilidade de dados derivados

Na 0.1, aplicar negação por padrão também às dependências. Uma entidade autorizada pode expor nome e propriedades locais permitidas sem revelar IDs ou valores de referências protegidas. Para calcular pose global exigir acesso à cadeia de transformações. Para desenhar exigir também acesso à malha, material e demais entradas visuais usadas. Se faltar acesso, omitir a entidade da extração, seleção espacial, enquadramento e captura, inclusive de sombras e oclusão. Uma solicitação direta sem visibilidade recebe o mesmo erro genérico de recurso indisponível, sem identificar a dependência. Compartilhar um contexto nunca amplia os direitos do destinatário.

Na revogação, invalidar projeções e caches afetados, interromper entregas antigas e reconstruir a visão autorizada antes do próximo quadro. Testar dois participantes com acesso diferente ao pai e ao material, inclusive durante captura em andamento. Verificar que campos locais permitidos continuam legíveis, nenhuma referência protegida é retornada e a imagem coincide com uma cena sem os objetos omitidos.

## 16. Escrita, conflito e histórico

1. Autenticar, limitar tamanho e validar envelope. Identificar repetição por projeto, principal e request_id persistente com janela emitida pelo host. Comparar conteúdo canônico incluindo versão e pré-condições antes de verificar revisão. Repetição autorizada retorna resultado gravado. Conteúdo diferente produz erro. Janela expirada ou desconhecida exige reconciliação, sem reexecutar silenciosamente.
2. Exigir expected_revision para escritas. Em REVISION_CONFLICT devolver revisão atual, IDs e componentes visíveis alterados e indicador de cobertura. Se faltarem deltas, exigir nova leitura. Agente pode reler, recalcular intenção e gerar novo pedido até duas vezes em 5 s. Nunca reenviar cegamente com revisão atualizada. Resultado de entrega incerto exige repetir o mesmo pedido antes de recalcular.
3. Preparar lote em área temporária somente com dados tocados e dependências. Leituras enxergam resultados anteriores do lote. Validar tipos, valores finitos, limites, permissões por campo, referências e grafo final. Calcular diferenças, inversas, recursos derivados afetados e IDs criados. Preview usa as mesmas regras sem reservar revisão.
4. Sob escritor único revalidar autoridade e revisão. Gravar atomicamente delta recuperável, revisão, recibo, autoria e mudança de histórico antes de publicar. Aplicar plano preparado ao ECS, publicar eventos ordenados e responder. Se aplicação em memória falhar após confirmação durável, suspender serviço e reconstruir antes de servir leituras. Nunca reportar rollback de commit durável.
5. Um lote alterado produz uma revisão e uma entrada reversível quando possível. Lote inválido não altera nada. Operação sem diferença mantém revisão e recebe recibo. Salvamento, capturas e efeitos externos não entram no lote. Cancelar tarefa interrompe etapas futuras e informa commits concluídos.

Undo/Redo exigem revisão, ID esperado no topo, autorização sobre recursos e permissão própria ou de terceiros. Aplicam antes/depois como nova transação durável e idempotente com revisão crescente. Preservar UUIDs, referências e ordem de dependências. Não pular operações de terceiros. Nova edição invalida redo. Expor preview, barreiras irreversíveis, expiração e conflitos explicitamente. Um arraste gera só uma entrada na confirmação. Escape cancela. Conflito mostra valores anteriores, atuais e propostos. Retenção configurável inicial de 1.000 entradas ou 64 MiB por projeto, primeiro limite atingido. Se uma inversa exceder o orçamento, recusar antes da escrita ou exigir autorização explícita para barreira. Undo seletivo fica condicionado à taxa de bloqueios por terceiros.

## 17. Persistência e recuperação

Para 0.1, um documento project.json reúne manifesto e cenas identificadas individualmente, cada qual com versão própria. Isso permite salvar atomicamente o projeto inteiro com uma substituição. Arquivos por cena facilitariam merges independentes, mas exigiriam coordenação de commits entre arquivos. Reavaliar com tamanho e conflitos no Git. Ordenar entidades e recursos por ID, usar caminhos relativos e excluir revisão operacional, segredos, histórico e caches. Importar em mundo temporário, migrar versões conhecidas e rejeitar versões futuras, IDs duplicados, ciclos, referências ausentes e componentes desconhecidos com caminho JSON. Preservar projeto aberto em erro.

Separar armazenamento local por identidade e raiz do projeto. Clone tem sessão e concessões próprias. Salvar uma revisão consistente em temporário no mesmo volume, reler e validar, sincronizar e substituir preservando backup. Registrar intenção durável de salvamento com hashes anterior e novo e revisão antes da troca. Após troca verificar destino e confirmar novo ponto de recuperação. Se houver commits posteriores, mantê-los pendentes. Na retomada distinguir base anterior, nova ou desconhecida por hash. Divergência externa bloqueia gravação e replay automático. Expor recuperação em cópia separada. A trava coordena hosts cooperativos. Verificar base imediatamente antes da troca e preservar arquivo substituído, pois editores externos podem ignorar a trava.

Recuperar snapshot íntegro e deltas contíguos versionados com integridade verificada. Detectar lacunas e corrupção, preservar evidências e entrar em modo de diagnóstico se não houver cadeia comprovável. Compactar apenas depois de validar novo snapshot, publicar ponteiro durável e manter geração anterior recuperável. Snapshot privado não altera estado salvo no Git. Separar retenção de recibos, auditoria, inversas e deltas. Janela inicial de repetição de 24 h com expiração explícita e limite de admissão se o orçamento acabar.

**Backend deliberadamente aberto.** Comparar [SQLite WAL com synchronous FULL](https://www.sqlite.org/pragma.html#pragma_synchronous) via [rusqlite 0.44.0](https://docs.rs/crate/rusqlite/0.44.0) e [redb 5.0.1](https://docs.rs/crate/redb/5.0.1) com durabilidade imediata. SQLite oferece SQL e transações maduras com dependência nativa. redb oferece tabelas chave-valor em Rust com índices sob responsabilidade da aplicação. Journal próprio adicionaria risco de recuperação e compactação. Eliminar candidato que falhe em integridade ou idempotência. Entre aprovados comparar P95/P99 durável, recuperação, amplificação de escrita, memória, tamanho, portabilidade e manutenção. Preferir SQLite se diferenças práticas forem pequenas. Não escolher pelo throughput sem sincronização.

## 18. Imagem e editor

Extrair malha, material, matriz global e IDs por consultas tipadas. Snapshot inicial filtrado e deltas por revisão, incluindo avanços sem mudanças visíveis. Fila limitada com ressincronização em lacunas ou revogação. Reconstruir representação autorizada após mudança de escopo. Compartilhar buffers de primitivas por dispositivo. Editor controla GPU e câmera local. Para captura sem janela iniciar trabalhador efêmero com dados filtrados, prazo e sem escrita no projeto. Falha gráfica preserva autoria. Sem adaptador, consultas lógicas continuam e captura retorna indisponibilidade.

Sistema destro, metros, segundos, Y acima, câmera local −Z, quaternion XYZW normalizado, projeção de profundidade 0–1. Global = pai × local. Rejeitar escala nula e tratar inversão de orientação para escala negativa. Normais por inversa transposta. Cubo de lado 1, profundidade, luz direcional simples e grade XZ opcional. Câmera inicial em (3, 2, 5), alvo origem, FOV vertical 60°, planos 0,05 e 500. Viewport em textura, leitura assíncrona sob demanda com alinhamento e conversão correta de canais. Suspender dimensões zero, restaurar superfície, limitar tentativas e registrar backend, adaptador e erro.

Captura especifica revisão mínima, contexto, pose, resolução, perfil de cor e overlays. Registrar revisão realmente desenhada, quadro, pose efetiva, adaptador, backend, configuração e referência ao PNG. Para regressão exigir revisão exata ou erro, sem usar quadro anterior. Mesmas configurações e shaders no editor e headless. Editor inclui viewport, hierarquia, Inspector, seleção por raio mais próximo, gizmos de translação, rotação e escala, histórico e diagnósticos. Navegação WASD/QE com botão direito, Shift e F. Respeitar foco e liberar captura ao perdê-lo. Cada ação de autoria corresponde a operação registrada, inclusive manipulações de gizmo.

## 19. Versões candidatas e compatibilidade

Consulta documental de 01/01/2027. Rust e Cargo 1.100.1 locais, edição 2024, resolver 3. A resolução conjunta, MSRV, recursos opcionais, licenças e drivers exigem validação após aprovação. Registrar Cargo.lock, conferir duplicações de tipos gráficos e testar builds bloqueados.

- [egui 0.38.1](https://docs.rs/crate/egui/0.38.1), [egui-wgpu](https://docs.rs/crate/egui-wgpu/0.38.1/source/Cargo.toml) e [egui-winit](https://docs.rs/crate/egui-winit/0.38.1/source/Cargo.toml) da mesma versão com winit 0.30.13 e [wgpu 30.x](https://docs.rs/wgpu/30.0.0/wgpu/). [31.0.1](https://docs.rs/crate/wgpu/31.0.1) está fora da faixa 30 declarada. DX12 primeiro, Vulkan quando disponível. Preferir egui pela edição imediata de propriedades. UI proprietária aumentaria o escopo.
- [glam 0.34.4](https://docs.rs/crate/glam/0.34.4) para matemática gráfica, [uuid 1.30.1](https://docs.rs/crate/uuid/1.30.1) para IDs. Nenhum layout de memória vira contrato.
- [Serde 1.0.230](https://docs.rs/crate/serde/1.0.230), [serde_json 1.0.158](https://docs.rs/crate/serde_json/1.0.158), [Schemars 1.2.3](https://docs.rs/crate/schemars/1.2.3) e [jsonschema 0.68.0](https://docs.rs/crate/jsonschema/0.68.0) candidatos. Validar equivalência de schemas, limites e ausência de resolução remota antes de fixar.
- [rmcp 3.17.1](https://docs.rs/crate/rmcp/3.17.1) e [Tokio 1.55.1](https://docs.rs/crate/tokio/1.55.1) candidatos restritos à integração assíncrona. Validar negociação, cancelamento e compatibilidade com cliente independente.
- Fora da seleção inicial ficam [gltf 1.4.1](https://docs.rs/crate/gltf/1.4.1), [Rapier 0.36.1](https://docs.rs/crate/rapier3d/0.36.1) e [Kira 0.12.6](https://docs.rs/crate/kira/0.12.6). Reavaliar quando entrarem no escopo.

## 20. Critérios de aceitação

Metas iniciais delegadas, sem resultados medidos. Fixar máquina Windows x64 de referência antes da primeira medição, registrar CPU, RAM, SSD, GPU, driver, backend, energia, VSync, resolução física e versões. Release bloqueado, semente 42, mesma câmera e dados, aquecer 10 s e medir 60 s em cinco repetições. Publicar mediana das repetições, dispersão, P50/P95/P99, memória de pico e alocações. Investigar regressão acima de 10% em duas séries. Alterar limites apenas por decisão documentada.

| Marco | Evidência funcional obrigatória | Orçamento inicial |
|---|---|---|
| A1 — contratos e mundo | Descoberta offline, registros inválidos rejeitados, IDs e hierarquia, cliente de testes em memória | Consulta tipada e extração de 1.000 cubos P95 ≤ 2 ms, zero alocações por entidade no laço aquecido |
| A2 — host e recuperação | Um escritor, autenticação, CLI e MCP, conflitos, journal aprovado e retomada após falha | Commit durável unitário P95 ≤ 25 ms, recuperação de 1.000 entidades e 1.000 deltas ≤ 2 s |
| A3 — fundação completa | Projeto salvo e reaberto, contexto virtual, cubo e plataforma validados sem editor | Captura quente PNG 1080p P95 ≤ 500 ms, medir partida fria separadamente |
| B1 — editor colaborativo | Doze passos completos, gizmos, conflitos, histórico e equivalência visual | 1.000 cubos a 1080p sem VSync, P95 ≤ 16,67 ms sem captura e ≤ 25 ms com uma captura por segundo |

### Campanhas de teste

- **ECS e reflexão.** Comparar hecs e Shipyard com 1.000, 10.000 e 100.000 entidades, composições uniformes e mistas, 1% e 20% de troca de componentes por rodada. Medir criação, exclusão, consulta conjunta, mudança estrutural, propagação e extração. Mesmos dados e checksums. Comparar acesso tipado, registro e API completa para ler e alterar 1, 100 e 1.000 posições. Registrar tempo, memória por entidade, alocações, inicialização e custo por descritor. Reabrir ECS se falhar orçamento ou outra opção reduzir em ≥ 20% o P95 do gargalo reproduzido sem perda funcional.
- **Contratos.** CI com formatação, Clippy sem avisos, testes, build release bloqueado, diferenças de schemas e conformidade de entrada, saída, erros e estado entre biblioteca, editor, CLI e MCP. Testar registro incompleto, IDs duplicados, tipos desconhecidos, renomeação interna, campos privados, somente leitura, valores não finitos, combinações inválidas e alteração de eixo isolado. Falhar se ação de autoria não mapear para operação. Medir bytes de descoberta, cache, conversões e validação.
- **Concorrência.** 1, 2, 4 e 8 agentes simulados, barreiras controladas, lotes de 1, 10 e 500 ações sobre recursos iguais e independentes. Mesmo ponto de partida permite um único commit por revisão. Última ação inválida preserva todo o estado. Verificar repetição após perda de resposta, chave reutilizada com conteúdo diferente, expiração e tentativas limitadas. Medir throughput, conflitos totais e independentes, tentativas e custo por lote.
- **Segurança.** Testar conexão anônima, falsificação de autoria, dois agentes sob mesma conta, clone, acesso cruzado, escape de caminhos, leitura sem escrita, revogação antes e depois de commit, cache, eventos e entrega de captura. Reiniciar offline, preservar concessões persistentes e verificar ausência de segredos no projeto. Medir autenticação, autorização, filtragem, custo por sessão e tempo até revogação.
- **Recuperação.** Injetar encerramento antes e após commit, antes da resposta, durante Undo, salvamento e compactação. Simular disco cheio, corrupção, divergência Git e migração inválida. Exigir zero confirmação perdida, duplicação ou estado parcial nas falhas cobertas. Falha de processo não comprova resistência elétrica. Validar separadamente em ambiente controlado. Medir abertura, salvamento, crescimento por operação, escrita física e pausas de compactação.
- **Histórico.** Verificar ida e volta, UUIDs e referências restaurados, revisão antiga, terceiros, revogação, repetição, falha, ramificação invalidando redo, retenção após reinício, expiração e barreira. Medir tamanho médio e P95 das inversas, memória, latências e bloqueios por terceiros.
- **Imagem.** Rodar com 1, 100 e 1.000 cubos, sem agente, com 10 consultas/s e com captura periódica. Medir draw calls, tempo CPU/GPU e latência de comandos. Referência por backend com cor sRGB, exposição fixa, sem grade, gizmo ou antialiasing temporal. Em 1080p exigir máscara do cubo não vazia, interseção sobre união ≥ 0,99 e erro médio absoluto RGB ≤ 2/255 contra referência aprovada. Testar oclusão e deslocamento do centroide para a direita. Documentar diferenças entre drivers antes de aprovar novas referências. CI sem GPU registra etapa pulada e não aprova A3/B1 sozinha.

### Demonstração final automatizada

1. Cliente de teste cria projeto sem editor ou modelo.
2. Descobre operações, permissões e componentes.
3. Cria cubo e plataforma de 6 × 0,2 × 4 m centrada em Y = −0,1 m.
4. Configura transformações, material e câmera. Confere topo em zero com tolerância de 0,0001 m.
5. Enquadra, captura e valida imagem e revisão.
6. Salva, encerra clientes e reinicia o host.
7. Abre projeto pelo editor e verifica IDs e conteúdo.
8. Agente conecta à mesma sessão com contexto independente.
9. Edita no Inspector e consulta pelo agente. Inverte o fluxo, testa gizmos e criação e remoção de cubo pelo agente.
10. Intercala edição durante arraste, confirma conflito sem perda e recalcula com limite de tentativas.
11. Ambos inspecionam histórico, desfazem e refazem operações permitidas. Tentativa indevida falha.
12. Salva, reabre e compara estado canônico e evidência visual.

## 21. Limites da aprovação

A aprovação solicitada é do design. Permanecem para validação técnica posterior o backend do journal, mecanismos concretos de autenticação, cofre e IPC, bibliotecas de schemas, macros, versões resolvidas e calibração dos orçamentos. O implementador decide divisão física de módulos, nomes privados e organização dos testes dentro desses limites. Não há autorização para iniciar implementação neste documento.
