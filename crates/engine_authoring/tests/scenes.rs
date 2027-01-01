use engine_authoring::{Access, Engine};
use engine_contracts::{Request, Response};
use serde_json::{Value, json};
const S: &str = "50000000-0000-4000-8000-000000000001";
const A: &str = "50000000-0000-4000-8000-000000000002";
const B: &str = "50000000-0000-4000-8000-000000000003";
fn call(e: &mut Engine, op: &str, rev: u64, key: &str, args: Value) -> Response {
    let request = Request {
        api_version: 1,
        version: 1,
        operation: op.into(),
        request_id: Some(key.into()),
        expected_revision: Some(rev),
        args,
    };
    if key == "q" {
        e.query(&request)
    } else {
        e.execute(&request)
    }
}
fn ok(r: Response) -> Value {
    assert!(r.ok, "{r:?}");
    r.result.unwrap_or_default()
}
fn scene() -> Engine {
    let mut e = Engine::new(Access::Control).unwrap_or_else(|e| panic!("{e:?}"));
    let first = call(
        &mut e,
        "scene.create",
        0,
        "scene",
        json!({"id":S,"name":"Teste"}),
    );
    assert!(first.ok, "{first:?}");
    assert_eq!(first.revision, 1);
    e
}
fn get(e: &mut Engine, id: &str) -> Value {
    ok(call(
        e,
        "entity.get",
        0,
        "q",
        json!({"scene_id":S,"entity_id":id}),
    ))
}
fn create(e: &mut Engine, id: &str, rev: u64) -> Value {
    ok(call(
        e,
        "entity.create",
        rev,
        id,
        json!({"scene_id":S,"id":id,"name":"Igual"}),
    ))
}

#[test]
fn ids_hierarchy_and_deletion() {
    let mut e = scene();
    for id in ["invalid", "00000000-0000-0000-0000-000000000000", S] {
        assert!(
            !call(
                &mut e,
                "entity.create",
                1,
                "invalid",
                json!({"scene_id":S,"id":id,"name":"x"})
            )
            .ok
        );
    }
    create(&mut e, A, 1);
    create(&mut e, B, 2);
    assert_eq!(get(&mut e, A)["name"], get(&mut e, B)["name"]);
    assert!(
        !call(
            &mut e,
            "entity.create",
            3,
            "dup",
            json!({"scene_id":S,"id":A,"name":"x"})
        )
        .ok
    );
    ok(call(
        &mut e,
        "entity.reparent",
        3,
        "link",
        json!({"scene_id":S,"entity_id":B,"parent":A}),
    ));
    assert!(
        !call(
            &mut e,
            "entity.reparent",
            4,
            "cycle",
            json!({"scene_id":S,"entity_id":A,"parent":B})
        )
        .ok
    );
    assert!(
        !call(
            &mut e,
            "entity.delete",
            4,
            "orphan",
            json!({"scene_id":S,"entity_id":A})
        )
        .ok
    );
    assert_eq!(get(&mut e, A)["children"], json!([B]));
    let del = ok(call(
        &mut e,
        "entity.delete",
        4,
        "remove",
        json!({"scene_id":S,"entity_id":B}),
    ));
    assert!(
        !call(
            &mut e,
            "entity.get",
            0,
            "q",
            json!({"scene_id":S,"entity_id":B})
        )
        .ok
    );
    let args = json!({"transaction_id":del["transaction_id"]});
    ok(call(&mut e, "history.undo", 5, "undo", args.clone()));
    assert_eq!(get(&mut e, B)["parent"], A);
    ok(call(&mut e, "history.redo", 6, "redo", args));
    assert_eq!(get(&mut e, A)["children"], json!([]));
    assert!(
        !call(
            &mut e,
            "entity.create",
            7,
            "reuse",
            json!({"scene_id":S,"id":B,"name":"x"})
        )
        .ok
    );
}
#[test]
fn atomic_preview_replay_and_revision() {
    let mut e = scene();
    create(&mut e, A, 1);
    let change =
        json!({"operation":"entity.rename","version":1,"args":{"entity_id":A,"name":"Após"}});
    let bad = json!({"scene_id":S,"commands":[change,{"operation":"entity.delete","version":1,"args":{"entity_id":B}},change]});
    let failed = call(&mut e, "changes.apply", 2, "fail", bad);
    assert!(!failed.ok);
    assert_eq!(failed.revision, 2);
    let batch = json!({"scene_id":S,"commands":[change]});
    let preview = call(&mut e, "changes.preview", 2, "q", batch.clone());
    assert!(preview.ok);
    assert_eq!(preview.revision, 2);
    assert_eq!(get(&mut e, A)["name"], "Igual");
    let applied = call(&mut e, "changes.apply", 2, "ok", batch.clone());
    assert!(applied.ok);
    assert_eq!(applied.revision, 3);
    let replay = call(&mut e, "changes.apply", 2, "ok", batch.clone());
    assert_eq!(replay.result, applied.result);
    assert!(!call(&mut e, "changes.apply", 2, "stale", batch.clone()).ok);
    assert!(!call(&mut e, "changes.apply", 3, "ok", batch.clone()).ok);
    let noop = call(&mut e, "changes.apply", 3, "noop", batch);
    assert!(noop.ok);
    assert_eq!(noop.revision, 3);
    assert_eq!(get(&mut e, A)["name"], "Após");
}
#[test]
fn component_crud_and_numbers() {
    let mut e = scene();
    create(&mut e, A, 1);
    let mut args =
        json!({"scene_id":S,"entity_id":A,"component":"engine.visibility","value":false});
    ok(call(&mut e, "component.add", 2, "add", args.clone()));
    assert!(!call(&mut e, "component.add", 3, "dup", args.clone()).ok);
    args["value"] = json!(true);
    ok(call(&mut e, "component.set", 3, "set", args.clone()));
    let read = json!({"scene_id":S,"entity_id":A,"component":"engine.visibility"});
    assert_eq!(
        ok(call(&mut e, "component.get", 0, "q", read.clone()))["value"],
        true
    );
    ok(call(&mut e, "component.remove", 4, "remove", read.clone()));
    assert!(!call(&mut e, "component.get", 0, "q", read).ok);
    for patch in [
        json!({"scale":[1,0,1]}),
        json!({"rotation":[0,0,0,0]}),
        json!({"position":[1e100,0,0]}),
        json!({"position":[null,0,0]}),
    ] {
        let r = call(
            &mut e,
            "transform.set",
            5,
            "invalid",
            json!({"scene_id":S,"entity_id":A,"transform":patch}),
        );
        assert!(!r.ok);
        assert_eq!(r.revision, 5);
    }
    assert_eq!(get(&mut e, A)["transform"]["scale"], json!([1.0, 1.0, 1.0]));
}

#[test]
fn simulated_agent_edits_three_cubes_and_undoes_batch() {
    let mut e = scene();
    let ids = [
        A,
        B,
        "50000000-0000-4000-8000-000000000004",
        "50000000-0000-4000-8000-000000000005",
    ];
    let mut edits = vec![];
    let mut initial = vec![];
    for (i, id) in ids.iter().enumerate() {
        let x = i as f32 - 2.;
        let transform = if i == 0 {
            json!({"position":[0,-0.5,0],"scale":[10,1,10]})
        } else {
            json!({"position":[x,0.5,0]})
        };
        ok(call(
            &mut e,
            "entity.create",
            1 + i as u64,
            id,
            json!({"scene_id":S,"id":id,"name":if i==0{"Plataforma"}else{"Cubo"},"transform":transform,"mesh":{"mesh":"builtin:cube","material":"builtin:default"}}),
        ));
        let row = get(&mut e, id);
        let y = row["world_bounds"][usize::from(i == 0)][1]
            .as_f64()
            .unwrap_or(f64::NAN);
        assert!(y.abs() < 0.0001);
        initial.push(row);
        if i != 0 {
            edits.push(json!({"operation":"transform.set","version":1,"args":{"entity_id":id,"transform":{"position":[x,0.5,2]}}}));
        }
    }
    let batch = json!({"scene_id":S,"commands":edits});
    let preview = ok(call(&mut e, "changes.preview", 5, "q", batch.clone()));
    assert_eq!(preview["changed"], json!(ids[1..]));
    let tx = ok(call(&mut e, "changes.apply", 5, "move", batch));
    let first = ok(call(
        &mut e,
        "scene.query",
        0,
        "q",
        json!({"scene_id":S,"limit":2}),
    ));
    let args = json!({"scene_id":S,"limit":2,"cursor":first["next_cursor"]});
    let second = ok(call(&mut e, "scene.query", 0, "q", args.clone()));
    assert_eq!(second["next_cursor"], Value::Null);
    for i in 0..4 {
        let row = &[&first, &second][i / 2]["entities"][i % 2];
        assert_eq!(row["id"], ids[i]);
        assert_eq!(row["global"][14], if i == 0 { 0.0 } else { 2.0 });
    }
    ok(call(
        &mut e,
        "history.undo",
        6,
        "back",
        json!({"transaction_id":tx["transaction_id"]}),
    ));
    assert!(!call(&mut e, "scene.query", 0, "q", args).ok);
    for (id, row) in ids.iter().zip(initial) {
        assert_eq!(get(&mut e, id), row);
    }
}
#[test]
fn generated_ids_and_linear_history() {
    let mut e = scene();
    let args = json!({"scene_id":S,"name":"X"});
    let a = ok(call(&mut e, "entity.create", 1, "1", args.clone()));
    let b = ok(call(&mut e, "entity.create", 2, "2", args.clone()));
    assert_ne!(a["created"][0], b["created"][0]);
    assert!(
        !call(
            &mut e,
            "history.undo",
            3,
            "wrong",
            json!({"transaction_id":a["transaction_id"]})
        )
        .ok
    );
    let tx = json!({"transaction_id":b["transaction_id"]});
    ok(call(&mut e, "history.undo", 3, "undo", tx.clone()));
    ok(call(&mut e, "entity.create", 4, "3", args));
    assert!(!call(&mut e, "history.redo", 5, "redo", tx).ok);
}
#[test]
fn positional_structs_are_not_objects() {
    let mut e = scene();
    create(&mut e, A, 1);
    for (op, args) in [
        (
            "transform.set",
            json!({"scene_id":S,"entity_id":A,"transform":[[1,2,3],null,null]}),
        ),
        (
            "entity.create",
            json!({"scene_id":S,"name":"x","mesh":["cube","red"]}),
        ),
        (
            "changes.apply",
            json!({"scene_id":S,"commands":[["entity.delete",1,{"entity_id":A}]]}),
        ),
        (
            "changes.apply",
            json!({"scene_id":S,"commands":[{"operation":"entity.create","version":1,"args":{"name":"x"}}]}),
        ),
    ] {
        assert!(!call(&mut e, op, 2, "bad", args).ok, "{op}");
    }
}
#[test]
fn preview_describes_differences_without_reserving_ids() {
    let mut e = scene();
    let args = json!({"scene_id":S,"commands":[{"operation":"entity.create","version":1,"args":{"id":A,"name":"new"}}]});
    let v = ok(call(&mut e, "changes.preview", 1, "q", args.clone()));
    assert_eq!(v["differences"][0]["after"]["name"], "new");
    assert_eq!(v["differences"][0]["before"], Value::Null);
    ok(call(&mut e, "changes.apply", 1, "add", args));
}
#[test]
fn empty_project_still_exposes_redo() {
    let mut e = scene();
    ok(call(
        &mut e,
        "history.undo",
        1,
        "back",
        json!({"transaction_id":"tx1"}),
    ));
    let v = ok(call(&mut e, "scene.list", 0, "q", json!({})));
    assert_eq!(v["redo"], "tx1");
    ok(call(
        &mut e,
        "history.redo",
        2,
        "again",
        json!({"transaction_id":v["redo"]}),
    ));
    assert_eq!(
        ok(call(&mut e, "scene.list", 0, "q", json!({})))["scenes"][0]["scene_id"],
        S
    );
}
#[test]
fn last_step_failure_and_read_profile() {
    let mut e = scene();
    create(&mut e, A, 1);
    let args = json!({"scene_id":S,"commands":[{"operation":"entity.rename","version":1,"args":{"entity_id":A,"name":"oops"}},{"operation":"entity.reparent","version":1,"args":{"entity_id":A,"parent":A}}]});
    assert!(!call(&mut e, "changes.apply", 2, "fail", args.clone()).ok);
    assert_eq!(get(&mut e, A)["name"], "Igual");
    let mut reader = Engine::new(Access::Read).unwrap_or_else(|e| panic!("{e:?}"));
    for (op, key) in [("changes.preview", "q"), ("changes.apply", "w")] {
        assert_eq!(
            call(&mut reader, op, 0, key, args.clone())
                .error
                .map(|p| p.code),
            Some(engine_contracts::Code::AccessDenied)
        );
    }
}
#[test]
fn retention_evicts_oldest_and_rejects_oversized_inverse() {
    let make = |bytes| {
        Engine::with_history_limits(Access::Control, 1, bytes).unwrap_or_else(|e| panic!("{e:?}"))
    };
    let args = json!({"id":S,"name":"Teste"});
    let mut tiny = make(1);
    let r = call(&mut tiny, "scene.create", 0, "scene", args.clone());
    assert!(!r.ok);
    assert_eq!(r.revision, 0);
    let mut e = make(4096);
    ok(call(&mut e, "scene.create", 0, "scene", args));
    create(&mut e, A, 1);
    ok(call(
        &mut e,
        "history.undo",
        2,
        "undo",
        json!({"transaction_id":"tx2"}),
    ));
    assert!(
        !call(
            &mut e,
            "history.undo",
            3,
            "expired",
            json!({"transaction_id":"tx1"})
        )
        .ok
    );
}
