# Roadmap da engine 3D

Referência de planejamento de 01/01/2027. **Primeira entrega pendente — [M0, fundação do repositório](superpowers/plans/2027-01-01-m0-fundacao-do-repositorio.md).** Nenhum marco está declarado concluído. Só M0 tem plano de implementação. Planejar o marco seguinte após verificar o anterior e rever as decisões que dependem de evidências.

## Como ler

Os identificadores M desta página passam a orientar novos planos. A1, A2, A3 e B1 continuam sendo critérios cumulativos de aceite do [design 0.1](superpowers/specs/2027-01-01-engine-3d-ai-native-design.md). Os números dos guias originais são históricos. Marcos são entregas demonstráveis, não equivalem a pacotes Cargo nem a sprints. Dependências na tabela são pré-requisitos diretos. A ordem numérica é a sequência de referência.

Seguir [AGENTS.md](../AGENTS.md), [qualidade](desenvolvimento.md), [arquitetura](superpowers/specs/2027-01-01-arquitetura-tecnica-design.md) e [contratos de agentes](superpowers/specs/2027-01-01-agentes-mcp-design.md). A documentação de planejamento distingue metas de resultados. Evidência mínima para fechar qualquer marco inclui revisão identificada, comandos, códigos de saída, casos realmente executados, ambiente, artefatos ou relatório reproduzível e riscos residuais. Uma etapa obrigatória pulada mantém o marco aberto.

### Reconciliação das três numerações

| Numeração desta página | Lista preliminar do pedido | [Roteiro antigo](06-validacao.md) | Motivo da mudança |
|---|---|---|---|
| M0–M2 | M0–M2 | M1 sem janela e parte de M2 | Primeiro provar contratos, mundo e transações em memória. |
| M3 | M9 e parte de M3 | Persistência de M5 | Salvar e recuperar antes de testar repetição de pedidos após queda. |
| M4–M5 | M3 | Parte de M2 | Separar o cliente local do adaptador MCP permite comparar os dois. |
| M6–M9 | M4–M7 | Janela de M1 e M3 | Inicialização, desenho, interação e inspeção são verificáveis separadamente. Transformação lógica já existe em M2. |
| M10 | M8 | M4 | Editor após prova de autoria programática. Encerra a 0.1. |
| M11–M12 | M10–M11 | GLB de M5 e iluminação de M7 | Primitivas, cor e luz simples já existem na 0.1. Aqui entram importação e materiais avançados. |
| M13–M14 | M12–M13 | M6 | Isolar simulação antes de gameplay, scripts e testes de execução. |
| M15–M16 | M14–M15 | Restante de M7 | Animação e áudio precedem o pacote completo de referência. |
| M17–M18 | M16–M17 | Sem equivalente direto | Medições e contratos de extensão começam cedo. Otimizações e plugins completos dependem de necessidade demonstrada. |

## Fundação programática 0.1-A

### M0 — Repositório reproduzível

- **Objetivo e justificativa.** Reproduzir um build mínimo em Windows MSVC e tornar falhas observáveis antes de introduzir dependências.
- **Dependências.** Documentação aprovada, diretório autorizado, Git e toolchain Rust 2024 com linker, rustfmt e Clippy disponíveis na execução.
- **Escopo e entregáveis.** Histórico inicial preservado, workspace com uma biblioteca core sem dependências, lockfile e roteiro local de verificação utilizável em CI. **Fora** ficam lógica da engine, SDK, GPU, instalação e publicação remota.
- **Risco e testes obrigatórios.** Inicializar Git no diretório errado, perder documentos ou ignorar falhas. Conferir raiz, exclusões, conjunto de arquivos, build isolado, controle negativo e cópia limpa.
- **Uso pela IA.** Executar a verificação local e identificar a etapa que falhou. Nenhuma ferramenta da engine é anunciada.
- **Aceite e comprovação.** Em checkout limpo, validação offline retorna zero sem modificar arquivos rastreados. Uma falha induzida em cópia descartável produz saída diferente de zero. Anexar saídas e revisão conforme o plano.

### M1 — Contratos e descoberta em memória

- **Objetivo e justificativa.** Permitir que um cliente descubra capacidades reais antes de criar conteúdo. **Depende de** M0.
- **Escopo e entregáveis.** Acrescentar contracts e authoring. Registro estático, descritores, schemas v1 gerados, consulta filtrada, erros e verificação de compatibilidade dos contratos em CI. **Fora** ficam mundo persistente e transporte.
- **Risco e testes obrigatórios.** Divergência entre Rust e schema, operação duplicada ou oculta exposta. Testar descritor incompleto, versões, entrada inválida, exemplo válido e negação.
- **Uso pela IA.** Cliente de teste em memória consulta engine.describe e operation.describe sem janela.
- **Aceite e comprovação.** Gerar o catálogo duas vezes com a mesma autoridade e comparar a ordem e os schemas. Rejeitar quebra de fixture compatível e demonstrar ocultação com um segundo perfil.

### M2 — Mundo e autoria transacional

- **Objetivo e justificativa.** Criar e modificar cenas verificáveis sem I/O. **Depende de** M1.
- **Escopo e entregáveis.** hecs, UUIDs, TRS, hierarquia, primitivas, reflexão, consultas, preview, lote, recibos e histórico protegido em memória. **Fora** ficam durabilidade entre processos, IPC e GPU.
- **Risco e testes obrigatórios.** Ciclos, colisão de identidade, escala inválida, edição parcial destrutiva e efeitos sobre dependentes ocultos. Testar conflito, Undo/Redo, recuperação de referência e último comando inválido.
- **Uso pela IA.** Cliente de teste cria plataforma, consulta limites, move um eixo e desfaz.
- **Aceite e comprovação.** Topo da plataforma em Y = 0 ± 0,0001 m. Lote inválido preserva revisão e conteúdo. Comparar acessos nativo, refletido e API. Encerrar A1 no checkpoint abaixo.

### M3 — Host local, persistência e recuperação

- **Objetivo e justificativa.** Fazer uma confirmação sobreviver ao reinício. **Depende de** M2.
- **Escopo e entregáveis.** Host por raiz, autoridade local, trava, revisão persistente, salvamento atômico de project.json, journal, recibos, histórico e auditoria separados. **Fora** ficam acesso remoto, importação e escrita por clientes não autenticados.
- **Risco e testes obrigatórios.** Comparar SQLite WAL FULL e redb sob mesma carga antes da escolha. Testar segunda abertura, falha durante commit, Undo, troca e compactação, disco cheio, corrupção, divergência Git e recuperação de base.
- **Uso pela IA.** Harness local autorizado cria, salva, confirma edição adicional e recupera o recibo após interrupção.
- **Aceite e comprovação.** Cópia limpa abre a revisão salva sem journal. Original recupera também a posterior. Repetição não duplica entidades. Registrar resultados de falha e justificar backend segundo [ADR 006](adr/0006-recuperacao.md).

### M4 — Cliente comum e CLI JSON

- **Objetivo e justificativa.** Ter uma referência de automação independente do MCP. **Depende de** M3.
- **Escopo e entregáveis.** Cliente tipado e CLI de pedido único e NDJSON, vínculo autenticado, concessões revogáveis, filtros espaciais, deltas, tarefas e diagnóstico. **Fora** ficam SDK de IA e editor.
- **Risco e testes obrigatórios.** Verificar isolamento de projetos, credenciais, links e junções, rejeição de autoridade forjada, cursor obsoleto, fila cheia e retomada após desconexão.
- **Uso pela IA.** Descobrir recursos, criar uma cena, consultar região e corrigir conflito por nova leitura.
- **Aceite e comprovação.** Reproduzir em processo separado a fixture de M2. Conferir envelopes, códigos de saída e stdout limpo. Confirmar que o build mínimo do cliente não inclui SDK MCP.

### M5 — MCP e equivalência entre clientes

- **Objetivo e justificativa.** Oferecer autoria a agentes externos sem duplicar regras. **Depende de** M4.
- **Escopo e entregáveis.** Binário engine_agent stdio, ferramentas tipadas, recursos, compatibilidade e cliente de ensaio independente. **Fora** ficam rede, serviços de modelo e execução arbitrária.
- **Risco e testes obrigatórios.** Validar SDK antes de fixar versão. Testar pedido direto e server/discover em 2026-07-28, initialize em 2025-11-25, cache privado, cancelamento, revogação, contenção e resposta perdida.
- **Uso pela IA.** Criar, consultar, desfazer, refazer e retomar projeto pelo MCP offline.
- **Aceite e comprovação.** Comparar estados, recibos e erros equivalentes com CLI e biblioteca, normalizando IDs gerados. Registrar transcrições sanitizadas e encerrar A2.

### M6 — Dispositivo e janela de diagnóstico

- **Objetivo e justificativa.** Isolar falhas de plataforma antes de introduzir geometria. **Depende de** M0 e contratos de M1. Executar após A2 na sequência de referência.
- **Escopo e entregáveis.** Inicialização wgpu, relatório do adaptador e superfície winit em exemplo de diagnóstico do render, com dependência de janela restrita ao exemplo. **Fora** ficam painéis, editor de produção e acesso ao ECS.
- **Risco e testes obrigatórios.** Driver incompatível, superfície perdida e tamanho zero. Testar limpeza de quadro, minimizar, restaurar, redimensionar e fechar, DX12 e Vulkan onde disponíveis.
- **Uso pela IA.** Executar diagnóstico local e consultar relatório estruturado de backend, dispositivo e erro.
- **Aceite e comprovação.** Registrar apresentação de quadro antes e após restauração e saída limpa. Sem adaptador, provar erro limitado e funcionamento lógico. Falta de GPU não aprova o teste gráfico.

### M7 — Primeiro desenho 3D

- **Objetivo e justificativa.** Verificar geometria e profundidade independentemente da interação. **Depende de** M2 e M6.
- **Escopo e entregáveis.** Biblioteca draw, extração tipada autorizada, cubo, plano, instâncias, material simples, luz direcional e câmera fixa. **Fora** ficam importador, PBR e navegação livre.
- **Risco e testes obrigatórios.** Layout de buffers, orientação, normais com escala não uniforme ou negativa, clipping e recursos duplicados. Testar ocultação, cor, buffers compartilhados e saída fora da tela em harness.
- **Uso pela IA.** Construir cena de referência e correlacionar limites da cena com estatísticas de desenho.
- **Aceite e comprovação.** Cubos sobrepostos exibem o mais próximo independentemente da ordem. Repetir medição de extração A1 com draw e verificar que a biblioteca render não depende de core ou contracts.

### M8 — Câmera, grade e transformações interativas

- **Objetivo e justificativa.** Tornar o enquadramento determinístico antes de usar imagens como evidência. **Depende de** M5 e M7.
- **Escopo e entregáveis.** Contextos virtuais privados, pose, enquadramento por limites, grade XZ, projeção incremental e atualização de transformações. **Fora** ficam widgets e histórico para navegação.
- **Risco e testes obrigatórios.** Mistura de contextos e revisão defasada. Testar DPI, raios paralelos, objetos atrás da câmera, lacuna de eventos, revogação e pose do pai.
- **Uso pela IA.** Enquadrar uma seleção e inspecionar pose sem deslocar a câmera de outro cliente.
- **Aceite e comprovação.** Dois contextos mantêm poses distintas na mesma cena. Navegação preserva revisão. Delta perdido produz reconstrução equivalente ao snapshot completo.

### M9 — Captura e inspeção visual

- **Objetivo e justificativa.** Fechar o ciclo de autoria headless com evidência visual. **Depende de** M8.
- **Escopo e entregáveis.** Auxiliar gráfico sob demanda, PNG por referência, revisão exata ou mínima, perfil de imagem e verificações internas. **Fora** ficam Play, depth map público, object ID e séries avançadas.
- **Risco e testes obrigatórios.** Captura obsoleta, vazamento visual e espera indefinida. Testar fundo vazio, deslocamento de silhueta, recurso oculto, timeout, acesso revogado em trânsito e ausência de dispositivo.
- **Uso pela IA.** Criar, enquadrar, capturar, editar e recapturar o cubo sem abrir o editor.
- **Aceite e comprovação.** Anexar PNG, metadados e comparação reproduzível por backend. Reiniciar e verificar cena salva. Encerrar A3 e a fundação 0.1-A.

## Autoria colaborativa 0.1-B

### M10 — Editor minimalista e paridade

- **Objetivo e justificativa.** Demonstrar colaboração local sobre a mesma API. **Depende de** M9.
- **Escopo e entregáveis.** Editor com viewport, hierarquia, seleção por raio, Inspector, gizmos TRS, histórico e diagnóstico. **Fora** ficam edição remota, chat integrado obrigatório e regras de autoria exclusivas da UI.
- **Risco e testes obrigatórios.** Arraste concorrente, perda de foco e edição de terceiros. Testar Escape, commit único por gesto, reconexão e conflito sem sobrescrita.
- **Uso pela IA.** Conectar ao projeto aberto, inspecionar seleção compartilhada, alterar a cena e verificar efeito bidirecional.
- **Aceite e comprovação.** Executar sem modelo os doze passos do design aprovado. Cobrir cada ação de autoria por operação registrada e comprovar continuidade ao fechar o editor. Encerrar B1 e 0.1.

## Após a 0.1 — decisões condicionadas a evidências

O escopo de cada marco abaixo é uma fatia demonstrável. Antes de detalhá-lo, validar necessidade, opções, formatos e riscos com a especificação vigente. Não instalar antecipadamente bibliotecas candidatas.

### M11 — Importação de assets

- **Objetivo e justificativa.** Trazer conteúdo real sem perder identidade. **Depende de** M10.
- **Escopo e entregáveis.** Importação GLB estática, catálogo com hash, origem, licença e reimportação. **Fora** ficam animações e streaming.
- **Risco e testes obrigatórios.** Eixos, unidades, referências externas e conteúdo não confiável. Testar malha de 1 m, limites de memória, textura ausente e rejeição de arquivos externos.
- **Uso pela IA.** Importar, consultar avisos, instanciar e verificar dimensões.
- **Aceite e comprovação.** Reabrir duas instâncias com poses distintas e uma malha compartilhada. Reimportar preservando ID e anexar relatório do catálogo.

### M12 — Materiais, shaders e iluminação

- **Objetivo e justificativa.** Avaliar conteúdo importado sob luz controlada. **Depende de** M11.
- **Escopo e entregáveis.** Material metálico-rugoso, luz configurável, sombra de referência e diagnóstico de shader autorizado. **Fora** ficam pós-processamento avançado e iluminação global.
- **Risco e testes obrigatórios.** Conversão linear/sRGB, shader inválido e alteração de material compartilhado sem autorização. Testar referência fosca e metálica, falha de compilação e preservação do estado válido.
- **Uso pela IA.** Ajustar material, validar shader em ambiente limitado e comparar capturas na mesma pose.
- **Aceite e comprovação.** Relatório com parâmetros, imagens por backend e tolerâncias aprovadas antes da medição demonstra diferença intencional e estabilidade do restante da cena.

### M13 — Física e simulação

- **Objetivo e justificativa.** Permitir testes por tick reproduzíveis. **Depende de** M10. M11 e M12 são dispensáveis para a caixa de teste.
- **Escopo e entregáveis.** Play em mundo separado, pausa, passo fixo, colisores, consultas de contato e Stop. **Fora** ficam scripts arbitrários e determinismo binário entre plataformas.
- **Risco e testes obrigatórios.** Vazamento para autoria e tempo dependente do frame. Testar 120 ticks a 1/60 s, repouso, raycast e remoção de corpo.
- **Uso pela IA.** Iniciar pausado, avançar exatamente 120 ticks e inspecionar contatos.
- **Aceite e comprovação.** Registrar poses e velocidades dentro das tolerâncias declaradas pela fixture. Repetir com mesma semente e confirmar autoria inalterada ao parar.

### M14 — Gameplay e scripting controlado

- **Objetivo e justificativa.** Validar um jogo pequeno com entrada reproduzível e correção visual. **Depende de** M12 e M13.
- **Escopo e entregáveis.** Controlador de referência, input gravado, UI mínima do jogo, testes de gameplay e evidências de Play. Scripts e edição de código somente após validar isolamento e aprovações. **Fora** ficam terminal livre e extensões nativas externas.
- **Risco e testes obrigatórios.** Execução indevida, fontes divergentes e imagem enganosa. Testar permissões de escrita e execução separadas, isolamento, input por tick, máscara, profundidade e checkpoint.
- **Uso pela IA.** Reproduzir o cenário Pátio da especificação de agentes, diagnosticar oclusão e corrigir a cena.
- **Aceite e comprovação.** No tick 60, provar visibilidade inferior a 10% antes e pelo menos 95% depois, com geometria, pose e contatos verificados. Registrar testes negativos de sandbox. Sem isolamento, manter scripting desabilitado e o marco pendente.

### M15 — Animação e áudio

- **Objetivo e justificativa.** Sincronizar movimento e som com o relógio do jogo. **Depende de** M11 e M13.
- **Escopo e entregáveis.** Duas fatias verificáveis, pose de clipe em tempo conhecido e reprodução por canal com diagnóstico. **Fora** ficam editor de animação completo e processamento de áudio avançado.
- **Risco e testes obrigatórios.** Interpolação incorreta, deriva e dispositivo ausente. Testar repouso, seek, pausa, ganho e continuação silenciosa.
- **Uso pela IA.** Consultar pose, canal e posição de reprodução em pontos definidos.
- **Aceite e comprovação.** Comparar poses e eventos com a fixture, registrar tolerância temporal e demonstrar execução sem dispositivo de áudio.

### M16 — Player e exportação independente

- **Objetivo e justificativa.** Distribuir o jogo sem ferramentas de desenvolvimento. **Depende de** M14 e M15 para o pacote completo.
- **Escopo e entregáveis.** Player Windows, build isolado, manifesto de arquivos, licenças, hashes e pacote local. **Fora** ficam publicação automática e lojas.
- **Risco e testes obrigatórios.** Dependências ocultas, scripts de build e segredos. Testar permissões distintas, scanner de conteúdo, inicialização, input e desligamento sem acesso à raiz de desenvolvimento.
- **Uso pela IA.** Solicitar build, consultar resultado, empacotar e validar artefato autorizado.
- **Aceite e comprovação.** Executar offline em pasta limpa com espaços. Anexar manifesto e logs. Confirmar ausência de editor, host, SDK de IA e credenciais no pacote.

### M17 — Otimização orientada por profiling

- **Objetivo e justificativa.** Corrigir gargalo comprovado no jogo de referência. **Depende de** M16 para o perfil completo. Regressões anteriores são tratadas no próprio marco.
- **Escopo e entregáveis.** Perfil reproduzível e uma melhoria priorizada por medição. **Fora** ficam reescritas especulativas e paralelismo sem ganho.
- **Risco e testes obrigatórios.** Ruído e regressão semântica. Comparar cargas idênticas, memória, tempo de frame, latência, imagens e estado lógico.
- **Uso pela IA.** Consultar métricas, localizar custo dominante e avaliar hipótese com resultados pareados.
- **Aceite e comprovação.** Fixar meta antes da intervenção e publicar séries antes/depois conforme o guia. Se não houver gargalo demonstrado, registrar decisão de adiar a otimização sem reivindicar ganho.

### M18 — Extensibilidade e plugins

- **Objetivo e justificativa.** Validar extensão por terceiro quando existir uma necessidade que o registro estático não atenda. **Depende de** M10, consumidor concreto e revisão de segurança. Exigir M16 se afetar distribuição.
- **Escopo e entregáveis.** Extensão de referência versionada, descoberta, isolamento e política de compatibilidade. **Fora** ficam marketplace e ABI universal presumida.
- **Risco e testes obrigatórios.** Colisão de IDs, incompatibilidade e escalada de privilégios. Testar carga, recusa segura, revogação e indisponibilidade mantendo dados do projeto.
- **Uso pela IA.** Descobrir extensão permitida, consultar contrato e verificar efeito pela API comum.
- **Aceite e comprovação.** Provar que o mesmo recurso funciona por editor e automação, sem acesso fora do escopo. Sem caso concreto, manter este marco condicional e preservar o registro compilado.

## Checkpoints cumulativos de revisão

| Fechamento | Revisão arquitetural | Qualidade e evidência bloqueante |
|---|---|---|
| M0 | Raiz correta, core sem dependências e sem código de domínio artificial | Verificação negativa e positiva em cópia limpa, documentação preservada |
| M2 · A1 | [Fronteiras](adr/0001-fronteiras.md), [mundo](adr/0002-mundo.md) e [extensões](adr/0005-extensoes.md). Três bibliotecas, tipos públicos separados do ECS | Consulta e extração CPU de 1.000 cubos P95 ≤ 2 ms, sem alocação por entidade no laço aquecido. Cobrir contratos e comparar hecs com alternativa segundo a seção 20 |
| M5 · A2 | [Escritor único](adr/0003-coordenacao.md) e recuperação. Confirmar backend, IPC e cofre com evidências | Commit durável unitário P95 ≤ 25 ms. Recuperar 1.000 entidades e 1.000 deltas em até 2 s. Contenção com 1, 2, 4 e 8 agentes. Zero perda de confirmação ou duplicação nos cenários cobertos |
| M9 · A3 | [Projeção autorizada](adr/0004-projecao.md). Render isolado do ECS, consultas sem GPU | Captura quente 1080p P95 ≤ 500 ms. IoU ≥ 0,99 e erro RGB médio ≤ 2/255 contra referência equivalente por backend. Registrar custo frio separado |
| M10 · B1 | Paridade, segurança e oito pacotes previstos ou desvio justificado em ADR | 1.000 cubos 1080p sem VSync, P95 ≤ 16,67 ms sem captura e ≤ 25 ms com uma captura/s. Doze passos completos |
| M14 e M16 | Isolamento de execução, separação de permissões e independência do player | Relatório do Pátio e pacote offline validado. Aprovação de build não concede publicação |
| M17 e M18 | Reavaliar necessidade e custo de manutenção antes de ampliar a arquitetura | Aceitar por medição ou documentar adiamento. Não marcar implementação adiada como entregue |

Para todo benchmark, usar o [protocolo de qualidade](desenvolvimento.md) e a seção 20 do design aprovado. Hardware de referência e limiares ainda não definidos devem ser registrados antes da comparação. Os números são metas. Falta de GPU permite validar os caminhos lógicos, sem fechar os marcos gráficos. Cada plano futuro deve incluir testes de regressão dos contratos que já estiverem publicados.
