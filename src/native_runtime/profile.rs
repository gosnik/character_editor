//! Opt-in CPU profile for a complete, headless Studio preview.
use super::*;
use bevy::{
    asset::AssetApp,
    mesh::{MeshPlugin, VertexAttributeValues},
    time::TimeUpdateStrategy,
};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    time::Duration,
};

fn geometry(app: &App, entity: Entity) -> u64 {
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut digest = DefaultHasher::new();
    for &child in &world.get::<NativeInstance>(entity).unwrap().children {
        let handle = world.get::<Mesh3d>(child).unwrap();
        let mesh = meshes.get(&handle.0).unwrap();
        for key in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
            let Some(VertexAttributeValues::Float32x3(values)) = mesh.attribute(key) else {
                panic!("missing preview attribute")
            };
            for value in values {
                value.map(f32::to_bits).hash(&mut digest);
            }
        }
        if let Some(VertexAttributeValues::Float32x4(values)) =
            mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
        {
            for value in values {
                value.map(f32::to_bits).hash(&mut digest);
            }
        }
    }
    digest.finish()
}

#[test]
#[ignore = "profiles a Studio recipe supplied in CC_STUDIO_PROFILE"]
fn native_preview_cpu_profile() {
    let (path, recipe) = if let Ok(path) = std::env::var("CC_STUDIO_PROFILE") {
        let recipe: AraRecipe = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        (path, recipe)
    } else {
        let mut recipe = AraRecipe::default();
        recipe.cartoon.enabled = true;
        recipe.cartoon.strength = 1.;
        for field in ["animations", "studioFace", "faceShapes"] {
            recipe.params[field] = serde_json::json!(true);
        }
        ("default".to_owned(), recipe)
    };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), MeshPlugin))
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_nanos(
            16_666_667,
        )))
        .insert_resource(
            NativeAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap(),
        )
        .add_plugins(NativeCharacterPlugin);
    let entity = app
        .world_mut()
        .spawn((
            CharacterShape(crate::CharacterRecipe {
                customization: Some(recipe),
                ..default()
            }),
            Transform::default(),
            Visibility::Visible,
        ))
        .id();
    app.finish();
    app.cleanup();
    let start = Instant::now();
    loop {
        app.update();
        assert!(app.world().get::<CharacterBuildError>(entity).is_none());
        if app.world().get::<NativeInstance>(entity).is_some() {
            break;
        }
        assert!(start.elapsed().as_secs() < 60, "build timeout");
        std::thread::sleep(Duration::from_millis(4));
    }
    for (clip, playing) in [("idle", true), ("laugh", true), ("laugh", false)] {
        {
            app.world_mut()
                .get_mut::<CharacterShape>(entity)
                .unwrap()
                .0
                .customization
                .as_mut()
                .unwrap()
                .preview_clip = clip.to_owned();
            let mut instance = app.world_mut().get_mut::<NativeInstance>(entity).unwrap();
            assert!(instance.character.rig.is_some());
            instance.restart_clip(clip.to_owned());
            instance.playing = playing;
            instance.time = 0.49;
        }
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(
            app.world().get::<NativeInstance>(entity).unwrap().clip,
            clip
        );
        let mut frames = Vec::new();
        let mut hashes = Vec::new();
        for index in 0..90 {
            let start = Instant::now();
            app.update();
            frames.push(start.elapsed().as_micros());
            if index % 30 == 0 || index == 89 {
                hashes.push(geometry(&app, entity));
            }
        }
        frames.sort_unstable();
        assert_eq!(hashes[0] != hashes[1], playing);
        eprintln!(
            "preview {path} {clip} playing={playing} median={}us p95={}us {hashes:?}",
            frames[45], frames[85]
        );
    }
    let held = geometry(&app, entity);
    app.world_mut()
        .get_mut::<NativeInstance>(entity)
        .unwrap()
        .time = 0.295;
    app.update();
    let scrubbed = geometry(&app, entity);
    assert_ne!(scrubbed, held, "paused seek must apply");
    *app.world_mut().get_mut::<Visibility>(entity).unwrap() = Visibility::Hidden;
    app.world_mut()
        .get_mut::<NativeInstance>(entity)
        .unwrap()
        .time = 0.49;
    app.update();
    app.update();
    assert_eq!(
        geometry(&app, entity),
        scrubbed,
        "hidden previews must sleep"
    );
    *app.world_mut().get_mut::<Visibility>(entity).unwrap() = Visibility::Visible;
    app.update();
    assert_eq!(
        geometry(&app, entity),
        held,
        "showing a parked preview must apply hidden seeks"
    );
}
