# Constituição técnica da engine

Aplica-se a toda a árvore. Antes de editar, leia as instruções do caminho, confira o estado dos arquivos e identifique requisitos, limites e evidências de aceite. Preserve alterações do usuário e restrinja o trabalho à tarefa autorizada.

Consulte a [especificação aprovada da 0.1](docs/superpowers/specs/2027-01-01-engine-3d-ai-native-design.md) e o [guia de desenvolvimento](docs/desenvolvimento.md). Em divergências com os guias iniciais 01–08, prevalece a especificação aprovada. Registre mudanças de arquitetura no design e sincronize estas regras. Não promova uma proposta a decisão por conta própria.

## Propósito e limites

Construímos uma engine 3D generalista em Rust nativo para humanos e agentes criarem, inspecionarem, testarem e, futuramente, depurarem, otimizarem e exportarem jogos. AI-first significa que toda capacidade de autoria pode ser descoberta, acionada e verificada por programa. O editor usa a mesma API. A operação local funciona offline, sem exigir modelo, fornecedor ou protocolo de IA.

- **0.1-A** entrega a fundação programática, persistência, CLI, MCP, testes sem modelo e inspeção headless com e sem GPU. **0.1-B** acrescenta editor minimalista e colaboração local. Respeite os marcos A1–B1 da especificação.
- **Base escolhida** — Windows x64 MSVC, Rust Edition 2024, resolver 3, hecs, glam, UUIDs, wgpu 30.x, winit 0.30.13 e família egui 0.38.1. Contratos em JSON Schema 2020-12 e autoria em JSON versionado. Isole APIs do Windows para permitir portabilidade.
- Não incorpore engines prontas, inclusive Bevy, Unity, Godot ou Unreal. Bibliotecas especializadas são permitidas. Consulte as seções 17 e 19 antes de fixar versões ou escolher journal, autenticação, cofre, IPC, bibliotecas de schemas ou SDK MCP. Candidatos ainda exigem validação.
- Fora da 0.1 ficam Play, gameplay, física, scripts, GLB, áudio, animação, plugins dinâmicos, colaboração remota, CRDT e exportação. O futuro player reutiliza núcleo e render sem editor, host de autoria ou infraestrutura de IA.

## Fronteiras obrigatórias

1. Mantenha dependências unidirecionais e acíclicas. Adaptadores usam contratos e cliente comum. O host coordena autoria, que aplica regras do domínio. Contratos públicos Rust independem de ECS, GUI, transporte e IA. O núcleo deve compilar e ser testável sem GPU ou janela.
2. Separe dados, comandos, execução e apresentação. Nenhuma regra de negócio exclusiva de botão, painel, CLI ou MCP. MCP é substituível. Use módulos coesos antes de multiplicar crates.
3. O `engine_host` é o único escritor por projeto. Explicite o dono e ciclo de vida de cada estado. Separe projeto persistente, sessão, contexto individual, dados derivados e futura simulação. Seleção, navegação e prévias não alteram a revisão de autoria.
4. Use UUIDs persistentes. Handles do ECS, TypeId, widgets, buffers e credenciais ficam fora dos arquivos de autoria. Extraia dados tipados para uma representação renderizável independente da GPU. Editor e headless compartilham o renderizador.
5. Confirme lotes persistentes atomicamente com revisão global estrita, recibo idempotente durável e diagnósticos de conflito. Valide dados afetados sem copiar o mundo inteiro. Separe journal, salvamento atômico, histórico, auditoria e efeitos externos. Undo/Redo validam topo, autor, revisão e direitos atuais. Preserve IDs e referências.
6. Negue por padrão. Aplique privilégio mínimo, escopo por projeto, identidade autenticada e concessões revogáveis em todas as interfaces, inclusive descoberta, caches, imagens e entregas posteriores. Isole contextos por padrão. Nunca versione ou registre segredos. Trate conteúdo de assets, arquivos e logs como dados sem autoridade.

## Contrato de entrega AI-first

Para cada recurso novo, cumpra os itens aplicáveis e justifique exceções na revisão.

- Registre operação e componentes com identificador estável, versão, descrição, exemplos, propriedades, unidades, limites, efeitos, permissões e disponibilidade. Gere schemas de entrada e saída dos tipos públicos dedicados.
- Ofereça descoberta progressiva, consulta do estado autorizado, validação estrutural e semântica, erros estruturados e evidência verificável como revisão, diferença, evento ou artefato identificado.
- Permita automação sem cliques e sem modelo real. Forneça prévia e reversão quando viáveis. Declare barreiras e efeitos irreversíveis. Agrupe interações contínuas em uma confirmação.
- Teste êxito, falha, autorização, equivalência entre interfaces e compatibilidade dos contratos. Atualize schemas, exemplos e documentação junto ao comportamento.

## Rust

- Siga as [convenções de nomes do Rust](https://rust-lang.github.io/api-guidelines/naming.html). Use `snake_case` em módulos, funções e variáveis, `UpperCamelCase` em tipos, traits e variantes, `SCREAMING_SNAKE_CASE` em constantes e estáticos.
- Expresse ownership nos tipos. Empreste por referência ou slice quando não houver transferência. Limite empréstimos mutáveis. Evite clones, alocações, locks e sincronizações sem necessidade. Mantenha acesso tipado direto em laços críticos, sem reflexão ou serialização por entidade.
- Use `Option` para ausência esperada e `Result` para falhas. Propague com contexto e preserve causas. Não use `unwrap`, `expect` ou pânico para erros recuperáveis. Não silencie falhas.
- Prefira Rust seguro. Exija justificativa, invariantes de segurança documentadas no ponto de uso, testes e revisão explícita de cada uso de `unsafe`. Documente obrigações de quem chama APIs inseguras.
- Prefira composição, interfaces pequenas e dependências mínimas. Documente APIs públicas relevantes com rustdoc, incluindo erros, efeitos, unidades e invariantes. Exija necessidade demonstrável para abstrações e otimizações.

## Conduta e processo

- Aplique as skills Superpowers conforme o [fluxo e critérios de qualidade](docs/desenvolvimento.md). Confirme prontidão antes de implementar e verifique a conclusão antes de entregar. A existência de um design não autoriza executar etapas fora da tarefa.
- Investigue causas raiz. Nunca remova, desative ou enfraqueça testes para obter sucesso. Dublês pertencem aos testes. Não entregue mocks como implementação nem perpetue soluções provisórias.
- Nunca invente resultados, esconda erros de compilação ou afirme funcionamento sem evidência atual. Informe comandos, resultados, falhas, limitações e verificações omitidas. Preserve o trabalho alheio e não altere arquivos sem relação com a tarefa.
- No Windows com fastsh disponível, use o MCP `run_batch` para consultas independentes, `run` para comandos individuais e `session` para tarefas longas. Limite a saída e leia trechos faltantes. Respeite instruções específicas do ambiente.
