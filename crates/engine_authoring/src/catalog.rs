use super::schema;
use engine_contracts::{Code, Descriptor, Effect, Empty, scene::*};
use serde_json::json;
/// Operações de autoria compiladas com o núcleo headless.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum SceneOp {
    SceneCreate,
    SceneList,
    SceneDescribe,
    SceneQuery,
    EntityCreate,
    EntityDelete,
    EntityRename,
    EntityGet,
    EntityReparent,
    ComponentAdd,
    ComponentSet,
    ComponentGet,
    ComponentRemove,
    TransformSet,
    TransformGet,
    Preview,
    Apply,
    Undo,
    Redo,
}
impl SceneOp {
    pub(crate) const ALL: [Self; 19] = [
        Self::SceneCreate,
        Self::SceneList,
        Self::SceneDescribe,
        Self::SceneQuery,
        Self::EntityCreate,
        Self::EntityDelete,
        Self::EntityRename,
        Self::EntityGet,
        Self::EntityReparent,
        Self::ComponentAdd,
        Self::ComponentSet,
        Self::ComponentGet,
        Self::ComponentRemove,
        Self::TransformSet,
        Self::TransformGet,
        Self::Preview,
        Self::Apply,
        Self::Undo,
        Self::Redo,
    ];
    pub(crate) fn metadata(self) -> Descriptor {
        let s = "50000000-0000-4000-8000-000000000001";
        let e = "50000000-0000-4000-8000-000000000002";
        let step =
            json!({"operation":"entity.rename","version":1,"args":{"entity_id":e,"name":"Objeto"}});
        let (name, description, input_schema, output_schema, example, effect) = match self {
            Self::SceneCreate => (
                "scene.create",
                "Cria uma cena vazia. UUID opcional e nome não vazio.",
                schema::<SceneCreate>(),
                schema::<Receipt>(),
                json!({"id":s,"name":"Exemplo"}),
                Effect::Authoring,
            ),
            Self::SceneList => (
                "scene.list",
                "Lista as cenas por UUID.",
                schema::<Empty>(),
                schema::<Scenes>(),
                json!({}),
                Effect::Query,
            ),
            Self::SceneDescribe => (
                "scene.describe",
                "Resume a cena e indica o topo global do histórico.",
                schema::<SceneDescribe>(),
                schema::<SceneInfo>(),
                json!({"scene_id":s}),
                Effect::Query,
            ),
            Self::SceneQuery => (
                "scene.query",
                "Pagina entidades por UUID. De 1 a 200 por página, cursor vinculado à cena e revisão.",
                schema::<SceneQuery>(),
                schema::<Page>(),
                json!({"scene_id":s,"limit":10}),
                Effect::Query,
            ),
            Self::EntityCreate => (
                "entity.create",
                "Cria entidade com UUID opcional e transformação local padrão de identidade.",
                schema::<EntityCreate>(),
                schema::<Receipt>(),
                json!({"scene_id":s,"id":e,"name":"Cubo"}),
                Effect::Authoring,
            ),
            Self::EntityDelete => (
                "entity.delete",
                "Remove a entidade se não deixar filhos órfãos.",
                schema::<EntityDelete>(),
                schema::<Receipt>(),
                json!({"scene_id":s,"entity_id":e}),
                Effect::Authoring,
            ),
            Self::EntityRename => (
                "entity.rename",
                "Define o nome sem alterar o UUID.",
                schema::<EntityRename>(),
                schema::<Receipt>(),
                json!({"scene_id":s,"entity_id":e,"name":"Base"}),
                Effect::Authoring,
            ),
            Self::EntityGet => (
                "entity.get",
                "Inspeciona dados locais, filhos, matriz global e limites.",
                schema::<EntityGet>(),
                schema::<Entity>(),
                json!({"scene_id":s,"entity_id":e}),
                Effect::Query,
            ),
            Self::EntityReparent => (
                "entity.reparent",
                "Troca o pai mantendo a transformação local. Use null para soltar.",
                schema::<EntityReparent>(),
                schema::<Receipt>(),
                json!({"scene_id":s,"entity_id":e,"parent":null}),
                Effect::Authoring,
            ),
            Self::ComponentAdd => (
                "component.add",
                "Adiciona engine.visibility (booleano) ou engine.mesh_renderer (mesh e material lógicos).",
                schema::<ComponentAdd>(),
                schema::<Receipt>(),
                json!({"scene_id":s,"entity_id":e,"component":"engine.visibility","value":true}),
                Effect::Authoring,
            ),
            Self::ComponentSet => (
                "component.set",
                "Atualiza componente existente. Edite a hierarquia via entity.reparent.",
                schema::<ComponentSet>(),
                schema::<Receipt>(),
                json!({"scene_id":s,"entity_id":e,"component":"engine.visibility","value":false}),
                Effect::Authoring,
            ),
            Self::ComponentGet => (
                "component.get",
                "Consulta engine.name, engine.transform, engine.parent, engine.children, engine.visibility ou engine.mesh_renderer.",
                schema::<ComponentGet>(),
                schema::<ComponentValue>(),
                json!({"scene_id":s,"entity_id":e,"component":"engine.visibility"}),
                Effect::Query,
            ),
            Self::ComponentRemove => (
                "component.remove",
                "Remove componente opcional de visibilidade ou malha.",
                schema::<ComponentRemove>(),
                schema::<Receipt>(),
                json!({"scene_id":s,"entity_id":e,"component":"engine.visibility"}),
                Effect::Authoring,
            ),
            Self::TransformSet => (
                "transform.set",
                "Altera posição local em metros, rotação XYZW ou escala.",
                schema::<TransformSet>(),
                schema::<Receipt>(),
                json!({"scene_id":s,"entity_id":e,"transform":{"position":[1,0,0]}}),
                Effect::Authoring,
            ),
            Self::TransformGet => (
                "transform.get",
                "Lê transformação local e matriz global por colunas. Distâncias em metros.",
                schema::<TransformGet>(),
                schema::<Transforms>(),
                json!({"scene_id":s,"entity_id":e}),
                Effect::Query,
            ),
            Self::Preview => (
                "changes.preview",
                "Valida até 500 operações de entidade, componente e transformação sem confirmar.",
                schema::<Batch>(),
                schema::<PreviewResult>(),
                json!({"scene_id":s,"commands":[step]}),
                Effect::Query,
            ),
            Self::Apply => (
                "changes.apply",
                "Confirma até 500 operações na mesma cena. Omita scene_id nos argumentos internos. Informe id ao criar entidades.",
                schema::<Batch>(),
                schema::<Receipt>(),
                json!({"scene_id":s,"commands":[step]}),
                Effect::Authoring,
            ),
            Self::Undo => (
                "history.undo",
                "Desfaz a transação indicada no topo global.",
                schema::<History>(),
                schema::<Receipt>(),
                json!({"transaction_id":"tx9"}),
                Effect::Authoring,
            ),
            Self::Redo => (
                "history.redo",
                "Refaz a transação indicada no topo global.",
                schema::<History>(),
                schema::<Receipt>(),
                json!({"transaction_id":"tx9"}),
                Effect::Authoring,
            ),
        };
        let write = effect == Effect::Authoring;
        let control = write || self == Self::Preview;
        let mut errors = vec![
            Code::InvalidArgument,
            Code::UnsupportedVersion,
            Code::InternalError,
            Code::NotFound,
        ];
        if control {
            errors.extend([
                Code::RevisionConflict,
                Code::AccessDenied,
                Code::DuplicateId,
                Code::HierarchyCycle,
                Code::MissingParent,
                Code::InvalidTransform,
            ]);
        }
        if write {
            errors.push(Code::IdempotencyMismatch);
        }
        if control {
            errors.push(Code::HistoryBlocked);
        }
        if self == Self::SceneQuery {
            errors.push(Code::StaleCursor);
        }
        Descriptor {
            name: name.into(),
            version: 1,
            description: description.into(),
            effect,
            permission: if control {
                "engine.control"
            } else {
                "engine.read"
            }
            .into(),
            headless: true,
            reversible: write,
            errors,
            requires_revision: control,
            requires_request_id: write,
            example,
            input_schema,
            output_schema,
            verify_with: if write { "scene.list" } else { name }.into(),
        }
    }
}
