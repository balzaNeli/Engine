//! Contratos JSON v1 para sessão e autoria em memória.
#![warn(missing_docs)]
pub mod scene;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Pedido v1. O identificador serve para correlacionar chamadas locais.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Request {
    pub api_version: u32,
    pub operation: String,
    pub version: u32,
    pub args: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_revision: Option<u64>,
}
/// Classificação usada para separar consultas de controle.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// Leitura pura.
    Query,
    /// Transição local.
    Lifecycle,
    /// Alteração reversível do projeto em memória.
    Authoring,
}
/// Códigos públicos independentes do texto do erro.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[allow(missing_docs)]
pub enum Code {
    DuplicateOperation,
    UnknownOperation,
    InvalidArgument,
    UnsupportedVersion,
    InvalidTransition,
    RevisionConflict,
    AccessDenied,
    InternalError,
    NotFound,
    DuplicateId,
    HierarchyCycle,
    MissingParent,
    InvalidTransform,
    IdempotencyMismatch,
    HistoryBlocked,
    StaleCursor,
}
/// Detalhe estruturado sem expor dados de outra sessão.
#[derive(Debug, Serialize, JsonSchema)]
#[allow(missing_docs)]
pub struct Failure {
    pub code: Code,
    pub operation: String,
    pub path: String,
    pub message: String,
}
/// Resultado v1. Apenas um de result ou error está presente.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(extend("oneOf" = [
    {"properties":{"ok":{"const":true},"result":{"type":["object","array"]}},"required":["result"],"not":{"required":["error"]}},
    {"properties":{"ok":{"const":false},"error":{"type":"object"}},"required":["error"],"not":{"required":["result"]}}
]))]
pub struct Response {
    /// Indica qual ramo da resposta está presente.
    pub ok: bool,
    /// Número de transições confirmadas nesta instância.
    pub revision: u64,
    /// Correlação recebida na chamada, quando informada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Objeto ou lista descritos pelo schema da operação em sucesso.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    /// Motivo de uma chamada rejeitada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Failure>,
}
/// Metadados e schemas do argumento e resultado da operação.
#[derive(Debug, Serialize, JsonSchema)]
#[allow(missing_docs)]
pub struct Descriptor {
    pub name: String,
    pub version: u32,
    pub description: String,
    pub effect: Effect,
    pub permission: String,
    pub headless: bool,
    pub reversible: bool,
    /// Erros possíveis no despacho desta operação.
    pub errors: Vec<Code>,
    /// O chamador precisa informar expected_revision.
    pub requires_revision: bool,
    /// O chamador precisa fornecer uma chave de correlação.
    pub requires_request_id: bool,
    pub example: Value,
    pub input_schema: Value,
    pub output_schema: Value,
    pub verify_with: String,
}
/// Consulta sem argumentos.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Empty {}
/// Identificador exato de operação no catálogo.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lookup {
    /// Nome qualificado.
    pub name: String,
}
/// Fase pública da instância.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum State {
    Ready,
    Running,
    Stopped,
}
/// Estado atual, sem recursos transitórios.
#[derive(Serialize, JsonSchema)]
pub struct Status {
    /// Fase lógica.
    pub phase: State,
}
/// Versões distintas do pacote e do contrato.
#[derive(Serialize, JsonSchema)]
#[allow(missing_docs)]
pub struct Version {
    pub engine_version: String,
    pub api_version: u32,
}
/// Descoberta resumida da sessão.
#[derive(Serialize, JsonSchema)]
#[allow(missing_docs)]
pub struct Description {
    pub version: Version,
    pub headless: bool,
    pub operations: Vec<String>,
}
/// Evento de transição confirmada, ordenado por revisão local.
#[derive(Debug, Serialize, JsonSchema)]
#[allow(missing_docs)]
pub struct Event {
    pub revision: u64,
    pub operation: String,
    pub phase: State,
}
