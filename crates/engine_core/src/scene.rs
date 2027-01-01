//! Cena tipada em memória. Somente UUIDs atravessam a fronteira do ECS.
use glam::{Mat4, Quat, Vec3};
use hecs::{Entity, EntityBuilder, World};
use std::collections::{BTreeMap, BTreeSet};
pub use uuid::Uuid as Id;

/// Pose local em metros, rotação XYZW e escala por eixo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: [0.; 3],
            rotation: [0., 0., 0., 1.],
            scale: [1.; 3],
        }
    }
}

impl Transform {
    /// Rejeita valores não finitos, escala nula e quaternion degenerado.
    pub fn normalized(mut self) -> Result<Self, SceneError> {
        if !Vec3::from(self.position).is_finite()
            || !Vec3::from(self.scale).is_finite()
            || self.scale.contains(&0.)
        {
            return Err(SceneError::InvalidTransform);
        }
        let q = Quat::from_array(self.rotation);
        let length = q.length();
        if !length.is_finite() || length <= f32::EPSILON {
            return Err(SceneError::InvalidTransform);
        }
        self.normalize_rotation();
        Ok(self)
    }

    fn normalize_rotation(&mut self) {
        let q = Quat::from_array(self.rotation);
        // Não introduzir deriva de arredondamento em Undo/Redo.
        if (q.length_squared() - 1.).abs() > 4. * f32::EPSILON {
            self.rotation = q.normalize().to_array();
        }
    }

    fn matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            self.scale.into(),
            Quat::from_array(self.rotation),
            self.position.into(),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct MeshRenderer {
    pub mesh: String,
    pub material: String,
}

/// Estado local completo. Os filhos e a pose global são derivados.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Record {
    pub name: String,
    pub transform: Transform,
    pub parent: Option<Id>,
    pub mesh: Option<MeshRenderer>,
    pub visible: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneError {
    Cycle,
    MissingParent,
    InvalidTransform,
    InvalidId,
}

struct Name(String);
struct Parent(Id);
struct Visible(bool);

type Delta = BTreeMap<Id, Option<Record>>;

#[derive(Default)]
pub struct Scene {
    world: World,
    entities: BTreeMap<Id, Entity>,
    children: BTreeMap<Id, BTreeSet<Id>>,
    globals: BTreeMap<Id, Mat4>,
}

impl Scene {
    /// UUIDs vivos em ordem crescente.
    pub fn ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.entities.keys().copied()
    }

    pub fn get(&self, id: Id) -> Option<Record> {
        let e = *self.entities.get(&id)?;
        Some(Record {
            name: self.world.get::<&Name>(e).ok()?.0.clone(),
            transform: *self.world.get::<&Transform>(e).ok()?,
            parent: self.parent(id),
            mesh: self
                .world
                .get::<&MeshRenderer>(e)
                .ok()
                .map(|m| (*m).clone()),
            visible: self.world.get::<&Visible>(e).ok().map(|v| v.0),
        })
    }

    fn parent(&self, id: Id) -> Option<Id> {
        self.world
            .get::<&Parent>(*self.entities.get(&id)?)
            .ok()
            .map(|p| p.0)
    }

    pub fn children(&self, id: Id) -> Vec<Id> {
        self.children
            .get(&id)
            .into_iter()
            .flatten()
            .copied()
            .collect()
    }

    /// Matriz global completa por colunas.
    pub fn global(&self, id: Id) -> Option<[f32; 16]> {
        self.globals.get(&id).map(Mat4::to_cols_array)
    }

    /// AABB global em metros para o cubo unitário e o plano XZ unitário.
    pub fn bounds(&self, id: Id) -> Option<[[f32; 3]; 2]> {
        let mesh = self
            .world
            .get::<&MeshRenderer>(*self.entities.get(&id)?)
            .ok()?;
        let y = match mesh.mesh.as_str() {
            "builtin:cube" => 0.5,
            "builtin:plane" => 0.,
            _ => return None,
        };
        let m = self.globals.get(&id)?;
        let center = m.w_axis.truncate();
        let half = (m.x_axis.truncate().abs() * 0.5 + m.y_axis.truncate().abs() * y)
            + m.z_axis.truncate().abs() * 0.5;
        let (min, max) = (center - half, center + half);
        (min.is_finite() && max.is_finite()).then(|| [min.into(), max.into()])
    }

    /// Verifica identidades, grafo e poses finais sem publicar alterações.
    pub fn validate(&self, delta: &Delta) -> Result<(), SceneError> {
        self.prepare(delta).map(|_| ())
    }

    fn prepare(&self, delta: &Delta) -> Result<BTreeMap<Id, Mat4>, SceneError> {
        if delta.contains_key(&Id::nil()) {
            return Err(SceneError::InvalidId);
        }
        // Cada nova aresta parte de um filho já incluído no lote.
        // As arestas antigas bastam para encontrar todos os demais afetados.
        let mut dirty = BTreeSet::new();
        let mut stack: Vec<_> = delta.keys().copied().collect();
        while let Some(id) = stack.pop() {
            if dirty.insert(id)
                && let Some(children) = self.children.get(&id)
            {
                stack.extend(children);
            }
        }

        let mut globals = BTreeMap::new();
        let mut visiting = BTreeSet::new();
        let mut path = Vec::new();
        for &start in &dirty {
            if matches!(delta.get(&start), Some(None)) || globals.contains_key(&start) {
                continue;
            }
            let mut id = start;
            // Sobe até uma matriz conhecida, depois compõe do pai para o filho.
            let mut matrix = loop {
                if let Some(m) = globals.get(&id) {
                    break *m;
                }
                if !dirty.contains(&id) {
                    break *self.globals.get(&id).ok_or(SceneError::MissingParent)?;
                }
                if !visiting.insert(id) {
                    return Err(SceneError::Cycle);
                }
                let (parent, local) = match delta.get(&id) {
                    Some(None) => return Err(SceneError::MissingParent),
                    Some(Some(record)) => (record.parent, record.transform.normalized()?),
                    None => {
                        let e = self.entities[&id];
                        (
                            self.parent(id),
                            *self
                                .world
                                .get::<&Transform>(e)
                                .map_err(|_| SceneError::InvalidTransform)?,
                        )
                    }
                };
                path.push((id, local.matrix()));
                let Some(parent) = parent else {
                    break Mat4::IDENTITY;
                };
                id = parent;
            };
            while let Some((id, local)) = path.pop() {
                visiting.remove(&id);
                matrix *= local;
                if !matrix.is_finite() {
                    return Err(SceneError::InvalidTransform);
                }
                globals.insert(id, matrix);
            }
        }
        Ok(globals)
    }

    /// Aplica substituições e exclusões (None) juntas. Erros preservam a cena.
    pub fn apply(&mut self, delta: &Delta) -> Result<(), SceneError> {
        let globals = self.prepare(delta)?;
        let mut builder = EntityBuilder::new();
        for (&id, record) in delta {
            if let Some(parent) = self.parent(id)
                && let Some(children) = self.children.get_mut(&parent)
            {
                children.remove(&id);
                if children.is_empty() {
                    self.children.remove(&parent);
                }
            }
            if let Some(e) = self.entities.remove(&id) {
                assert!(
                    self.world.despawn(e).is_ok(),
                    "índice privado deve conter apenas entidades vivas"
                );
            }
            self.globals.remove(&id);
            if let Some(record) = record {
                let mut transform = record.transform;
                transform.normalize_rotation();
                builder.add(Name(record.name.clone())).add(transform);
                if let Some(parent) = record.parent {
                    builder.add(Parent(parent));
                    self.children.entry(parent).or_default().insert(id);
                }
                if let Some(mesh) = &record.mesh {
                    builder.add(mesh.clone());
                }
                if let Some(visible) = record.visible {
                    builder.add(Visible(visible));
                }
                self.entities.insert(id, self.world.spawn(builder.build()));
            }
        }
        self.globals.extend(globals);
        Ok(())
    }
}
