use engine_authoring::{Access, Engine, Registry};
use engine_contracts::{Effect, Request, Response};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

fn catalog() -> Value {
    let r = Registry::standard().unwrap_or_else(|e| panic!("{e:?}"));
    let ops: Vec<_> = r
        .list(Access::Control)
        .into_iter()
        .map(|n| {
            r.describe(&n, Access::Control)
                .unwrap_or_else(|| panic!("{n}"))
        })
        .collect();
    json!({"request":schemars::schema_for!(Request),"response":schemars::schema_for!(Response),"operations":ops})
}
fn path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/contracts/m1.json")
}
#[test]
fn published_v1_is_current() {
    let actual = catalog();
    assert_eq!(actual, catalog());
    let data = fs::read(path()).unwrap_or_else(|e| panic!("missing contract: {e}"));
    assert_eq!(serde_json::from_slice::<Value>(&data).ok(), Some(actual));
}
#[test]
fn examples_and_closed_inputs() {
    let r = Registry::standard().unwrap_or_else(|e| panic!("{e:?}"));
    let mut e = Engine::new(Access::Control).unwrap_or_else(|e| panic!("{e:?}"));
    for name in r.list(Access::Control) {
        let d = r
            .describe(&name, Access::Control)
            .unwrap_or_else(|| panic!("{name}"));
        assert_eq!(d.input_schema["additionalProperties"], false);
        assert_eq!(
            d.output_schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        let mut req = Request {
            api_version: 1,
            version: d.version,
            operation: name.clone(),
            args: json!({"unexpected":1}),
            expected_revision: Some(e.events().len() as u64),
            request_id: Some(name.clone()),
        };
        let mut dispatch = |input: &Request| match d.effect {
            Effect::Query => e.query(input),
            Effect::Lifecycle => e.execute(input),
        };
        assert!(!dispatch(&req).ok);
        req.args = d.example.clone();
        assert!(dispatch(&req).ok, "{name}");
    }
}
#[test]
fn control_requirements_are_discoverable() {
    let v = catalog();
    for op in v["operations"].as_array().into_iter().flatten() {
        assert!(op["errors"].is_array());
        assert_eq!(op["requires_revision"], op["effect"] == "lifecycle");
    }
}
#[test]
fn invalid_lookup_is_rejected() {
    let e = Engine::new(Access::Read).unwrap_or_else(|e| panic!("{e:?}"));
    for name in ["", "engine.stop", "unknown"] {
        let req = Request {
            api_version: 1,
            version: 1,
            operation: "commands.describe".into(),
            args: json!({"name":name}),
            expected_revision: None,
            request_id: None,
        };
        let error = serde_json::to_value(e.query(&req)).unwrap_or_default();
        assert_eq!(error["ok"], false);
        assert!(error.get("result").is_none());
        assert_eq!(
            error["error"]["code"],
            if name.is_empty() {
                "INVALID_ARGUMENT"
            } else {
                "UNKNOWN_OPERATION"
            }
        );
    }
}

#[test]
#[ignore = "publicação explícita do snapshot após revisão da API"]
fn publish_schema() -> std::io::Result<()> {
    let file = path();
    fs::create_dir_all(
        file.parent()
            .ok_or_else(|| std::io::Error::other("diretório ausente"))?,
    )?;
    fs::write(file, serde_json::to_string_pretty(&catalog())? + "\n")
}

#[test]
fn response_schema_discriminates_success_and_failure() {
    let s = catalog();
    let choices = &s["response"]["oneOf"];
    for (index, key, other) in [(0, "result", "error"), (1, "error", "result")] {
        assert_eq!(choices[index]["properties"]["ok"]["const"], index == 0);
        assert_eq!(choices[index]["required"], json!([key]));
        assert_eq!(choices[index]["not"]["required"], json!([other]));
    }
}
