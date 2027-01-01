# Do editor ao jogo independente

## Simulação e gameplay

Ao iniciar Play, copiar a cena editável para outro mundo. Pausar mantém a câmera do editor ativa. simulation.step avança um número exato de ticks em pausa. Stop descarta o mundo de execução, exceto alterações escolhidas em uma prévia explícita.

Usar [Rapier3D](https://rapier.rs/docs/user_guides/rust/integration_parameters/) com passo inicial de 1/60 s. Acumular o tempo real, executar até cinco passos por quadro e registrar excesso descartado em caso de travamento. Interpolar poses apenas para desenho. Para testes por tick, ignorar o relógio real.

- Aplicar entradas e lógica antes da física. Corpos cinemáticos recebem a próxima pose do jogo. Corpos dinâmicos devolvem a pose simulada ao ECS.
- Mapear identificadores de colisores para entidades. Remover os vínculos quando uma entidade for destruída. Processar colisões depois do passo.
- Começar com sistemas Rust compilados junto ao jogo. Para iteração rápida, avaliar Lua com API restrita aos comandos registrados. Distinguir recarregar dados de recompilar código.
- Para NPCs, começar por estados de espera, busca e movimento. Adicionar navegação quando houver obstáculos. Manter a lógica cotidiana do jogo independente de serviços de IA.

## Imagem, animação e som

Evoluir do sombreamento simples para materiais metálico-rugosos, luz direcional e mapas de sombra. Testar com esfera metálica e superfície fosca sob a mesma iluminação. Adicionar HDR e mapeamento de tons antes de bloom. Medir o custo antes de introduzir SSAO, LOD e streaming.

Importar animações glTF por canal, respeitar os modos de interpolação e testar poses em tempos conhecidos. Para skinning, combinar matrizes globais das juntas e inversas da pose de ligação no espaço da malha. Validar a pose de repouso antes de misturar clipes.

Usar [Kira](https://docs.rs/kira/latest/kira/) para efeitos, música e ambiente em canais separados. Atualizar ouvinte pela câmera do jogo. Sem dispositivo de áudio, continuar em modo silencioso com aviso. Expor ao agente ganhos, fontes ativas e posição de reprodução.

## Distribuição Windows

Criar engine_player quando a cena carregar independentemente do editor. Compilar com `cargo build --release --locked -p engine_player`. Empacotar executável, cena inicial, assets referenciados, shaders externos e avisos de licença. Resolver caminhos a partir do pacote. Excluir cache de desenvolvimento, segredos, histórico, ponte MCP e ferramentas de edição por padrão.

Testar em uma pasta nova com espaços no nome, sem acesso ao diretório de desenvolvimento. Abrir o jogo, validar entrada e carregamento, fechar e revisar logs. Gerar manifesto dos arquivos e registrar versão do build. Distribuir apenas recursos com direitos de uso verificados.
