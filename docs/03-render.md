# Renderização observável pela IA

## Janela e dispositivo

Usar [ApplicationHandler](https://docs.rs/winit/latest/winit/application/trait.ApplicationHandler.html) do winit. Em resumed, criar a janela se necessário. Manter uma referência compartilhada com a superfície. Criar Instance, Surface, Adapter compatível, Device e Queue. Registrar backend, nome do adaptador, limites e formato escolhido em render.info. Testar DX12 e Vulkan separadamente quando disponíveis.

Escolher formato e modo de apresentação anunciados pela [Surface](https://docs.rs/wgpu/latest/wgpu/struct.Surface.html). Redesenhar em RedrawRequested. Quando uma dimensão for zero, suspender o desenho. Ao restaurar, reconfigurar depois de liberar o quadro anterior. Se a superfície ficar desatualizada, reconfigurar. Em timeout, pular o quadro. Em perda persistente, devolver diagnóstico em vez de tentar para sempre.

## Primeiro desenho

1. Limpar a tela e apresentar. Depois desenhar um triângulo para isolar o pipeline.
2. Criar cubo de lado 1 com 24 vértices, normais por face e 36 índices. Definir faces externas em sentido anti-horário. Usar profundidade Depth32Float, limpeza 1 e comparação Less.
3. Usar sistema destro, Y para cima, câmera local olhando para −Z. Começar em (3, 2, 5) olhando para a origem. Usar projeção perspective_rh de glam, profundidade de 0 a 1, FOV vertical de 60° em radianos, planos 0,05 e 500.
4. No vertex shader calcular projeção × visão × modelo × posição. Conferir alinhamento dos uniformes com [WGSL](https://www.w3.org/TR/WGSL/). Começar com cor sólida e depois luz direcional. Para escala não uniforme usar a inversa transposta na normal.
5. Desenhar a grade no plano XZ com interseção entre raio e plano. Descartar raios paralelos e interseções atrás da câmera. Atenuar linhas distantes e respeitar a profundidade dos objetos.

## Viewport e captura

Desenhar em textura de cor com usos RENDER_ATTACHMENT, TEXTURE_BINDING e COPY_SRC. Registrar a textura no [egui-wgpu](https://docs.rs/egui-wgpu/0.38.1/egui_wgpu/). Usar a proporção do painel em pixels físicos. Recriar cor e profundidade juntas ao mudar o tamanho e liberar o registro antigo.

viewport.capture deve funcionar também sem os painéis. Copiar a textura para um buffer de leitura sob demanda, alinhar as linhas conforme wgpu, remover o preenchimento e converter BGRA quando necessário. Retornar PNG, resolução, câmera, número do quadro e revisão desenhada. Esperar a revisão solicitada antes da captura. Sem GPU disponível, informar a limitação e continuar oferecendo consultas da cena.

Teste visual — capturar o cubo, deslocá-lo para a direita da câmera e verificar se o centro da silhueta também se moveu. Uma captura toda da cor de fundo deve falhar.
