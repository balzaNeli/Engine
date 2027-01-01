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
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/contracts/m2.json")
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
    let order = [
        "scene.create",
        "scene.list",
        "scene.describe",
        "scene.query",
        "entity.create",
        "entity.rename",
        "entity.reparent",
        "entity.get",
        "transform.set",
        "transform.get",
        "component.add",
        "component.get",
        "component.set",
        "component.remove",
        "changes.preview",
        "changes.apply",
        "entity.delete",
        "history.undo",
        "history.redo",
    ];
    let mut names = r.list(Access::Control);
    names.sort_by_key(|n| order.iter().position(|op| op == n));
    let mut revision = 0;
    for name in names {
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
            expected_revision: Some(if order.contains(&name.as_str()) {
                revision
            } else {
                e.events().len() as u64
            }),
            request_id: Some(name.clone()),
        };
        let mut dispatch = |input: &Request| match d.effect {
            Effect::Query => e.query(input),
            Effect::Lifecycle | Effect::Authoring => e.execute(input),
        };
        assert!(!dispatch(&req).ok);
        req.args = d.example.clone();
        let response = dispatch(&req);
        assert!(response.ok, "{name} {response:?}");
        if order.contains(&name.as_str()) {
            use engine_contracts::scene::*;
            let value = response.result.unwrap_or_default();
            let valid = match name.as_str() {
                "scene.list" => serde_json::from_value::<Scenes>(value).is_ok(),
                "changes.preview" => serde_json::from_value::<PreviewResult>(value).is_ok(),
                "scene.describe" => serde_json::from_value::<SceneInfo>(value).is_ok(),
                "scene.query" => serde_json::from_value::<Page>(value).is_ok(),
                "entity.get" => serde_json::from_value::<Entity>(value).is_ok(),
                "transform.get" => serde_json::from_value::<Transforms>(value).is_ok(),
                "component.get" => serde_json::from_value::<ComponentValue>(value).is_ok(),
                _ => serde_json::from_value::<Receipt>(value).is_ok(),
            };
            assert!(valid, "saída incompatível com o tipo público de {name}");
        }
        if d.effect == Effect::Authoring {
            revision = response.revision;
        }
    }
}
#[test]
fn control_requirements_are_discoverable() {
    let v = catalog();
    for op in v["operations"].as_array().into_iter().flatten() {
        assert!(op["errors"].is_array());
        assert_eq!(
            op["requires_revision"],
            op["permission"] == "engine.control"
        );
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

#[test]
fn m1_descriptors_remain_compatible() -> Result<(), Box<dyn std::error::Error>> {
    let old: Value = serde_json::from_slice(&fs::read(path().with_file_name("m1.json"))?)?;
    let mut current = catalog();
    // O M2 acrescenta códigos e efeitos. O prefixo publicado deve continuar idêntico.
    fn compare(old: &Value, new: &mut Value) {
        for key in ["/$defs/Code/enum", "/$defs/Effect/oneOf"] {
            if let Some(variants) = old.pointer(key).and_then(Value::as_array) {
                new.pointer_mut(key)
                    .and_then(Value::as_array_mut)
                    .unwrap_or_else(|| panic!("{key}"))
                    .truncate(variants.len());
            }
        }
        assert_eq!(old, new);
    }
    compare(&old["request"], &mut current["request"]);
    compare(&old["response"], &mut current["response"]);
    for descriptor in old["operations"].as_array().into_iter().flatten() {
        let mut new = current["operations"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|d| d["name"] == descriptor["name"])
            .ok_or("operação do M1 ausente")?
            .clone();
        compare(&descriptor["output_schema"], &mut new["output_schema"]);
        assert_eq!(descriptor, &new);
    }
    Ok(())
}
#[test]
fn reparent_requires_explicit_nullable_parent() {
    use engine_contracts::scene::EntityReparent;
    let schema = schemars::schema_for!(EntityReparent).to_value();
    assert!(
        schema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|s| s == "parent"),
        "{schema}"
    );
    assert_eq!(
        schema["properties"]["parent"]["type"],
        json!(["string", "null"])
    );
    assert!(
        serde_json::from_value::<EntityReparent>(json!({"scene_id":"s","entity_id":"e"})).is_err()
    );
    assert!(
        serde_json::from_value::<EntityReparent>(
            json!({"scene_id":"s","entity_id":"e","parent":null})
        )
        .is_ok()
    );
}

#[test]
fn batch_and_preview_have_structured_contracts() {
    let catalog = catalog();
    let op = |name: &str| {
        catalog["operations"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|d| d["name"] == name)
            .unwrap_or_else(|| panic!("{name}"))
    };
    assert_eq!(
        op("scene.list")["output_schema"]["properties"]["scenes"]["type"],
        "array"
    );
    for field in ["differences", "warnings"] {
        assert_eq!(
            op("changes.preview")["output_schema"]["properties"][field]["type"],
            "array"
        );
    }
    let batch = &op("changes.apply")["input_schema"];
    let variants = &batch["$defs"]["BatchOperation"]["oneOf"];
    assert_eq!(variants.as_array().map(Vec::len), Some(8));
    let create = variants
        .as_array()
        .into_iter()
        .flatten()
        .find(|v| v["properties"]["operation"]["const"] == "entity.create")
        .unwrap_or_else(|| panic!("entity.create ausente"));
    assert_eq!(create["properties"]["version"]["const"], 1);
    assert!(
        batch["$defs"]["CreateArgs"]["required"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|v| v == "id")
    );
}
