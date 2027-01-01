# Arquitetura técnica da engine 3D — 0.1 e evolução

Proposta de desenho de 01/01/2027. Complementa o [design aprovado](2027-01-01-engine-3d-ai-native-design.md), a [constituição](../../../AGENTS.md) e o [guia de qualidade](../../desenvolvimento.md). Os nomes de interfaces abaixo descrevem contratos, sem fixar assinaturas Rust. As fronteiras são propostas para o futuro workspace. Não representam pacotes já instalados.

**Regra de leitura.** A autoridade sobre a cena vive no host. A API pública descreve intenções e resultados. O mundo executa mudanças tipadas. A imagem é uma projeção autorizada e descartável. Se o editor fechar, uma sessão com agentes continua funcionando. Se a GPU falhar, a autoria lógica continua disponível.

## Alternativas e decisões

| Problema | Alternativas e trade-offs | Escolha proposta |
|---|---|---|
| Limites físicos | Três pacotes facilitam o primeiro build mas misturam sessão e domínio. Dezoito bibliotecas antecipam contratos privados. | [ADR 001](../../adr/0001-fronteiras.md) separa bibliotecas por consumidor ou dependência proibida. |
| Mundo e hierarquia | ECS generalista com relações nativas simplifica algumas consultas e acopla a cena. Índices próprios exigem validação. | [ADR 002](../../adr/0002-mundo.md) mantém hecs privado, UUIDs e árvore explícita. |
| Ordem e consistência | Escritas paralelas exigem controle granular. Bloquear tudo durante I/O prejudica clientes. | [ADR 003](../../adr/0003-coordenacao.md) usa um coordenador de commits e trabalhos limitados fora do mundo. |
| Apresentação | Acesso direto ao mundo economiza conversões locais mas impede isolamento entre processos. Transmitir pixels custa banda por quadro. | [ADR 004](../../adr/0004-projecao.md) replica dados de desenho filtrados por revisão. |
| Extensão | ABI dinâmica e scripts trazem recarga e isolamento adicionais. Registrar provedores compilados requer recompilar extensões. | [ADR 005](../../adr/0005-extensoes.md) usa descritores públicos e registro estático descobrível. |
| Persistência | Só arquivos não preservam todos os commits. Só banco dificulta Git. | [ADR 006](../../adr/0006-recuperacao.md) separa autoria, recuperação e artefatos regeneráveis. |

## Mapa físico e crescimento

Pacote Cargo é a unidade de distribuição. Cada biblioteca e cada binário é uma crate. Módulos privados delimitam responsabilidades dentro delas. As setas de compilação apontam do consumidor para a dependência direta. Dependências externas, testes e módulos internos não aparecem. Uma mensagem entre processos não cria uma dependência de compilação.

| Marco de entrada | Pacote e alvos | Por que separar |
|---|---|---|
| A1 | engine_contracts, lib | Tipos públicos, schemas e mensagens versionadas sem hecs, IPC concreto ou GPU. |
| A1 | engine_core, lib | Mundo testável sem dispositivos. Reutilizável pelo player sem autoria. |
| A1 | engine_authoring, lib | Registro, políticas e transações em memória sem iniciar servidor ou abrir arquivos. |
| A2 | engine_host, bin | Único escritor, ciclo de sessão, adaptadores de persistência e IPC do servidor. |
| A2 | engine_client, lib e bins engine_cli e engine_agent | Cliente tipado comum. MCP e stdio restritos ao binário agente e dependências opcionais. CLI não requer SDK de IA. |
| A3 | engine_draw, lib | Valores de desenho comuns ao extrator, ao conversor de mensagens e ao renderer. Sem ECS, Serde obrigatório, API de autoria ou wgpu. |
| A3 | engine_render, lib e bin engine_capture | wgpu e recursos por dispositivo. Somente o binário auxiliar depende de contratos de captura. |
| B1 | engine_editor, bin | winit, egui, input, painéis e apresentação. Pode encerrar sem derrubar a sessão. |

**Total progressivo** de três pacotes em A1, cinco em A2, sete em A3 e oito em B1. Em A3 habilitar extração em core e autoria. Isolar conversões entre mensagens públicas e valores de desenho em um módulo opcional de contracts que depende de draw. Renderizar o futuro jogo requer somente core com extração, draw, render e o aplicativo de runtime. Verificar as dependências da biblioteca separadas das features usadas pelos binários, inclusive em builds isolados sem features padrão. Se a unificação de features puxar SDK ou autoria para alvos mínimos, separar o binário afetado em pacote próprio.

### 1. Dependências entre crates

```mermaid
flowchart TD
  H[engine_host] --> A[engine_authoring]
  H --> C[engine_contracts]
  A --> C
  A --> W[engine_core]
  A --> D[engine_draw]
  W -->|extracao A3| D
  C -->|conversao A3| D
  E[engine_editor] --> L[engine_client]
  E --> C
  E --> D
  E --> R[engine_render]
  R --> D
  B[engine_capture] --> R
  B --> C
  B --> D
  L --> C
  M[engine_agent] --> L
  M --> C
  K[engine_cli] --> L
  K --> C
```

### Destino das responsabilidades conceituais

- **engine_core** contém math (convenções e glam), ecs (hecs e IDs), scene (árvore, componentes, referências) e recursos nativos. engine_math, engine_ecs e engine_scene ficam internos. Separar só se outro consumidor exigir distribuição sem o mundo.
- **engine_commands** fica em authoring. Tipos externos vivem em contracts. **engine_assets** começa como catálogo de autoria, referências nativas no core e cache de GPU no render. Extrair biblioteca de importação quando editor e empacotador compartilharem pipeline de conversão.
- **engine_input** começa no editor. Extrair ações independentes da janela ao surgir o player. **engine_runtime** começa como fases explícitas do core chamadas pelo aplicativo. Criar composição própria com Play ou player, mantendo simulação separada de autoria.
- **engine_physics, engine_audio, engine_animation, engine_scripting** ficam ausentes na 0.1. Quando necessários, integrar por sistemas sobre dados do runtime. Física em ticks fixos, animação antes da extração, áudio por eventos e scripts por capacidades. Criar crates quando bibliotecas externas, isolamento ou consumidores exigirem.
- **engine_plugins** começa como registro interno de provedores de autoria. **engine_diagnostics** distribui tipos de diagnóstico em contracts e coleta nos executáveis. Extrair coletor compartilhado apenas com repetição real. Editor, render, agent e CLI seguem a tabela.

## Catálogo dos 22 sistemas

Cada linha explicita dono e estado, superfície oferecida aos consumidores, dependências diretas permitidas e proibidas, ciclo, teste, evolução e limite. Nomes de módulos na coluna de dependências obedecem ao grafo acima. Interfaces internas permanecem privadas ao processo. Operações de autoria atravessam o registro.

### Domínio e recursos

| Sistema e responsabilidade | Dados controlados | Interfaces oferecidas | Pode usar | Não pode usar | Ciclo de vida | Teste decisivo | Evolução | Limite 0.1 |
|---|---|---|---|---|---|---|---|---|
| 01 Lifecycle — host coordena projeto | Trava, sessão, fase, clientes | project.create/open/inspect/close | Armazenamento, autoria, SO | GUI, GPU | Abrir, recuperar, servir, drenar, fechar | Dupla abertura e queda de cliente | Mais políticas de inatividade | Um host por raiz local |
| 02 Loop — aplicativos ordenam fases | Fila de entrada, relógio, quadro pendente | Eventos de janela e avanço lógico explícito | Relógio monotônico, cliente, render no editor | Host dependente de redraw | Acordar por evento, atualizar, aguardar | Sem janela, minimizar, restaurar e perder foco | Tick fixo separado da apresentação | Sem Play |
| 03 ECS — core guarda componentes | World, mapas UUID e handle | Consulta tipada, aplicar plano, resolver ID | hecs, math | DTOs públicos, IPC, GPU | Alocar após validação, alterar, remover | Reusar slot sem ressuscitar handle antigo | Medir Shipyard se composição dominar | Escritor serial |
| 04 Recursos — controlar vida útil por dono | Serviços da sessão, referências, quotas e gerações | Adquirir, consultar estado, liberar | Ownership Rust, contadores, orçamento | Localizador global mutável, handles persistidos | Criar por demanda, compartilhar, retirar após último uso | Cancelamento e falha parcial sem vazamento | Evicção por pressão medida | Sem streaming |
| 05 Assets — resolver conteúdo compartilhado | ID, tipo, versão, origem e material | asset.inspect, material.set, resolver primitiva | Catálogo, contratos e referências do domínio | Ler caminho arbitrário, criar GPU no core | Registrar cubo e plano, referenciar, invalidar dependentes | Duas entidades compartilham malha e mantêm poses distintas | Hash, licença, importação e cache regenerável | Sem GLB ou importador geral |
| 06 Grafo de cena — manter estrutura | Raízes, pai opcional, índice de filhos e referências | scene.list, entity.create/delete/reparent | UUID, ECS e invariantes | Índice de UI como identidade | Construir, validar grafo final, publicar índices | Ciclo, órfão, exclusão referenciada e Undo | Particionamento após medir tamanho | Floresta sem múltiplos pais |
| 07 Transformações — derivar poses | TRS local, globais derivadas, raízes sujas | component.update, consulta global e limites | glam, hierarquia | GPU, serializar matriz derivada | Marcar subárvore, propagar pai antes de filho | Escala negativa, não uniforme e reparent | Paralelizar subárvores independentes | Reparent preserva local, global pode ter cisalhamento |

### Autoria e execução

| Sistema e responsabilidade | Dados controlados | Interfaces oferecidas | Pode usar | Não pode usar | Ciclo de vida | Teste decisivo | Evolução | Limite 0.1 |
|---|---|---|---|---|---|---|---|---|
| 08 Registro — ligar contrato a executor | IDs, versões, schemas, efeitos e capacidades | operation.list/describe, schema.get | Contracts, provedores tipados | SDK MCP, widgets | Compor, validar, congelar, filtrar por sessão | Duplicata ou descritor incompleto falha | Novas versões lado a lado se necessário | Sem recarga dinâmica |
| 09 Eventos — distribuir fatos confirmados | Sequência, revisão, assinatura e fila limitada | Assinar, consultar deltas, cancelar | Commits e projeções autorizadas | Mutação reentrante, eventos provisórios públicos | Publicar após commit, filtrar, expirar | Lacuna, cliente lento e revogação | Coalescer deltas compatíveis | Sem garantia de entrega única |
| 10 Consultas — ler visão coerente | Filtros, cursor e revisão observada | scene.list, entity.get, component.get | Índices, política e leituras tipadas | Escrita, cursor reutilizado entre identidades | Autorizar, ler, projetar, paginar | Revisão muda entre páginas e pai oculto | Índice espacial se busca dominar | Cursor inválido exige recomeço |
| 11 Reflexão — expor propriedades | Descritores, unidades, padrões e conversores | component.describe/list_types/validate | Tipos públicos, adaptadores específicos | TypeId público, JSON no laço nativo | Registrar no início e resolver por ID estável | Atualizar Y preservando X, Z e rotação | Gerar adaptadores se houver repetição | Apenas tipos registrados |
| 12 Serialização — gravar e recuperar | Documento, versões, hashes, snapshots e journal | project.save, scene.load, recuperação local | DTOs, migrações, armazenamento do host | Handles ECS, segredos em JSON, widgets | Ler em temporário, validar, trocar, compactar | Divergência Git, disco cheio e versão futura | Separar cenas se conflitos justificarem | Um project.json por projeto |
| 13 Histórico — reverter com proteção | Inversas, autoria, topo, barreira e retenção | history.read/preview/undo/redo | Transações e permissões | Escrita direta, pular terceiros | Empilhar por lote, reverter, refazer, expirar | Redo após nova edição, permissão revogada | Undo seletivo por métricas de bloqueio | Linear, 1.000 entradas ou 64 MiB inicialmente |
| 14 Transações — confirmar intenções | Revisão, recibos, lote temporário e diferenças | changes.preview/apply | Registro, core, política, porta durável | Chamadas externas no lote, copiar mundo inteiro | Preparar, revalidar, persistir, aplicar, publicar | Última operação inválida e resposta perdida | Pré-condições granulares compatíveis | Revisão global estrita |
| 15 Agendador — limitar trabalhos | Fila, estado, dono, cancelamento e prazo | job.status/cancel, progresso | Entradas imutáveis, filas limitadas | Empréstimo do World em worker, esperar GPU no escritor | Aceitar, executar, concluir ou cancelar | Fila cheia e conclusão tardia | Pool limitado se saturação comprovada | Sem DAG geral ou tarefas distribuídas |

### Fronteiras externas

| Sistema e responsabilidade | Dados controlados | Interfaces oferecidas | Pode usar | Não pode usar | Ciclo de vida | Teste decisivo | Evolução | Limite 0.1 |
|---|---|---|---|---|---|---|---|---|
| 16 Render — desenhar projeção | Device, filas, pipelines, buffers e alvos | render.info, desenhar, capturar | draw, wgpu e superfície fornecida | hecs, host, edição do mundo | Inicializar, preparar, submeter, retirar | Profundidade, resize, perda de dispositivo | Backend adicional sob mesma entrada | DX12 primeiro, Vulkan quando disponível |
| 17 Plataforma — adaptar SO | Janela, eventos, relógio, trava, transporte e cofre nos donos respectivos | Criar superfície, ler eventos, bloquear raiz, conectar | winit no editor, SO nas bordas | API Windows no domínio, trait universal de SO | Adquirir e liberar junto ao aplicativo | DPI, perda de foco, junction e desconexão | Novo adaptador por plataforma real | Windows x64 MSVC |
| 18 Plugins — integrar extensões | Namespaces, versão e provedores confiáveis | Registrar descritor, executor, validação e testes | Contratos e portas de autoria | DLL arbitrária, bypass da política | Compor antes do congelamento | Colisão de ID e capacidade insuficiente | Avaliar sandbox e compatibilidade antes de código externo | Somente módulos compilados |
| 19 Headless — executar sem janela | Contexto virtual, pedido e artefato temporário | camera.frame, viewport.capture, consultas | Host lógico e binário auxiliar isolado | Editor obrigatório, GPU para consultas | Abrir contexto, solicitar captura, liberar | Sem adaptador, timeout e revisão errada | Reutilizar worker se custo de partida justificar | Sem fallback visual garantido |
| 20 IA — adaptar clientes | Sessão, negociação, correlação e contexto | engine.describe, CLI JSON, MCP stdio | Cliente comum, contratos autorizados | Chaves de modelo, acesso direto ao mundo | Autenticar, descobrir, agir, verificar, desconectar | Mesmo cenário sem modelo em CLI e MCP | Novos protocolos por adaptador | Somente comunicação local |
| 21 Diagnóstico — explicar e medir | Spans, contadores, amostras e auditoria separada | logs.read, metrics.read, render.info | Instrumentação local, correlação | Segredos, telemetria externa obrigatória | Iniciar cedo, medir, agregar, drenar | Carga com fila cheia, filtros e sigilo | Profiling detalhado sob demanda | Sem backend remoto |
| 22 Erros — comunicar falhas recuperáveis | Causa interna, código estável e campos seguros | error.describe e resultado estruturado | Result, Option, tradução na fronteira | Pânico recuperável, expor stack ou caminho privado | Capturar, contextualizar, sanitizar e retornar | Mesma falha em editor, CLI e MCP | Códigos adicionais versionados | Causa interna não é contrato público |

## Cenas simultâneas e efeitos indiretos

O projeto mantém em memória um mundo por cena na 0.1, um catálogo compartilhado, uma revisão e um histórico globais. UUIDs são únicos no projeto. Parentesco só dentro da mesma cena. Ao abrir o projeto, carregar e validar todas as cenas antes de publicar a sessão. Medir o custo agregado de abertura antes de considerar carregamento sob demanda.

A cena ativa pertence ao contexto. A operação scene.load na API significa ativar uma cena já pertencente ao projeto por ID em um contexto autorizado. Não relê arquivos, não descarta edições nem troca a cena de outros clientes. Limpa seleção e prévias daquele contexto, avança sua geração e exige nova projeção. Comandos persistentes indicam a cena explicitamente, sem depender do foco da janela. A troca de contexto não muda revisão, histórico ou estado salvo. Recarga externa é uma operação distinta de recuperação e não pode sobrescrever trabalho pendente. Testar dois contextos em cenas diferentes, troca com prévia aberta, resposta atrasada da cena anterior e persistência de ambas após reinício.

Antes de preview, commit, Undo e Redo, calcular sob autoridade do host o conjunto de efeitos diretos e indiretos sobre os estados anterior e proposto. Incluir descendentes com pose global afetada e consumidores de material em qualquer cena. Exigir autorização para a operação de origem e para afetar cada recurso dependente no respectivo domínio. Isso não exige gravar componentes locais inalterados. Se faltar autoridade, rejeitar o lote inteiro com erro genérico de permissão, sem IDs, contagens ou diferenças protegidas. Não duplicar material implicitamente. Uma alternativa explícita é criar um material próprio autorizado e reassociar apenas os alvos permitidos. Testar pai com filho restrito e material usado em outra cena, incluindo revogação entre prévia e commit. Em toda negação preservar revisão, histórico e conteúdo.

## Fluxos e invariantes de execução

### 2. Frame interativo

```mermaid
flowchart TD
  Wake[Evento ou redraw] --> Input[Coletar entrada e respeitar foco da UI]
  Input --> Inbox[Consumir mensagens autorizadas no orçamento do frame]
  Inbox --> Gap{Base e escopo compatíveis?}
  Gap -->|Não| Reset[Invalidar projeção e solicitar snapshot]
  Reset --> Wait[Aguardar evento]
  Gap -->|Sim| Merge[Aplicar deltas e atualizar índices locais]
  Merge --> UI[Inspector e gizmos produzem intenções]
  UI -->|Ao confirmar| Send[Enfileirar comando sem bloquear o frame]
  UI --> View[Atualizar câmera e prévia local]
  View --> Size{Área física positiva?}
  Size -->|Não| Wait
  Size -->|Sim| Draw[Preparar recursos e desenhar cena]
  Draw --> Overlay[Sobrepor UI e apresentar]
  Overlay --> Wait
  Wait --> Wake
```

O host acorda por pedidos, timers e conclusões de tarefas, mesmo sem redraw. Durante abertura obtém a trava por raiz canônica, verifica base, recupera recibos e mundo, reconstrói índices e só então admite comandos. Sem clientes nem tarefas por 60 s, fecha admissão, drena commits, sincroniza metadados e libera a trava por último. Revalidar ociosidade ao entrar em drenagem. Se um cliente chegar durante fechamento ele tenta reconectar com limite, sem assumir a escrita.

Navegação usa tempo monotônico, deltas de entrada e pose numerada. Teclas capturadas pelo Inspector não movimentam câmera. Seleção por raio usa projeção autorizada e distância global. Gizmos e Inspector preparam alterações com a revisão de início. Escape descarta. Soltar envia uma transação. Em conflito, exibir valores anteriores, atuais e propostos. A prévia não substitui a revisão confirmada.

### 3. Comando persistente

```mermaid
flowchart TD
  In[Pedido com ID e revisão] --> Auth{Envelope e acesso válidos?}
  Auth -->|Não| Err[Erro estruturado e sanitizado]
  Auth -->|Sim| Key{Recibo no escopo?}
  Key -->|Conteúdo divergente ou janela expirada| Err
  Key -->|Mesmo conteúdo| Reply[Reautorizar resultado e responder]
  Key -->|Novo| Check{Revisão atual?}
  Check -->|Não| Conflict[Conflito com deltas visíveis]
  Check -->|Sim| Plan[Preparar dados tocados e validar grafo final]
  Plan -->|Inválido| Err
  Plan -->|Prévia| Preview[Retornar diferenças sem gravar]
  Plan -->|Aplicar| Lock{Escritor revalida direitos, ID e revisão}
  Lock -->|Falha| Recheck[Resolver duplicação, negação ou conflito]
  Lock -->|Válido| Disk[Persistir delta, recibo, revisão e histórico]
  Disk -->|Falha comprovada antes do commit| Err
  Disk -->|Resultado incerto| Recover[Parar publicação e recuperar pelo journal]
  Disk -->|Durável| Apply[Aplicar plano no mundo e atualizar índices]
  Apply -->|Falha| Recover
  Apply -->|Sucesso| Pub[Publicar revisão e eventos]
  Pub --> Reply
```

Chave de repetição por projeto, principal, janela de 24 h inicialmente e request_id. Conteúdo canônico inclui versão e pré-condições. Comparar antes da revisão, revalidar no escritor. Sem diferença, gravar recibo sem incrementar revisão ou invalidar redo. Consultas e prévias não consomem histórico. Após falha de entrega repetir o mesmo pedido. Após conflito confirmado, reler e recalcular com novo ID no máximo duas vezes em cinco segundos. Se não houver base suficiente, reconciliar antes de nova escrita.

O escritor não publica um segundo resultado durante recuperação. Consultas veem a última revisão publicada inteira ou aguardam uma nova leitura. Nenhuma referência emprestada do ECS atravessa espera. O custo do flush integra a latência de confirmação. Não ocultar esse custo com confirmação antecipada. Tarefas recebem entradas próprias, revisão e capacidade limitada. Uma conclusão que pretende escrever volta ao coordenador como comando validado. Cancelamento impede etapas futuras e preserva resultados já confirmados.

Eventos de projeto usam revisão base e final. Eventos de sessão, contexto e progresso têm sequências próprias. O consumidor ignora duplicatas, detecta lacunas e pede deltas ou snapshot. Registrar a assinatura e o ponto de corte do snapshot sob a mesma ordem do escritor. Enfileirar revisões posteriores durante a transferência. Fila cheia invalida a assinatura incremental. Uma nova escrita sem espaço de admissão recebe erro de sobrecarga antes de executar. Nunca descartar commits para liberar espaço.

### 4. Comunicação entre IA e engine

```mermaid
sequenceDiagram
  participant I as Agente ou teste offline
  participant M as Adaptador MCP
  participant C as Cliente tipado
  participant H as Host
  participant A as Autoria
  participant G as Captura opcional
  I->>M: Inicializar e descobrir ferramentas
  M->>C: Abrir sessão e contexto virtual
  C->>H: Autenticar no projeto
  H-->>C: Sessão e capacidades autorizadas
  C-->>M: Catálogo filtrado
  M-->>I: Operações disponíveis
  I->>M: Solicitar alteração
  M->>C: Contrato versionado
  C->>H: ID, revisão e intenção
  H->>A: Validar e coordenar transação
  A-->>H: Recibo ou conflito
  H-->>C: Resultado autorizado
  C-->>M: Resultado tipado
  M-->>I: Evidência ou erro
  opt Verificação visual após sucesso
    I->>M: Capturar revisão e pose
    M->>C: Pedido de inspeção
    C->>H: Validar contexto
    H->>G: Dados filtrados e perfil de imagem
    G-->>H: Artefato ou diagnóstico
    H-->>C: Revalidar acesso na entrega
    C-->>M: Referência e metadados
    M-->>I: Evidência verificável
  end
```

O cliente é biblioteca no processo do adaptador. CLI e editor entram diretamente por ele. O host deriva autoria da credencial e limita a operação à interseção de direitos do principal, projeto, recurso e contexto. Alteração de concessões invalida cursores, caches e trabalhos de entrega, inclusive imagens em trânsito. Dados de câmera compartilhada nunca ampliam acesso. MCP reserva stdout para protocolo. Logs locais usam stderr e filtros por identidade. Nenhuma ferramenta genérica de shell ou acesso irrestrito a arquivos.

Correlacionar pedido, tarefa, transação, revisão, contexto e quadro quando existirem. Medir espera de fila, validação, sincronização durável, aplicação, extração, transferência, tempo de quadro, readback e codificação separadamente. Limitar cardinalidade de métricas e repetição de logs. Auditoria durável tem retenção distinta dos spans descartáveis. Expor código, campo, recuperação possível e revisão autorizada. Distinguir indisponibilidade temporária, conflito, negação, entrada inválida e estado de commit desconhecido.

### 5. Vida de uma entidade

```mermaid
stateDiagram-v2
  [*] --> Ausente
  Ausente --> Preparada: Reservar UUID no lote
  Preparada --> Ausente: Cancelar ou rejeitar
  Preparada --> Ativa: Commit e materialização
  Ativa --> Ativa: Atualizar ou reparentar
  Ativa --> Ativa: Rejeitar remoção com dependentes
  Ativa --> Removida: Commit remove índices e handle
  Removida --> Ativa: Undo válido restaura UUID e referências
  Removida --> [*]: Inversa expirada
```

Removida é uma condição do histórico, não uma entidade viva. A criação não reutiliza UUID anteriormente atribuído a outra identidade. O ECS pode reciclar slots. Após Undo, resolver novamente UUIDs e invalidar seleção, índices e recursos associados ao handle antigo. Em um lote, validar relações no estado final antes de publicar. Exclusão não tem cascata implícita.

Sistema destro, metros, segundos, Y acima, câmera local olhando para −Z. TRS local em ordem translação × rotação × escala, quaternion XYZW normalizado. Global = global do pai × local. Rejeitar números não finitos, quaternion degenerado e escala nula. Propagar iterativamente a partir das raízes sujas sem repetir descendentes. Manter matriz global completa para não perder cisalhamento. Para normais usar inversa transposta e tratar inversão de orientação. Sem direito à cadeia de pais, negar pose global. Sem acesso a todas as entradas visuais, omitir objeto, sombras, seleção espacial e oclusão.

### 6. Vida de recursos gráficos

```mermaid
flowchart TD
  Desc[Descritor autorizado e versão do conteúdo] --> Cache{Existe na geração atual?}
  Cache -->|Não| Upload[Preparar CPU e enviar à GPU]
  Cache -->|Sim| Ready[Recurso compartilhável]
  Upload --> Ready
  Ready --> Use[Referenciar no quadro e submeter]
  Use --> Live{Ainda necessário?}
  Live -->|Sim| Ready
  Live -->|Não| Retire[Retirar do cache e aguardar último uso]
  Retire --> Free[Liberar recursos e registros]
  Use -->|Perda de dispositivo| Lost[Invalidar geração e capturas pendentes]
  Lost --> Rebuild{Recuperação limitada possível?}
  Rebuild -->|Sim| Desc
  Rebuild -->|Não| Fail[Diagnóstico sem interromper autoria]
```

Separar ID do asset, versão de conteúdo e geração do dispositivo. Invalidar somente recursos afetados. Compartilhar uma malha entre instâncias. Redimensionar cor e profundidade juntas, retirando registro de UI antigo. Reconfigurar superfície desatualizada depois de liberar o quadro. Timeout pula apresentação. Na perda do dispositivo, descartar handles inválidos sem aguardar sinal impossível.

Capturas usam textura fora da tela, leitura assíncrona sob demanda, remoção de padding e conversão de canais. Registrar PNG, resolução, pose, revisão, quadro, perfil, backend e adaptador. Revisão mínima pode produzir imagem posterior identificada. Teste de regressão exige revisão exata ou erro. Sem adaptador, retornar indisponibilidade gráfica sem degradar consultas lógicas.

## Verificação e evolução

Valem os testes, orçamentos e doze passos da [seção 20 do design aprovado](2027-01-01-engine-3d-ai-native-design.md). Nenhum valor abaixo representa medição realizada.

| Marco | Prova de fronteira adicional | Meta de referência |
|---|---|---|
| A1 | Inspecionar dependências de produção e compilar core sem janela, GPU, IPC ou SDK. Testar ordem lógica em mundos equivalentes com ordens físicas distintas. | Consulta e extração de 1.000 cubos P95 ≤ 2 ms. Em A1 medir extração tipada para lista CPU de teste, em A3 repetir com draw. |
| A2 | Host, CLI e MCP sem editor. Derrubar processo antes e depois de confirmar. Saturar uma assinatura sem perder commits. | Commit unitário durável P95 ≤ 25 ms. Recuperar 1.000 entidades e 1.000 deltas em até 2 s. |
| A3 | Executar auxiliar sem janela e negar acesso durante captura. Comparar cubo e plataforma entre perfis equivalentes. | PNG quente 1080p P95 ≤ 500 ms. Medir partida fria separadamente. |
| B1 | Rodar aceitação completa, desconectar editor durante tarefa e validar recuperação de viewport após lacuna. | 1.000 cubos 1080p sem VSync, P95 ≤ 16,67 ms ou ≤ 25 ms com captura por segundo. |

A CI deve inspecionar dependências normais resolvidas e features por alvo mínimo além do build agregado. Verificar que render como biblioteca não depende de core nem de contracts e que nenhuma cadeia de core chega a wgpu, winit, egui ou MCP. Exercitar builds CLI sem SDK e player mínimo quando este existir. Comparar schema publicado com DTOs e comandos registrados com ações do editor. Qualquer dependência inversa requer revisão de arquitetura.

Decisões ainda abertas abrangem transporte e autenticação concretos, cofre, bibliotecas de schema, SDK MCP, backend do journal e limites de filas. Medir pressão, bytes por revisão, memória e latência antes de adicionar memória compartilhada, pools, render graph ou um servidor gráfico permanente. Só criar novo backend gráfico quando o atual falhar em plataforma ou carga definida. Para aprovar a mudança, reproduzir a cena de referência, verificar permissões e comparar o mesmo orçamento.
