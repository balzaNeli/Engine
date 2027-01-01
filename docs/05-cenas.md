# Cenas, assets e Blender

## Contrato persistente

Usar JSON legível com [Serde](https://serde.rs/attributes.html). O exemplo mostra uma cena mínima. Identificadores são estáveis entre sessões e independentes dos índices temporários do ECS.

```json
{
  "schema_version": 1,
  "entities": [{
    "id": "cube-01",
    "name": "Cubo",
    "parent": null,
    "components": {
      "Transform": { "position": [0, 0.5, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
      "MeshRenderer": { "mesh": "builtin:cube", "material": "builtin:default" }
    }
  }]
}
```

Quaternion em ordem XYZW. Usar metros e segundos. Separar versão do formato de arquivo da revisão de edição. Excluir histórico, dispositivos, buffers e credenciais. Ordenar por ID para facilitar a revisão das alterações feitas por agentes.

Carregar em mundo temporário. Migrar versões conhecidas, rejeitar versões futuras, IDs duplicados, pais ausentes, ciclos e componentes desconhecidos sem apagar dados. Em erro, informar o caminho JSON do campo. Ao salvar, escrever arquivo temporário no mesmo diretório, validar a releitura e substituir o destino preservando uma cópia anterior. Testar falha de gravação.

## Fluxo de assets

1. No Blender, preparar um objeto de referência de 1 m e exportar como GLB com materiais simples. Consultar o [manual do exportador](https://github.com/KhronosGroup/glTF-Blender-IO/blob/main/docs/blender_docs/scene_gltf2.rst).
2. Começar com malhas triangulares estáticas. Ler nós, matrizes, posições, normais, UVs e índices com [gltf](https://docs.rs/gltf/latest/gltf/). Gerar índices sequenciais se ausentes. Respeitar a conversão de eixos já feita pelo exportador.
3. Tratar cor base e emissão como sRGB. Ler normal, rugosidade e metalicidade como dados lineares. Seguir a [especificação glTF](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html).
4. Guardar ID, origem relativa, hash, licença e opções de importação no catálogo. Separar originais de cache regenerável. Reimportar preservando o ID.
5. Expor asset.inspect e asset.import com contagem de triângulos, dimensões e avisos. Recusar referências externas fora do projeto e limitar tamanho decodificado. Uma textura ausente deve gerar aviso e material substituto identificável.

Teste — importar duas instâncias da mesma cadeira, salvar, reabrir e confirmar duas transformações independentes com uma malha compartilhada.
