//! Transações de autoria locais. Apenas entidades tocadas entram no histórico.
use super::{Problem, SceneOp, encode};
use engine_contracts::{Code, Empty, Request, scene as api};
use engine_core::scene::{Id, MeshRenderer, Record, Scene, SceneError, Transform};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
type Result<T> = std::result::Result<T, Problem>;
type Delta = BTreeMap<Id, Option<Record>>;
const INVALID: Problem = (Code::InvalidArgument, "/args", "Argumentos inválidos.");
const ABSENT: Problem = (
    Code::NotFound,
    "/args",
    "Cena, entidade ou componente ausente.",
);
const DUP: Problem = (Code::DuplicateId, "/args/id", "UUID reservado.");
const CURSOR: Problem = (Code::StaleCursor, "/args/cursor", "Reinicie a consulta.");
fn domain(e: SceneError) -> Problem {
    match e {
        SceneError::Cycle => (Code::HierarchyCycle, "/args", "Ciclo na hierarquia."),
        SceneError::MissingParent => (
            Code::MissingParent,
            "/args",
            "Pai ausente ou ainda referenciado.",
        ),
        SceneError::InvalidTransform => {
            (Code::InvalidTransform, "/args", "Transformação inválida.")
        }
        SceneError::InvalidId => INVALID,
    }
}
fn parse<T: DeserializeOwned>(args: &Value) -> Result<T> {
    if !args.is_object() {
        return Err(INVALID);
    }
    T::deserialize(args).map_err(|_| INVALID)
}
fn id(s: &str) -> Result<Id> {
    Id::parse_str(s).ok().filter(|v| !v.is_nil()).ok_or(INVALID)
}
fn name(s: String) -> Result<String> {
    if s.trim().is_empty() || s.len() > 1024 {
        Err(INVALID)
    } else {
        Ok(s)
    }
}
fn mesh(m: api::Mesh) -> Result<MeshRenderer> {
    Ok(MeshRenderer {
        mesh: name(m.mesh)?,
        material: name(m.material)?,
    })
}
fn patch(t: &mut Transform, p: api::TransformPatch) -> Result<()> {
    if let Some(v) = p.position {
        t.position = v
    }
    if let Some(v) = p.rotation {
        t.rotation = v
    }
    if let Some(v) = p.scale {
        t.scale = v
    }
    *t = t.normalized().map_err(domain)?;
    Ok(())
}
fn local(t: &Transform) -> Value {
    json!({"position":t.position,"rotation":t.rotation,"scale":t.scale})
}
fn mesh_json(m: &MeshRenderer) -> Value {
    json!({"mesh":m.mesh,"material":m.material})
}
fn component(w: &Scene, key: Id, r: &Record, c: &str) -> Result<Value> {
    match c {
        "engine.name" => Ok(json!(r.name)),
        "engine.parent" => r.parent.map(|v| json!(v.to_string())).ok_or(ABSENT),
        "engine.children" => encode(
            w.children(key)
                .iter()
                .map(Id::to_string)
                .collect::<Vec<_>>(),
        ),
        "engine.mesh_renderer" => r.mesh.as_ref().map(mesh_json).ok_or(ABSENT),
        "engine.visibility" => r.visible.map(Value::Bool).ok_or(ABSENT),
        "engine.transform" => Ok(local(&r.transform)),
        _ => Err(INVALID),
    }
}
fn entity(w: &Scene, key: Id) -> Result<Value> {
    let r = w.get(key).ok_or(ABSENT)?;
    Ok(
        json!({"id":key.to_string(),"name":r.name,"transform":local(&r.transform),"global":w.global(key),"world_bounds":w.bounds(key),"children":component(w,key,&r,"engine.children")?,"parent":r.parent.map(|v|v.to_string()),"mesh":r.mesh.as_ref().map(mesh_json),"visible":r.visible}),
    )
}
struct Entry {
    name: String,
    world: Scene,
}
impl Entry {
    fn summary(&self, key: Id) -> Value {
        json!({"scene_id":key.to_string(),"name":self.name,"count":self.world.ids().count()})
    }
}
struct Change {
    scene: Id,
    new_scene: Option<String>,
    before: Delta,
    after: Delta,
    tx: String,
}
impl Change {
    fn bytes(&self) -> usize {
        let mut total =
            size_of::<Self>() + self.tx.len() + self.new_scene.as_ref().map_or(0, String::len);
        for delta in [&self.before, &self.after] {
            total += delta.len() * size_of::<(Id, Option<Record>)>();
            for record in delta.values().flatten() {
                total += record.name.len()
                    + record
                        .mesh
                        .as_ref()
                        .map_or(0, |m| m.mesh.len() + m.material.len());
            }
        }
        total
    }
    fn preview(&self) -> Value {
        fn snapshot(record: &Record) -> Value {
            json!({"name":record.name,"parent":record.parent.map(|k|k.to_string()),"visible":record.visible,
                "mesh":record.mesh.as_ref().map(mesh_json),"transform":local(&record.transform)})
        }
        let mut report = self.report(true, false);
        report["differences"]=Value::Array(self.after.iter().map(|(key,after)|{
            json!({"id":key.to_string(),"before":self.before[key].as_ref().map(snapshot),"after":after.as_ref().map(snapshot)})
        }).collect());
        report["warnings"] = json!([]);
        report
    }
    fn report(&self, preview: bool, reverse: bool) -> Value {
        let (src, dst) = if reverse {
            (&self.after, &self.before)
        } else {
            (&self.before, &self.after)
        };
        let mut created: Vec<_> = dst
            .iter()
            .filter(|(k, v)| v.is_some() && src.get(k).is_some_and(Option::is_none))
            .map(|(k, _)| k.to_string())
            .collect();
        if self.new_scene.is_some() && !reverse {
            created.push(self.scene.to_string())
        }
        json!({"scene_id":self.scene.to_string(),"transaction_id":(!preview&&!self.tx.is_empty()).then_some(&self.tx),"created":created,"changed":dst.keys().map(Id::to_string).collect::<Vec<_>>()})
    }
}
#[derive(Default)]
pub(super) struct Project {
    max_entries: usize,
    max_bytes: usize,
    undo_bytes: usize,
    pub(super) revision: u64,
    scenes: BTreeMap<Id, Entry>,
    used: BTreeSet<Id>,
    undo: VecDeque<Change>,
    redo: Vec<Change>,
    receipts: BTreeMap<String, (Value, u64, Value)>,
}
impl Project {
    pub(super) fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            max_entries,
            max_bytes,
            ..Default::default()
        }
    }
    fn check_budget(&self, d: &Change) -> Result<usize> {
        let bytes = d.bytes();
        if bytes > self.max_bytes {
            return Err((
                Code::HistoryBlocked,
                "/args",
                "Inversa excede o limite de histórico.",
            ));
        }
        Ok(bytes)
    }
    fn entry(&self, s: Id) -> Result<&Entry> {
        self.scenes.get(&s).ok_or(ABSENT)
    }
    fn check(&self, r: &Request) -> Result<()> {
        let rev = r.expected_revision.ok_or((
            Code::InvalidArgument,
            "/expected_revision",
            "Informe a revisão de autoria.",
        ))?;
        if rev != self.revision {
            return Err((
                Code::RevisionConflict,
                "/expected_revision",
                "Reconsulte scene.list.",
            ));
        }
        Ok(())
    }
    pub(super) fn query(&self, op: SceneOp, r: &Request) -> Result<Value> {
        use SceneOp::*;
        let a = &r.args;
        match op {
            SceneList => {
                parse::<Empty>(a)?;
                let scenes = self
                    .scenes
                    .iter()
                    .map(|(&k, v)| v.summary(k))
                    .collect::<Vec<_>>();
                Ok(
                    json!({"scenes":scenes,"undo":self.undo.back().map(|d|&d.tx),"redo":self.redo.last().map(|d|&d.tx)}),
                )
            }
            SceneDescribe => {
                let key = id(&parse::<api::SceneDescribe>(a)?.scene_id)?;
                let mut v = self.entry(key)?.summary(key);
                v["undo"] = json!(self.undo.back().map(|d| &d.tx));
                v["redo"] = json!(self.redo.last().map(|d| &d.tx));
                Ok(v)
            }
            SceneQuery => self.page(parse(a)?),
            EntityGet => {
                let p: api::EntityGet = parse(a)?;
                entity(&self.entry(id(&p.scene_id)?)?.world, id(&p.entity_id)?)
            }
            TransformGet => {
                let p: api::TransformGet = parse(a)?;
                let w = &self.entry(id(&p.scene_id)?)?.world;
                let k = id(&p.entity_id)?;
                Ok(
                    json!({"transform":local(&w.get(k).ok_or(ABSENT)?.transform),"global":w.global(k),"world_bounds":w.bounds(k)}),
                )
            }
            ComponentGet => {
                let p: api::ComponentGet = parse(a)?;
                let w = &self.entry(id(&p.scene_id)?)?.world;
                let k = id(&p.entity_id)?;
                Ok(json!({"value":component(w,k,&w.get(k).ok_or(ABSENT)?,&p.component)?}))
            }
            Preview => {
                self.check(r)?;
                let mut d = self.plan(op, r)?;
                if !d.after.is_empty() {
                    d.tx = format!("tx{}", self.revision + 1);
                    self.check_budget(&d)?;
                }
                self.entry(d.scene)?
                    .world
                    .validate(&d.after)
                    .map_err(domain)?;
                Ok(d.preview())
            }
            _ => Err(INVALID),
        }
    }
    fn page(&self, p: api::SceneQuery) -> Result<Value> {
        let s = id(&p.scene_id)?;
        let w = &self.entry(s)?.world;
        let limit = p.limit.unwrap_or(50);
        if !(1..=200).contains(&limit) {
            return Err(INVALID);
        }
        let prefix = format!("{}:{s}:", self.revision);
        let mut start = Id::nil();
        if let Some(cursor) = p.cursor {
            start = id(cursor.strip_prefix(&prefix).ok_or(CURSOR)?).map_err(|_| CURSOR)?;
            if w.get(start).is_none() {
                return Err(CURSOR);
            }
        }
        let mut keys = w.ids().filter(move |k| *k > start);
        let mut rows = Vec::new();
        for k in keys.by_ref().take(limit) {
            rows.push(entity(w, k)?);
            start = k;
        }
        Ok(json!({"entities":rows,"next_cursor":keys.next().map(|_|format!("{prefix}{start}"))}))
    }
    fn fresh(&self, v: Option<String>) -> Result<Id> {
        let k = v.as_deref().map(id).transpose()?.unwrap_or_else(Id::new_v4);
        if self.used.contains(&k) {
            Err(DUP)
        } else {
            Ok(k)
        }
    }
    fn plan(&self, op: SceneOp, r: &Request) -> Result<Change> {
        let mut d = Change {
            scene: Id::nil(),
            new_scene: None,
            before: Delta::new(),
            after: Delta::new(),
            tx: String::new(),
        };
        if op == SceneOp::SceneCreate {
            let p: api::SceneCreate = parse(&r.args)?;
            d.scene = self.fresh(p.id)?;
            d.new_scene = Some(name(p.name)?);
            return Ok(d);
        }
        if matches!(op, SceneOp::Apply | SceneOp::Preview) {
            let steps = r.args["commands"].as_array().ok_or(INVALID)?;
            if steps.len() > 500 || steps.iter().any(|v| !v.is_object()) {
                return Err(INVALID);
            }
            let p: api::Batch = parse(&r.args)?;
            d.scene = id(&p.scene_id)?;
            if !(1..=500).contains(&p.commands.len()) {
                return Err(INVALID);
            }
            for mut step in p.commands {
                if step.operation == "entity.create" && !step.args["id"].is_string() {
                    return Err(INVALID);
                }
                if step.version != 1 {
                    return Err((
                        Code::UnsupportedVersion,
                        "/args/commands",
                        "Versão de passo inválida.",
                    ));
                }
                if step
                    .args
                    .as_object_mut()
                    .ok_or(INVALID)?
                    .insert("scene_id".into(), json!(p.scene_id))
                    .is_some()
                {
                    return Err(INVALID);
                }
                self.stage(&mut d, &step.operation, &step.args)?;
            }
        } else {
            d.scene = id(r.args["scene_id"].as_str().ok_or(INVALID)?)?;
            self.stage(&mut d, &r.operation, &r.args)?;
        }
        let w = &self.entry(d.scene)?.world;
        d.after.retain(|k, v| {
            let old = w.get(*k);
            if old == *v {
                false
            } else {
                d.before.insert(*k, old);
                true
            }
        });
        Ok(d)
    }
    fn stage(&self, d: &mut Change, op: &str, a: &Value) -> Result<()> {
        // Serde aceita sequências posicionais para structs. A API JSON exige objetos.
        if a["mesh"].is_array() || a["transform"].is_array() {
            return Err(INVALID);
        }
        let w = &self.entry(d.scene)?.world;
        if op == "entity.create" {
            let p: api::EntityCreate = parse(a)?;
            let k = self.fresh(p.id)?;
            if d.after.contains_key(&k) {
                return Err(DUP);
            }
            let mut record = Record {
                name: name(p.name)?,
                parent: p.parent.as_deref().map(id).transpose()?,
                mesh: p.mesh.map(mesh).transpose()?,
                visible: p.visible,
                ..Default::default()
            };
            if let Some(t) = p.transform {
                patch(&mut record.transform, t)?
            }
            d.after.insert(k, Some(record));
            return Ok(());
        }
        let k = id(a["entity_id"].as_str().ok_or(INVALID)?)?;
        let slot = d.after.entry(k).or_insert_with(|| w.get(k));
        let rec = slot.as_mut().ok_or(ABSENT)?;
        match op {
            "entity.delete" => {
                parse::<api::EntityDelete>(a)?;
                *slot = None
            }
            "entity.rename" => rec.name = name(parse::<api::EntityRename>(a)?.name)?,
            "entity.reparent" => {
                a.get("parent").ok_or(INVALID)?;
                rec.parent = parse::<api::EntityReparent>(a)?
                    .parent
                    .as_deref()
                    .map(id)
                    .transpose()?
            }
            "transform.set" => patch(&mut rec.transform, parse::<api::TransformSet>(a)?.transform)?,
            "component.add" => {
                let p: api::ComponentAdd = parse(a)?;
                edit(rec, &p.component, Some(p.value), true)?
            }
            "component.set" => {
                let p: api::ComponentSet = parse(a)?;
                edit(rec, &p.component, Some(p.value), false)?
            }
            "component.remove" => {
                let p: api::ComponentRemove = parse(a)?;
                edit(rec, &p.component, None, false)?
            }
            _ => return Err(INVALID),
        }
        Ok(())
    }
    fn publish(&mut self, d: &Change, reverse: bool) -> Result<()> {
        if let Some(n) = &d.new_scene {
            if reverse {
                self.scenes.remove(&d.scene);
            } else {
                self.scenes.insert(
                    d.scene,
                    Entry {
                        name: n.clone(),
                        world: Scene::default(),
                    },
                );
                self.used.insert(d.scene);
            }
        } else {
            let delta = if reverse { &d.before } else { &d.after };
            self.scenes
                .get_mut(&d.scene)
                .ok_or(ABSENT)?
                .world
                .apply(delta)
                .map_err(domain)?;
            self.used.extend(delta.keys().copied());
        }
        self.revision += 1;
        Ok(())
    }
    fn travel(&mut self, r: &Request, reverse: bool) -> Result<Value> {
        let p: api::History = parse(&r.args)?;
        let blocked = (
            Code::HistoryBlocked,
            "/args/transaction_id",
            "Confira o topo global em scene.describe.",
        );
        let d = if reverse {
            self.undo.pop_back()
        } else {
            self.redo.pop()
        }
        .ok_or(blocked)?;
        let result = if d.tx == p.transaction_id {
            self.publish(&d, reverse).map(|_| d.report(false, reverse))
        } else {
            Err(blocked)
        };
        if result.is_ok() {
            if reverse {
                self.undo_bytes -= d.bytes()
            } else {
                self.undo_bytes += d.bytes()
            }
        }
        if reverse == result.is_ok() {
            self.redo.push(d)
        } else {
            self.undo.push_back(d)
        }
        result
    }
    pub(super) fn execute(&mut self, op: SceneOp, r: &Request) -> Result<(u64, Value)> {
        let key = r
            .request_id
            .as_ref()
            .filter(|s| !s.trim().is_empty() && s.len() <= 256)
            .ok_or((
                Code::InvalidArgument,
                "/request_id",
                "Informe uma chave de até 256 bytes.",
            ))?;
        let input = encode(r)?;
        if let Some((prev, rev, value)) = self.receipts.get(key) {
            if *prev != input {
                return Err((
                    Code::IdempotencyMismatch,
                    "/request_id",
                    "Chave já utilizada por outro pedido.",
                ));
            }
            return Ok((*rev, value.clone()));
        }
        self.check(r)?;
        let value = if matches!(op, SceneOp::Undo | SceneOp::Redo) {
            self.travel(r, op == SceneOp::Undo)?
        } else {
            let mut d = self.plan(op, r)?;
            if d.new_scene.is_none() && d.after.is_empty() {
                d.report(false, false)
            } else {
                d.tx = format!("tx{}", self.revision + 1);
                let bytes = self.check_budget(&d)?;
                let report = d.report(false, false);
                self.publish(&d, false)?;
                self.redo.clear();
                while self.undo.len() >= self.max_entries
                    || self.undo_bytes > self.max_bytes - bytes
                {
                    if let Some(old) = self.undo.pop_front() {
                        self.undo_bytes -= old.bytes()
                    }
                }
                self.undo_bytes += bytes;
                self.undo.push_back(d);
                report
            }
        };
        self.receipts
            .insert(key.clone(), (input, self.revision, value.clone()));
        Ok((self.revision, value))
    }
}
fn edit(rec: &mut Record, c: &str, value: Option<Value>, add: bool) -> Result<()> {
    let present = match c {
        "engine.name" | "engine.transform" => true,
        "engine.visibility" => rec.visible.is_some(),
        "engine.mesh_renderer" => rec.mesh.is_some(),
        _ => return Err(INVALID),
    };
    if add == present {
        return Err(if add { INVALID } else { ABSENT });
    }
    match c {
        "engine.name" => {
            rec.name = name(
                value
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .ok_or(INVALID)?,
            )?
        }
        "engine.transform" => patch(&mut rec.transform, parse(value.as_ref().ok_or(INVALID)?)?)?,
        "engine.visibility" => {
            rec.visible = value.map(|v| v.as_bool().ok_or(INVALID)).transpose()?
        }
        "engine.mesh_renderer" => rec.mesh = value.map(|v| mesh(parse(&v)?)).transpose()?,
        _ => return Err(INVALID),
    }
    Ok(())
}
