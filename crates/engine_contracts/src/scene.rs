//! Argumentos e resultados das operações de cena, independentes do ECS.
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

// Exige null explícito para desvincular uma entidade.
fn parent<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(d)
}

/// Contrato v1 de `SceneCreate`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct SceneCreate {
    pub id: Option<String>,
    pub name: String,
}

/// Contrato v1 de `SceneDescribe`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct SceneDescribe {
    pub scene_id: String,
}

/// Contrato v1 de `SceneQuery`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct SceneQuery {
    pub scene_id: String,
    #[schemars(range(min = 1, max = 200))]
    pub limit: Option<usize>,
    pub cursor: Option<String>,
}

/// Contrato v1 de `EntityCreate`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct EntityCreate {
    pub scene_id: String,
    pub id: Option<String>,
    pub name: String,
    pub parent: Option<String>,
    pub mesh: Option<Mesh>,
    pub visible: Option<bool>,
    pub transform: Option<TransformPatch>,
}

/// Contrato v1 de `EntityGet`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct EntityGet {
    pub scene_id: String,
    pub entity_id: String,
}

/// Contrato v1 de `EntityDelete`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct EntityDelete {
    pub scene_id: String,
    pub entity_id: String,
}

/// Contrato v1 de `EntityRename`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct EntityRename {
    pub scene_id: String,
    pub entity_id: String,
    pub name: String,
}

/// Contrato v1 de `EntityReparent`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
#[schemars(extend("required" = ["scene_id","entity_id","parent"]))]
pub struct EntityReparent {
    pub scene_id: String,
    pub entity_id: String,
    #[serde(deserialize_with = "parent")]
    #[schemars(extend("type"=["string","null"]))]
    pub parent: Option<String>,
}

/// Contrato v1 de `ComponentAdd`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct ComponentAdd {
    pub scene_id: String,
    pub entity_id: String,
    pub component: String,
    pub value: Value,
}

/// Contrato v1 de `ComponentGet`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct ComponentGet {
    pub scene_id: String,
    pub entity_id: String,
    pub component: String,
}

/// Contrato v1 de `ComponentRemove`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct ComponentRemove {
    pub scene_id: String,
    pub entity_id: String,
    pub component: String,
}

/// Contrato v1 de `ComponentSet`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct ComponentSet {
    pub scene_id: String,
    pub entity_id: String,
    pub component: String,
    pub value: Value,
}

/// Contrato v1 de `TransformSet`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct TransformSet {
    pub scene_id: String,
    pub entity_id: String,
    pub transform: TransformPatch,
}

/// Contrato v1 de `TransformGet`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct TransformGet {
    pub scene_id: String,
    pub entity_id: String,
}

/// Contrato v1 de `History`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct History {
    pub transaction_id: String,
}

/// Contrato v1 de `Batch`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Batch {
    pub scene_id: String,
    #[schemars(length(min = 1, max = 500))]
    #[schemars(with = "Vec<BatchOperation>")]
    pub commands: Vec<Step>,
}

/// Contrato v1 de `Step`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Step {
    pub operation: String,
    pub version: u32,
    pub args: Value,
}

/// Contrato v1 de `Mesh`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Mesh {
    pub mesh: String,
    pub material: String,
}

/// Contrato v1 de `TransformPatch`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct TransformPatch {
    pub position: Option<[f32; 3]>,
    pub rotation: Option<[f32; 4]>,
    pub scale: Option<[f32; 3]>,
}

/// Contrato v1 de `TransformData`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct TransformData {
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

/// Contrato v1 de `SceneSummary`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct SceneSummary {
    pub scene_id: String,
    pub name: String,
    pub count: usize,
}

/// Contrato v1 de `SceneInfo`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct SceneInfo {
    pub scene_id: String,
    pub name: String,
    pub count: usize,
    pub undo: Option<String>,
    pub redo: Option<String>,
}

/// Contrato v1 de `Entity`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Entity {
    pub id: String,
    pub name: String,
    pub parent: Option<String>,
    pub children: Vec<String>,
    pub mesh: Option<Mesh>,
    pub visible: Option<bool>,
    pub transform: TransformData,
    pub global: [f32; 16],
    pub world_bounds: Option<[[f32; 3]; 2]>,
}

/// Contrato v1 de `Transforms`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Transforms {
    pub transform: TransformData,
    pub global: [f32; 16],
    pub world_bounds: Option<[[f32; 3]; 2]>,
}

/// Contrato v1 de `Page`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Page {
    pub entities: Vec<Entity>,
    pub next_cursor: Option<String>,
}

/// Contrato v1 de `ComponentValue`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct ComponentValue {
    pub value: Value,
}

/// Contrato v1 de `Receipt`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Receipt {
    pub scene_id: String,
    pub transaction_id: Option<String>,
    pub created: Vec<String>,
    pub changed: Vec<String>,
}
/// Contrato v1 de `CreateArgs`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct CreateArgs {
    pub id: String,
    pub name: String,
    pub parent: Option<String>,
    pub mesh: Option<Mesh>,
    pub visible: Option<bool>,
    pub transform: Option<TransformPatch>,
}
/// Contrato v1 de `DeleteArgs`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct DeleteArgs {
    pub entity_id: String,
}
/// Contrato v1 de `RenameArgs`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct RenameArgs {
    pub entity_id: String,
    pub name: String,
}
/// Contrato v1 de `ReparentArgs`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
#[schemars(extend("required"=["entity_id","parent"]))]
pub struct ReparentArgs {
    pub entity_id: String,
    #[serde(deserialize_with = "parent")]
    pub parent: Option<String>,
}
/// Contrato v1 de `WriteArgs`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct WriteArgs {
    pub entity_id: String,
    pub component: String,
    pub value: Value,
}
/// Contrato v1 de `RemoveArgs`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct RemoveArgs {
    pub entity_id: String,
    pub component: String,
}
/// Contrato v1 de `TransformArgs`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct TransformArgs {
    pub entity_id: String,
    pub transform: TransformPatch,
}
/// Contrato v1 de `Scenes`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Scenes {
    pub scenes: Vec<SceneSummary>,
    pub undo: Option<String>,
    pub redo: Option<String>,
}
/// Contrato v1 de `PreviewResult`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct PreviewResult {
    pub scene_id: String,
    pub transaction_id: Option<String>,
    pub created: Vec<String>,
    pub changed: Vec<String>,
    pub differences: Vec<Difference>,
    pub warnings: Vec<String>,
}
/// Contrato v1 de `Difference`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Difference {
    pub id: String,
    pub before: Option<LocalRecord>,
    pub after: Option<LocalRecord>,
}
/// Contrato v1 de `LocalRecord`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct LocalRecord {
    pub name: String,
    pub transform: TransformData,
    pub parent: Option<String>,
    pub mesh: Option<Mesh>,
    pub visible: Option<bool>,
}
/// Formas permitidas de um passo no lote da cena. A revisão pertence ao lote.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "operation", deny_unknown_fields)]
#[allow(missing_docs)]
pub enum BatchOperation {
    #[serde(rename = "entity.create")]
    EntityCreate {
        #[schemars(extend("const"=1))]
        version: u32,
        args: CreateArgs,
    },
    #[serde(rename = "entity.delete")]
    EntityDelete {
        #[schemars(extend("const"=1))]
        version: u32,
        args: DeleteArgs,
    },
    #[serde(rename = "entity.rename")]
    EntityRename {
        #[schemars(extend("const"=1))]
        version: u32,
        args: RenameArgs,
    },
    #[serde(rename = "entity.reparent")]
    EntityReparent {
        #[schemars(extend("const"=1))]
        version: u32,
        args: ReparentArgs,
    },
    #[serde(rename = "component.add")]
    ComponentAdd {
        #[schemars(extend("const"=1))]
        version: u32,
        args: WriteArgs,
    },
    #[serde(rename = "component.set")]
    ComponentSet {
        #[schemars(extend("const"=1))]
        version: u32,
        args: WriteArgs,
    },
    #[serde(rename = "component.remove")]
    ComponentRemove {
        #[schemars(extend("const"=1))]
        version: u32,
        args: RemoveArgs,
    },
    #[serde(rename = "transform.set")]
    TransformSet {
        #[schemars(extend("const"=1))]
        version: u32,
        args: TransformArgs,
    },
}
