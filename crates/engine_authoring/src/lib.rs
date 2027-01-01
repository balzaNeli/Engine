//! Autoria em memória. O perfil é definido pelo chamador confiável, nunca pelos argumentos.
use engine_contracts::*;
use schemars::{JsonSchema, schema_for};
use serde_json::{Value, json};
use std::collections::{BTreeMap, btree_map::Entry};

/// Perfil de uso local. Controle inclui leitura.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Read,
    Control,
}
/// Conjunto fechado de executores compilados em M1.
#[derive(Clone, Copy)]
pub enum Operation {
    Version,
    Describe,
    Status,
    Capabilities,
    List,
    Lookup,
    History,
    Start,
    Stop,
}
fn schema<T: JsonSchema>() -> Value {
    schema_for!(T).to_value()
}
impl Operation {
    fn metadata(self) -> Descriptor {
        use Operation::*;
        let (name, description, output_schema) = match self {
            Version => (
                "engine.version",
                "Versões do pacote e da API.",
                schema::<engine_contracts::Version>(),
            ),
            Describe => (
                "engine.describe",
                "Resumo do ambiente lógico e catálogo autorizado.",
                schema::<Description>(),
            ),
            Status => (
                "engine.status",
                "Fase da instância.",
                schema::<engine_contracts::Status>(),
            ),
            Capabilities => (
                "engine.capabilities",
                "Capacidades concedidas nesta sessão.",
                schema::<Vec<String>>(),
            ),
            List => (
                "commands.list",
                "Operações autorizadas em ordem de nome.",
                schema::<Vec<String>>(),
            ),
            Lookup => (
                "commands.describe",
                "Contrato de uma operação visível.",
                schema::<Descriptor>(),
            ),
            History => (
                "history.list",
                "Transições confirmadas desde a criação da instância.",
                schema::<Vec<Event>>(),
            ),
            Start => (
                "engine.start",
                "Inicia uma instância pronta.",
                schema::<engine_contracts::Status>(),
            ),
            Stop => (
                "engine.stop",
                "Encerra uma instância em execução.",
                schema::<engine_contracts::Status>(),
            ),
        };
        let mutation = matches!(self, Start | Stop);
        let mut errors = vec![
            Code::InvalidArgument,
            Code::UnsupportedVersion,
            Code::InternalError,
        ];
        if mutation {
            errors.extend([
                Code::AccessDenied,
                Code::InvalidTransition,
                Code::RevisionConflict,
            ]);
        }
        if matches!(self, Lookup) {
            errors.push(Code::UnknownOperation);
        }
        let (input_schema, example) = if matches!(self, Lookup) {
            (
                schema::<engine_contracts::Lookup>(),
                json!({"name":"engine.status"}),
            )
        } else {
            (schema::<Empty>(), json!({}))
        };
        Descriptor {
            name: name.into(),
            version: 1,
            description: description.into(),
            effect: if mutation {
                Effect::Lifecycle
            } else {
                Effect::Query
            },
            permission: if mutation {
                "engine.control"
            } else {
                "engine.read"
            }
            .into(),
            headless: true,
            reversible: false,
            errors,
            requires_revision: mutation,
            requires_request_id: mutation,
            example,
            input_schema,
            output_schema,
            verify_with: if mutation { "engine.status" } else { name }.into(),
        }
    }
}
/// Catálogo ordenado. O descritor é derivado do executor, sem nomes arbitrários.
#[derive(Default)]
pub struct Registry(BTreeMap<String, (Operation, Descriptor)>);
impl Registry {
    /// Compõe as operações da versão atual e rejeita colisões.
    pub fn standard() -> Result<Self, Code> {
        use Operation::*;
        let mut r = Self::default();
        for op in [
            Version,
            Describe,
            Status,
            Capabilities,
            List,
            Lookup,
            History,
            Start,
            Stop,
        ] {
            r.register(op)?;
        }
        Ok(r)
    }
    /// Registra uma operação uma vez, sem sobrescrever uma anterior.
    pub fn register(&mut self, op: Operation) -> Result<(), Code> {
        self.insert(op, op.metadata())
    }

    fn insert(&mut self, op: Operation, d: Descriptor) -> Result<(), Code> {
        if d.name.trim().is_empty()
            || d.description.trim().is_empty()
            || d.errors.is_empty()
            || d.permission.is_empty()
            || d.verify_with.is_empty()
            || d.version == 0
            || !d.example.is_object()
            || !d.input_schema.is_object()
            || !d.output_schema.is_object()
        {
            return Err(Code::InvalidArgument);
        }
        match self.0.entry(d.name.clone()) {
            Entry::Occupied(_) => Err(Code::DuplicateOperation),
            Entry::Vacant(e) => {
                e.insert((op, d));
                Ok(())
            }
        }
    }
    /// Operações disponíveis para o perfil.
    pub fn list(&self, access: Access) -> Vec<String> {
        self.0
            .values()
            .filter(|(_, d)| access == Access::Control || d.effect == Effect::Query)
            .map(|(_, d)| d.name.clone())
            .collect()
    }
    /// Oculta operações sem autorização.
    pub fn describe(&self, name: &str, access: Access) -> Option<&Descriptor> {
        let (_, d) = self.0.get(name)?;
        (access == Access::Control || d.effect == Effect::Query).then_some(d)
    }
}

use engine_core::{Action, Lifecycle, Phase};
use serde::Serialize;

/// Instância local sem projeto. A revisão conta transições desta sessão.
pub struct Engine {
    registry: Registry,
    access: Access,
    state: Lifecycle,
    events: Vec<Event>,
}
fn status(phase: Phase) -> Status {
    Status {
        phase: match phase {
            Phase::Ready => State::Ready,
            Phase::Running => State::Running,
            Phase::Stopped => State::Stopped,
        },
    }
}
fn version() -> Version {
    Version {
        engine_version: env!("CARGO_PKG_VERSION").into(),
        api_version: 1,
    }
}
type Problem = (Code, &'static str, &'static str);
fn encode(value: impl Serialize) -> Result<Value, Problem> {
    serde_json::to_value(value)
        .map_err(|_| (Code::InternalError, "", "Falha ao serializar resultado."))
}
impl Engine {
    /// Cria uma instância pronta. Falha se o catálogo compilado contiver colisões.
    pub fn new(access: Access) -> Result<Self, Code> {
        Ok(Self {
            registry: Registry::standard()?,
            access,
            state: Lifecycle::default(),
            events: Vec::new(),
        })
    }
    /// Transições confirmadas. A máquina permite no máximo duas por instância.
    pub fn events(&self) -> &[Event] {
        &self.events
    }
    fn revision(&self) -> u64 {
        self.events.len() as u64
    }
    fn reply(&self, r: &Request, outcome: Result<Value, Problem>) -> Response {
        let (result, error) = match outcome {
            Ok(v) => (Some(v), None),
            Err((code, path, message)) => (
                None,
                Some(Failure {
                    code,
                    path: path.into(),
                    message: message.into(),
                    operation: r.operation.clone(),
                }),
            ),
        };
        Response {
            ok: error.is_none(),
            revision: self.revision(),
            request_id: r.request_id.clone(),
            result,
            error,
        }
    }
    fn validated(&self, r: &Request, effect: Effect) -> Result<Operation, Problem> {
        if r.api_version != 1 {
            return Err((
                Code::UnsupportedVersion,
                "/api_version",
                "API incompatível.",
            ));
        }
        if r.version != 1 {
            return Err((
                Code::UnsupportedVersion,
                "/version",
                "Versão de operação incompatível.",
            ));
        }
        let (op, d) = self.registry.0.get(&r.operation).ok_or((
            Code::UnknownOperation,
            "/operation",
            "Operação desconhecida.",
        ))?;
        if self.registry.describe(&r.operation, self.access).is_none() {
            return Err((Code::AccessDenied, "/operation", "Operação indisponível."));
        }
        if d.effect != effect {
            return Err((
                Code::InvalidArgument,
                "/operation",
                "Canal incompatível com a operação.",
            ));
        }
        if !r.args.is_object()
            || (!matches!(op, Operation::Lookup) && Empty::deserialize(&r.args).is_err())
        {
            return Err((
                Code::InvalidArgument,
                "/args",
                "Objeto de argumentos inválido.",
            ));
        }
        Ok(*op)
    }
    /// Consulta validada sem mutação. O catálogo reflete somente o perfil da instância.
    pub fn query(&self, r: &Request) -> Response {
        let res = self.validated(r, Effect::Query).and_then(|op| match op {
            Operation::Version => encode(version()),
            Operation::Status => encode(status(self.state.phase())),
            Operation::Describe => encode(Description {
                version: version(),
                headless: true,
                operations: self.registry.list(self.access),
            }),
            Operation::List => encode(self.registry.list(self.access)),
            Operation::Capabilities => encode(match self.access {
                Access::Read => vec!["engine.read"],
                Access::Control => vec!["engine.read", "engine.control"],
            }),
            Operation::History => encode(&self.events),
            Operation::Lookup => {
                let key = Lookup::deserialize(&r.args)
                    .map_err(|_| (Code::InvalidArgument, "/args", "Informe apenas name."))?;
                if key.name.trim().is_empty() {
                    return Err((Code::InvalidArgument, "/args/name", "Nome vazio."));
                }
                encode(self.registry.describe(&key.name, self.access).ok_or((
                    Code::UnknownOperation,
                    "/args/name",
                    "Operação indisponível.",
                ))?)
            }
            _ => Err((Code::InternalError, "", "Consulta inconsistente.")),
        });
        self.reply(r, res)
    }
    /// Executa controle local sob revisão esperada. Uma falha preserva todo o estado.
    pub fn execute(&mut self, r: &Request) -> Response {
        let res = self.validated(r, Effect::Lifecycle).and_then(|op| {
            if r.request_id
                .as_deref()
                .is_none_or(|id| id.trim().is_empty())
            {
                return Err((
                    Code::InvalidArgument,
                    "/request_id",
                    "Identificador obrigatório.",
                ));
            }
            let revision = r.expected_revision.ok_or((
                Code::InvalidArgument,
                "/expected_revision",
                "Informe a revisão.",
            ))?;
            if revision != self.revision() {
                return Err((
                    Code::RevisionConflict,
                    "/expected_revision",
                    "Releia engine.status.",
                ));
            }
            let action = match op {
                Operation::Start => Action::Start,
                Operation::Stop => Action::Stop,
                _ => return Err((Code::InternalError, "", "Controle inconsistente.")),
            };
            let mut next = self.state;
            let after = status(
                next.transition(action)
                    .map_err(|_| (Code::InvalidTransition, "/operation", "Fase incompatível."))?,
            );
            let result = encode(&after)?;
            self.events.push(Event {
                revision: revision + 1,
                operation: r.operation.clone(),
                phase: after.phase,
            });
            self.state = next;
            Ok(result)
        });
        self.reply(r, res)
    }
}
use serde::Deserialize;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incomplete_metadata_never_reaches_the_catalog() {
        let mut registry = Registry::default();
        for field in ["description", "errors", "input", "output"] {
            let mut d = Operation::Start.metadata();
            match field {
                "description" => d.description.clear(),
                "errors" => d.errors.clear(),
                "input" => d.input_schema = Value::Null,
                _ => d.output_schema = Value::Null,
            }
            assert_eq!(
                registry.insert(Operation::Start, d),
                Err(Code::InvalidArgument)
            );
        }
        assert!(registry.list(Access::Control).is_empty());
    }
}
