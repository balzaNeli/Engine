use engine_core::scene::{Id, MeshRenderer, Record, Scene, SceneError, Transform};

#[test]
fn identity_and_right_handed_rotation() -> Result<(), SceneError> {
    let mut scene = Scene::default();
    let root = Id::from_u128(1);
    let child = Id::from_u128(2);
    let mut parent = Record::default();
    scene.apply(
        &[
            (root, Some(parent.clone())),
            (child, Some(node(Some(root)))),
        ]
        .into(),
    )?;
    assert_eq!(
        scene.global(root),
        Some([
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.
        ])
    );
    // +90° em Y leva o eixo X para -Z. A translação do pai é aplicada por último.
    parent.transform.rotation = [0., 1., 0., 1.];
    parent.transform.position = [3., 0., 0.];
    scene.apply(&[(root, Some(parent))].into())?;
    let world = scene.global(child).ok_or(SceneError::MissingParent)?;
    assert!((world[12] - 3.).abs() < 1e-5 && (world[14] + 1.).abs() < 1e-5);
    Ok(())
}

fn node(parent: Option<Id>) -> Record {
    Record {
        parent,
        transform: Transform {
            position: [1., 0., 0.],
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn reapplying_records_preserves_rotations() -> Result<(), SceneError> {
    let mut scene = Scene::default();
    let id = Id::from_u128(1);
    for i in 1..100 {
        let mut record = node(None);
        record.transform.rotation = [i as f32, 2., 3., 4.];
        scene.apply(&[(id, Some(record))].into())?;
        let stored = scene.get(id);
        scene.apply(&[(id, stored.clone())].into())?;
        assert_eq!(scene.get(id), stored);
    }
    Ok(())
}

#[test]
fn deep_graph_is_atomic() {
    let mut scene = Scene::default();
    let root = Id::from_u128(10000);
    let leaf = Id::from_u128(1);
    let chain = (1..=10000)
        .map(|i| {
            (
                Id::from_u128(i),
                Some(node((i < 10000).then(|| Id::from_u128(i + 1)))),
            )
        })
        .collect();
    assert_eq!(scene.apply(&chain), Ok(()));
    assert_eq!(scene.global(leaf).map(|m| m[12]), Some(10000.));
    assert_eq!(
        scene.apply(&[(root, Some(node(Some(leaf))))].into()),
        Err(SceneError::Cycle)
    );
    assert_eq!(
        scene.apply(&[(root, None)].into()),
        Err(SceneError::MissingParent)
    );
    assert_eq!(scene.get(root), Some(node(None)));
    assert_eq!(scene.children(root), vec![Id::from_u128(9999)]);
}

#[test]
fn transforms_bounds_and_slot_reuse() {
    let mut scene = Scene::default();
    let a = Id::from_u128(1);
    let b = Id::from_u128(2);
    let mut parent = node(None);
    parent.transform.scale = [-2., 1., 1.];
    let mut child = node(Some(a));
    child.mesh = Some(MeshRenderer {
        mesh: "builtin:cube".into(),
        material: String::new(),
    });
    assert_eq!(
        scene.apply(&[(a, Some(parent)), (b, Some(child.clone()))].into()),
        Ok(())
    );
    assert_eq!(scene.bounds(b), Some([[-2., -0.5, -0.5], [0., 0.5, 0.5]]));
    child.parent = None;
    assert_eq!(scene.apply(&[(a, None), (b, Some(child))].into()), Ok(()));
    assert_eq!(scene.get(a), None);
    assert_eq!(scene.ids().collect::<Vec<_>>(), vec![b]);
    assert_eq!(scene.global(b).map(|m| m[12]), Some(1.));
}

#[test]
fn reject_invalid_data_and_overflow_in_untouched_child() {
    let mut scene = Scene::default();
    let a = Id::from_u128(1);
    let b = Id::from_u128(2);
    let mut child = node(Some(a));
    child.transform.scale = [2.; 3];
    assert_eq!(
        scene.apply(&[(a, Some(node(None))), (b, Some(child))].into()),
        Ok(())
    );
    for scale in [0., f32::NAN, f32::MAX] {
        let mut bad = node(None);
        bad.transform.scale = [scale; 3];
        assert_eq!(
            scene.validate(&[(a, Some(bad))].into()),
            Err(SceneError::InvalidTransform)
        );
    }
    assert_eq!(
        Transform {
            rotation: [0.; 4],
            ..Default::default()
        }
        .normalized(),
        Err(SceneError::InvalidTransform)
    );
    assert_eq!(
        scene.validate(&[(Id::nil(), Some(node(None)))].into()),
        Err(SceneError::InvalidId)
    );
}
