use engine_authoring::{Access, Operation, Registry};
use engine_contracts::{Code, Effect};
#[test]
fn preview_and_writes_advertise_history_budget() {
    let r = Registry::standard().unwrap_or_else(|e| panic!("{e:?}"));
    for name in [
        "scene.create",
        "changes.preview",
        "changes.apply",
        "entity.create",
    ] {
        assert!(
            r.describe(name, Access::Control)
                .is_some_and(|d| d.errors.contains(&Code::HistoryBlocked))
        );
    }
}
#[test]
fn registration_is_unique() {
    let mut r = Registry::default();
    r.register(Operation::Start)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(r.register(Operation::Start), Err(Code::DuplicateOperation));
    assert_eq!(r.list(Access::Control).len(), 1);
    assert!(r.list(Access::Read).is_empty());
}
#[test]
fn ordered_metadata_matches_access() {
    let r = Registry::standard().unwrap_or_else(|e| panic!("{e:?}"));
    let names = r.list(Access::Read);
    assert_eq!(names.len(), 13);
    assert!(names.windows(2).all(|p| p[0] < p[1]));
    assert_eq!(r.list(Access::Control).len(), 28);
    assert!(r.describe("engine.stop", Access::Read).is_none());
    assert!(r.describe("changes.preview", Access::Read).is_none());
    assert!(r.describe("entity.get", Access::Read).is_some());
    let d = r
        .describe("commands.describe", Access::Read)
        .unwrap_or_else(|| panic!("descriptor"));
    assert_eq!(d.effect, Effect::Query);
    assert_eq!(d.input_schema["properties"]["name"]["type"], "string");
    assert_eq!(d.output_schema["properties"]["name"]["type"], "string");
    assert!(!d.description.is_empty());
}
