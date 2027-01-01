use engine_authoring::{Access, Engine};
use engine_contracts::{Code, Request};
use serde_json::json;
fn engine(access: Access) -> Engine {
    Engine::new(access).unwrap_or_else(|e| panic!("{e:?}"))
}
fn req(name: &str) -> Request {
    Request {
        api_version: 1,
        operation: name.into(),
        version: 1,
        args: json!({}),
        request_id: Some("test".into()),
        expected_revision: Some(0),
    }
}
#[test]
fn headless_read_only_session() {
    let e = engine(Access::Read);
    for name in [
        "engine.describe",
        "engine.version",
        "engine.status",
        "engine.capabilities",
        "history.list",
        "commands.list",
        "commands.describe",
    ] {
        let mut r = req(name);
        if name == "commands.describe" {
            r.args = json!({"name":"engine.version"});
        }
        let reply = e.query(&r);
        assert!(reply.ok, "{name}");
        assert_eq!(reply.revision, 0);
        let value = serde_json::to_value(reply).unwrap_or_default();
        assert_eq!(value["request_id"], "test");
        assert!(value.get("error").is_none());
        assert!(!value.to_string().contains("engine.stop"));
    }
    assert_eq!(
        e.query(&req("engine.capabilities")).result,
        Some(json!(["engine.read"]))
    );
    assert!(e.events().is_empty());
}
#[test]
fn invalid_inputs_never_publish() {
    let mut e = engine(Access::Control);
    for args in [json!({"extra":true}), json!([]), json!(null)] {
        let mut r = req("engine.start");
        r.args = args;
        assert_eq!(
            e.execute(&r).error.map(|e| e.code),
            Some(Code::InvalidArgument)
        );
    }
    let mut r = req("engine.start");
    r.version = 2;
    assert_eq!(
        e.execute(&r).error.map(|e| e.code),
        Some(Code::UnsupportedVersion)
    );
    assert_eq!(
        e.execute(&req("engine.stop")).error.map(|e| e.code),
        Some(Code::InvalidTransition)
    );
    assert_eq!(
        e.query(&req("missing")).error.map(|e| e.code),
        Some(Code::UnknownOperation)
    );
    assert!(!e.query(&req("engine.start")).ok);
    assert!(!e.execute(&req("engine.status")).ok);
    assert!(!e.query(&req("commands.describe")).ok);
    assert_eq!(
        e.query(&req("engine.status")).result,
        Some(json!({"phase":"ready"}))
    );
    assert!(e.events().is_empty());
}
#[test]
fn authorization_and_conflicts() {
    let mut e = engine(Access::Read);
    assert_eq!(
        e.execute(&req("engine.start")).error.map(|f| f.code),
        Some(Code::AccessDenied)
    );
    let mut e = engine(Access::Control);
    let started = e.execute(&req("engine.start"));
    assert_eq!(started.revision, 1);
    assert_eq!(started.result, Some(json!({"phase":"running"})));
    let mut stop = req("engine.stop");
    let stale = e.execute(&stop);
    assert_eq!(stale.error.map(|f| f.code), Some(Code::RevisionConflict));
    assert_eq!(e.events().len(), 1);
    stop.expected_revision = Some(1);
    assert_eq!(e.execute(&stop).revision, 2);
    let history = e.query(&req("history.list"));
    assert_eq!(history.revision, 2);
    assert_eq!(
        history.result,
        Some(
            json!([{"revision":1,"operation":"engine.start","phase":"running"},{"revision":2,"operation":"engine.stop","phase":"stopped"}])
        )
    );
}

#[test]
fn repeated_start_does_not_publish_even_with_current_revision() {
    let mut e = engine(Access::Control);
    let mut start = req("engine.start");
    assert!(e.execute(&start).ok);
    start.request_id = Some("second".into());
    start.expected_revision = Some(1);
    let failed = e.execute(&start);
    assert_eq!(failed.error.map(|f| f.code), Some(Code::InvalidTransition));
    assert_eq!(failed.revision, 1);
    assert_eq!(e.events().len(), 1);
    assert_eq!(
        e.query(&req("engine.status")).result,
        Some(json!({"phase":"running"}))
    );
}
