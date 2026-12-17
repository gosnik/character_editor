//! Native Bevy character generation and playback; host controls camera, UI and physics.
use crate::{
    CharacterBuildError, CharacterShape,
    ara::AraRecipe,
    native_assets::NativeLibrary,
    native_character::{NativeCharacter, NativePart},
    native_texture::fabric_image,
    wardrobe_assets::{CustomGarmentCatalog, native_texture_path},
};
use avian3d::prelude::*;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex, mpsc},
    time::Instant,
};

#[derive(Resource, Clone)]
pub struct NativeAssets(pub Arc<NativeLibrary>, pub Arc<CustomGarmentCatalog>);
impl NativeAssets {
    pub fn load(root: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let library = Arc::new(NativeLibrary::load(root)?);
        let garments = Arc::new(CustomGarmentCatalog::discover_for_library(&library));
        Ok(Self(library, garments))
    }
}
#[derive(Component)]
pub struct NativeInstance {
    pub character: Arc<NativeCharacter>,
    pub clip: String,
    pub playing: bool,
    pub time: f32,
    face_time: f64,
    paused_ready: bool,
    hair_head: Option<usize>,
    head_index: Option<usize>,
    /// Local displacement of the skull centre for close-up framing.
    pub head_offset: Vec3,
    hair_spring: crate::native_sway::Spring,
    pub breast_motion: crate::native_breast::BreastMotion,
    pub(crate) children: Vec<Entity>,
}
impl NativeInstance {
    pub fn restart_clip(&mut self, clip: String) {
        self.clip = clip;
        self.time = 0.;
        self.face_time = 0.;
        self.hair_spring = Default::default();
        self.breast_motion.reset();
    }

    pub fn seek_hair(&mut self) -> [f32; 2] {
        if let (Some(i), Some(rig)) = (self.hair_head, self.character.rig.as_ref()) {
            self.hair_spring = crate::native_sway::seek(rig, &self.clip, self.time, i);
        }
        self.hair_spring.weights()
    }
    /// Align a cached comparison model with the outgoing preview without
    /// copying body-specific simulation state between different rigs.
    pub fn match_preview_time(&mut self, outgoing: &Self) {
        self.clip.clone_from(&outgoing.clip);
        self.time = outgoing.time;
        self.face_time = outgoing.face_time;
        self.playing = outgoing.playing;
        self.hair_spring = outgoing.hair_spring;
        self.hair_spring.reanchor();
        self.breast_motion.reset();
    }
}
#[derive(Component)]
pub struct NativeVisual;
#[derive(Component)]
struct NativeMesh {
    normals: crate::native_normals::NormalGroups,
    face: crate::native_face::Targets,
    sway: crate::native_face::Targets,
    part: usize,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
}
enum BuildOutput {
    Model(Box<NativeCharacter>),
    Portrait {
        source: std::sync::Weak<NativeCharacter>,
        part: usize,
        material: serde_json::Value,
        image: Image,
    },
}

// Recolouring portrait details changes one texture. Preserve the fitted mesh,
// spring state, clip time and all the other material handles. Reject even a
// single unrelated edit so morphs and garment changes always refit normally.
fn portrait_change(before: &AraRecipe, after: &AraRecipe) -> Option<&'static str> {
    if !after.cartoon.enabled || after.cartoon.strength <= 0. {
        return None;
    }
    // Plush changes the fitted cross-section and its forehead anchors.
    // Its dye can still be edited in place once the new mesh is loaded.
    if (before.params["studioBrowDensity"] == "plush")
        != (after.params["studioBrowDensity"] == "plush")
    {
        return None;
    }
    let mut check = before.clone();
    let mut changed = None;
    for (name, key) in crate::native_cartoon::COMPLEXION
        .iter()
        .map(|&(_, key, _)| ("Body", key))
        .chain([
            ("Eyebrows", "studioBrowDensity"),
            ("Eyebrows", "studioBrowColour"),
        ])
        .chain(
            crate::native_cartoon::EYE_OPTIONS
                .iter()
                .map(|&(_, key, _)| ("Eyes", key)),
        )
    {
        if before.params.get(key) == after.params.get(key) {
            continue;
        }
        // Restoring the original brow tint needs the source proxy material.
        if (key == "studioBrowColour" && !after.params[key].is_string())
            || changed.is_some_and(|part| part != name)
        {
            return None;
        }
        changed = Some(name);
        if let Some(value) = after.params.get(key) {
            check.params[key] = value.clone();
        } else {
            check.params.as_object_mut()?.remove(key);
        }
    }
    if check == *after { changed } else { None }
}

type PortraitJob = (std::sync::Weak<NativeCharacter>, usize, serde_json::Value);

fn portrait_job(model: &Arc<NativeCharacter>, after: &AraRecipe) -> Option<PortraitJob> {
    let name = portrait_change(&model.recipe, after)?;
    let part = model
        .parts
        .iter()
        .position(|p| p.name == name && !p.indices.is_empty())?;
    let mut material = model.parts[part].material.clone();
    crate::native_cartoon::portrait_material(name, &mut material, &after.params);
    Some((Arc::downgrade(model), part, material))
}

struct Running {
    entity: Entity,
    recipe: AraRecipe,
    receiver: Mutex<mpsc::Receiver<Result<BuildOutput, String>>>,
}
#[derive(Resource, Default)]
pub struct NativeBuildQueue {
    pending: HashMap<Entity, (AraRecipe, Instant, Option<PortraitJob>)>,
    running: Option<Running>,
    pub status: String,
    failed: HashMap<Entity, AraRecipe>,
}
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NativePreviewPose;

pub struct NativeCharacterPlugin;
impl Plugin for NativeCharacterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NativeBuildQueue>().add_systems(
            Update,
            (queue_builds, finish_builds, animate_native.in_set(NativePreviewPose))
                .chain()
                .run_if(resource_exists::<NativeAssets>),
        );
    }
}
fn queue_builds(
    mut shapes: Query<(Entity, Ref<CharacterShape>, Option<&mut NativeInstance>)>,
    assets: Option<Res<NativeAssets>>,
    mut queue: ResMut<NativeBuildQueue>,
) {
    let Some(assets) = assets else {
        return;
    };
    if assets.is_changed() {
        queue.failed.clear();
    }
    queue.failed.retain(|e, _| shapes.get(*e).is_ok());
    queue.pending.retain(|e, _| shapes.get(*e).is_ok());
    for (entity, shape, instance) in &mut shapes {
        if let Some(recipe) = &shape.0.customization {
            if queue.failed.get(&entity) == Some(recipe) {
                continue;
            }
            let mut instance = instance;
            if let Some(instance) = instance.as_mut() {
                if instance.character.recipe.params == recipe.params
                    && instance.character.recipe.custom_targets == recipe.custom_targets
                    && instance.character.recipe.custom_garments == recipe.custom_garments
                    && instance.character.recipe.breasts == recipe.breasts
                    && instance.character.recipe.cartoon == recipe.cartoon
                {
                    if instance.clip != recipe.preview_clip {
                        instance.restart_clip(recipe.preview_clip.clone());
                    }
                    queue.pending.remove(&entity);
                    continue;
                }
            }

            if shape.is_changed()
                || (!queue.pending.contains_key(&entity)
                    && queue.running.as_ref().is_none_or(|r| r.entity != entity))
            {
                let patch = instance.and_then(|i| portrait_job(&i.character, recipe));
                queue
                    .pending
                    .insert(entity, (recipe.clone(), Instant::now(), patch));
            }
        }
    }
    if queue.running.is_some() {
        return;
    }
    // Texture edits can start immediately. Keep the slider debounce for
    // full geometry builds. Pending edits still coalesce per character.
    let next = queue
        .pending
        .iter()
        .find(|(_, (_, t, patch))| patch.is_some() || t.elapsed().as_millis() > 180)
        .map(|(&entity, _)| entity);
    if let Some(entity) = next {
        let (recipe, _, patch) = queue.pending.remove(&entity).unwrap();
        let lib = assets.0.clone();
        let job = recipe.clone();
        let (sender, receiver) = mpsc::channel();
        queue.status = "Building character in native Rust…".into();
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if let Some((source, part, material)) = patch
                    && let Some(path) = material["diffuse"]
                        .as_str()
                        .or_else(|| material["map"].as_str())
                    && let Some(path) = native_texture_path(&lib.root, path)
                    && let Some(image) = load_image(&path, true, &material)
                {
                    return Ok(BuildOutput::Portrait {
                        source,
                        part,
                        material,
                        image,
                    });
                }
                NativeCharacter::build(&lib, &job).map(|c| BuildOutput::Model(Box::new(c)))
            }))
            .unwrap_or_else(|_| Err("native build rejected inconsistent geometry".into()));
            let _ = sender.send(result);
        });
        queue.running = Some(Running {
            entity,
            recipe,
            receiver: Mutex::new(receiver),
        });
    }
}
fn finish_builds(
    mut commands: Commands,
    mut queue: ResMut<NativeBuildQueue>,
    mut shapes: Query<(&CharacterShape, Option<&mut NativeInstance>)>,
    visuals: Query<(&NativeMesh, &MeshMaterial3d<StandardMaterial>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,

    assets: Option<Res<NativeAssets>>,
) {
    let result = queue
        .running
        .as_ref()
        .and_then(|r| r.receiver.lock().ok()?.try_recv().ok());
    let Some(result) = result else {
        return;
    };
    let Some(running) = queue.running.take() else {
        return;
    };
    let Ok((shape, previous)) = shapes.get_mut(running.entity) else {
        return;
    };
    if shape.0.customization.as_ref() != Some(&running.recipe) {
        queue.status = "Discarded superseded build".into();
        return;
    }
    match result {
        Err(error) => {
            queue.failed.insert(running.entity, running.recipe.clone());
            queue.status = error.clone();
            commands
                .entity(running.entity)
                .insert(CharacterBuildError(error));
        }
        Ok(BuildOutput::Portrait {
            source,
            part,
            material,
            image,
        }) => {
            let Some(mut instance) = previous else { return };
            if !source.ptr_eq(&Arc::downgrade(&instance.character)) {
                return;
            }
            drop(source);
            let Some(handle) = instance
                .children
                .iter()
                .filter_map(|e| visuals.get(*e).ok())
                .find_map(|(mesh, handle)| (mesh.part == part).then_some(handle))
            else {
                return;
            };
            let Some(mut active) = materials.get_mut(&handle.0) else {
                return;
            };
            active.base_color_texture = Some(images.add(image));
            active.base_color = standard_material(&material).base_color;
            let model = Arc::make_mut(&mut instance.character);
            model.parts[part].material = material;
            model.recipe = running.recipe;
            commands
                .entity(running.entity)
                .remove::<CharacterBuildError>();
            queue.status = "Updated portrait texture".into();
        }
        Ok(BuildOutput::Model(character)) => {
            if let Some(previous) = previous {
                for child in &previous.children {
                    if let Ok(mut child) = commands.get_entity(*child) {
                        child.despawn();
                    }
                }
            }
            let character = Arc::new(*character);
            let mut children = vec![];
            let mut has_sway = false;
            for (part_index, part) in character.parts.iter().enumerate() {
                if part.indices.is_empty() {
                    continue;
                }
                let mut material = standard_material(&part.material);
                let map = part.material["diffuse"]
                    .as_str()
                    .or_else(|| part.material["map"].as_str());
                if let (Some(path), Some(assets)) = (map, assets.as_ref()) {
                    if let Some(texture_path) = native_texture_path(&assets.0.root, path)
                        .filter(|texture_path| texture_path.is_file())
                    {
                        material.base_color_texture =
                            load_image(&texture_path, true, &part.material)
                                .map(|image| images.add(image));
                    }
                }
                let explicit_pattern = part.material["pattern"].as_str();
                if explicit_pattern.is_some()
                    || (material.base_color_texture.is_none()
                        && part.name != "Body"
                        && part.name != "Eyes")
                {
                    if explicit_pattern == Some("studio_fibre") {
                        material.base_color_texture = Some(images.add(fabric_image(&part.material)));
                        material.base_color = Color::WHITE;
                    } else if part.material["studioAccent"] == true
                        || part.name.contains("hair")
                        || part.name.contains("Hair")
                        || part.name.contains("beard")
                        || part.name.contains("earring")
                        || part.name.contains("weapon")
                        || part.name.contains("Bicycle")
                        || part.name.contains("Tattoo")
                    {
                    } else {
                        material.base_color_texture = Some(
                            images.add(
                                assets
                                    .as_ref()
                                    .and_then(|a| {
                                        crate::native_texture::recolor_pattern(
                                            &a.0.root,
                                            &part.material,
                                        )
                                    })
                                    .unwrap_or_else(|| fabric_image(&part.material)),
                            ),
                        );
                        material.base_color = Color::WHITE;
                    }
                }
                if let Some(normal) = part.material["normal"]
                    .as_str()
                    .or_else(|| part.material["normalMap"].as_str())
                {
                    if let Some(texture_path) = assets
                        .as_ref()
                        .and_then(|assets| native_texture_path(&assets.0.root, normal))
                        .filter(|texture_path| texture_path.is_file())
                    {
                        material.normal_map_texture =
                            load_image(&texture_path, false, &serde_json::Value::Null)
                                .map(|image| images.add(image));
                    }
                }
                let (joints, weights) = character
                    .rig
                    .as_ref()
                    .map(|r| r.skin_part(part))
                    .unwrap_or_default();
                let sway = if character.recipe.params["studioFace"] == true
                    && character.recipe.params["faceShapes"] == true
                {
                    crate::native_sway::targets(part)
                } else {
                    vec![]
                };
                has_sway |= !sway.is_empty();
                let normals = crate::native_normals::NormalGroups::new(part);
                let mesh = mesh_with_groups(part, &part.positions, &normals);
                let visual = commands
                    .spawn((
                        NativeVisual,
                        NativeMesh {
                            normals,
                            part: part_index,
                            face: crate::native_face::targets(&character, part),
                            sway,
                            joints,
                            weights,
                        },
                        Mesh3d(meshes.add(mesh)),
                        MeshMaterial3d(materials.add(material)),
                        Transform::default(),
                        NoFrustumCulling,
                    ))
                    .id();
                commands.entity(running.entity).add_child(visual);
                children.push(visual);
            }
            let head_index = character.rig.as_ref()
                .and_then(|rig| rig.bones.iter().position(|b| b.name == "Head"));
            let height = character.height.max(0.2);
            let radius = (height * 0.13).clamp(0.05, height * 0.25);
            commands
                .entity(running.entity)
                .insert((
                    NativeInstance {
                        character: character.clone(),
                        clip: running.recipe.preview_clip.clone(),
                        playing: true,
                        time: 0.,
                        face_time: 0.,
                        paused_ready: false,
                        hair_spring: Default::default(),
                        hair_head: head_index.filter(|_| has_sway),
                        head_index,
                        head_offset: Vec3::ZERO,
                        breast_motion: Default::default(),
                        children,
                    },
                    Collider::compound(vec![(
                        Vec3::Y * height * 0.5,
                        Quat::IDENTITY,
                        Collider::capsule(radius, height - radius * 2.),
                    )]),
                ))
                .remove::<CharacterBuildError>();
            queue.status = format!(
                "Native Rust · {} triangles · {} parts",
                character.triangle_count(),
                character.parts.len()
            );
        }
    }
}
fn animate_native(
    time: Res<Time>,
    mut instances: Query<(&mut NativeInstance, &GlobalTransform, Option<&Visibility>)>,
    visuals: Query<(&NativeMesh, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (mut instance, root_transform, visibility) in &mut instances {
        // Studio caches one alternative for comparison. Pause hidden roots
        // before pose evaluation, facial blending and CPU skinning.
        if visibility == Some(&Visibility::Hidden) {
            if instance.paused_ready {
                instance.paused_ready = false;
            }
            continue;
        }
        // A seek, clip switch or spring reset marks the instance changed.
        // Re-evaluate once after any hidden interval, even if a seek happened
        // while this preview was parked for comparison.
        if !instance.playing && instance.paused_ready && !instance.is_changed() {
            continue;
        }
        instance.paused_ready = !instance.playing;
        if instance.playing {
            instance.time += time.delta_secs();
            instance.face_time += time.delta_secs_f64();
        } else {
            instance.face_time = instance.time as f64;
        }
        let character = instance.character.clone();
        let Some(rig) = &character.rig else {
            continue;
        };
        let mut matrices = rig.pose(&instance.clip, instance.time);
        let dt = if instance.playing {
            time.delta_secs()
        } else {
            0.
        };
        instance.breast_motion.apply(
            rig,
            &mut matrices,
            root_transform.translation(),
            dt,
            &character.recipe.breasts,
            character.recipe.params["gender"].as_f64().unwrap_or(1.) as f32,
        );
        // Animation preview stays in place; the game controller owns Avian root motion.
        if let Some(root) = rig.bones.first() {
            let moved = matrices[0].transform_point3(root.head) - root.head;
            let correction = Mat4::from_translation(Vec3::new(-moved.x, 0., -moved.z));
            for matrix in &mut matrices {
                *matrix = correction * (*matrix);
            }
        }
        if let Some(index) = instance.head_index {
            let bone = &rig.bones[index];
            let centre = bone.head.lerp(bone.tail, 0.5);
            instance.head_offset = matrices[index].transform_point3(centre) - centre;
        }
        if let Some(index) = instance.hair_head
            && dt > 0.
        {
            let head =
                root_transform.to_matrix() * crate::native_sway::head_matrix(rig, &matrices, index);
            instance.hair_spring.advance(head, dt);
        }
        let studio = character.recipe.params["studioFace"] == true;
        let mut facial = BTreeMap::new();
        let pose = if studio {
            use crate::native_face::Gesture;
            let mut pose = crate::native_face::sample(instance.face_time, &instance.clip);
            let gesture = match instance.clip.as_str() {
                "ual1:Drink" => Some(Gesture::Drink),
                "ual1:Idle_Tired_Loop" => Some(Gesture::Yawn),
                _ => None,
            };
            if let Some(gesture) = gesture
                && let Some(seconds) = rig.clip_duration(&instance.clip).filter(|s| *s > 0.)
            {
                let progress = instance.time / seconds;
                let looped = rig.clip_looped(&instance.clip).unwrap_or(false);
                gesture.apply(&mut pose, if looped { progress.rem_euclid(1.) } else { progress });
            }
            pose
        } else {
            let phase = instance.time % 4.1;
            let blink = if phase < 0.18 {
                (phase / 0.18 * std::f32::consts::PI).sin()
            } else {
                0.
            };
            facial.insert("eyeBlinkLeft".into(), blink);
            facial.insert("eyeBlinkRight".into(), blink);
            if instance.clip == "talk" {
                facial.insert("viseme_aa".into(), (instance.time * 10.).sin().abs() * 0.65);
            }
            Default::default()
        };
        for child in &instance.children {
            let Ok((binding, handle)) = visuals.get(*child) else {
                continue;
            };
            let part = &instance.character.parts[binding.part];
            if part.name == "Bicycle" {
                continue;
            }
            let source = if !binding.sway.is_empty() {
                crate::native_face::pose(part, &binding.sway, instance.hair_spring.weights())
            } else if studio {
                crate::native_face::pose(part, &binding.face, pose)
            } else {
                let offsets = instance.character.face_offsets(part, &facial);
                std::borrow::Cow::Owned(
                    part.positions
                        .iter()
                        .zip(offsets)
                        .map(|(p, d)| [p[0] + d[0], p[1] + d[1], p[2] + d[2]])
                        .collect(),
                )
            };
            if let Some(mut mesh) = meshes.get_mut(&handle.0) {
                // Reuse the position allocation while borrowing normals separately.
                let mut positions = match mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
                    Some(VertexAttributeValues::Float32x3(buffer)) => std::mem::take(buffer),
                    _ => Vec::new(),
                };
                rig.skin_positions_into(
                    &source,
                    &binding.joints,
                    &binding.weights,
                    &matrices,
                    &mut positions,
                );
                match mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
                    Some(VertexAttributeValues::Float32x3(buffer)) if buffer.len() == positions.len() => {
                        binding.normals.write(&part.indices, &positions, buffer);
                    }
                    _ => mesh.insert_attribute(
                        Mesh::ATTRIBUTE_NORMAL,
                        binding.normals.evaluate(&part.indices, &positions),
                    ),
                }
                mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
                if part.material["normal"].as_str().is_some()
                    || part.material["normalMap"].as_str().is_some()
                {
                    if let Err(error) = mesh.generate_tangents() {
                        mesh.remove_attribute(Mesh::ATTRIBUTE_TANGENT);
                        warn_once!(
                            "Cannot update normal-map tangents for {}: {error:?}",
                            part.name
                        );
                    }
                }
            }
        }
    }
}
pub fn part_mesh(part: &NativePart, positions: &[[f32; 3]]) -> Mesh {
    let groups = crate::native_normals::NormalGroups::new(part);
    mesh_with_groups(part, positions, &groups)
}

fn mesh_with_groups(
    part: &NativePart,
    positions: &[[f32; 3]],
    groups: &crate::native_normals::NormalGroups,
) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions.to_vec());
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, part.uvs.clone());
    if let Some(light) = crate::native_lips::cavity_light(part) {
        let colours: Vec<_> = light.into_iter().map(|rgba| rgba.map(|v| v as f32 / 255.)).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    }
    mesh.insert_indices(Indices::U32(part.indices.clone()));
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        groups.evaluate(&part.indices, positions),
    );
    if part.material["normal"].as_str().is_some() || part.material["normalMap"].as_str().is_some() {
        if let Err(error) = mesh.generate_tangents() {
            warn!("Cannot generate mesh tangents for {}: {error:?}", part.name);
        }
    }
    mesh
}
fn standard_material(m: &serde_json::Value) -> StandardMaterial {
    let color = crate::ara::rgb(m["color"].as_str().unwrap_or("#ffffff"));
    let glow = crate::ara::rgb(m["emissive"].as_str().unwrap_or("#000000"));
    StandardMaterial {
        emissive: Color::srgb(glow[0], glow[1], glow[2]).to_linear(),
        base_color: Color::srgba(
            color[0],
            color[1],
            color[2],
            m["opacity"].as_f64().unwrap_or(1.) as f32,
        ),
        perceptual_roughness: m["roughness"].as_f64().unwrap_or(0.7) as f32,
        metallic: m["metalness"].as_f64().unwrap_or(0.) as f32,
        alpha_mode: match m["alpha"].as_str() {
            Some("blend") => AlphaMode::Blend,
            // Match the source Ara GLB exporter and MakeHuman's cutout hair:
            // a 0.3 cutoff keeps the semi-transparent fringe pixels as dark
            // rectangular card bands around short styles.
            Some("mask") => AlphaMode::Mask(0.5),
            _ => AlphaMode::Opaque,
        },
        cull_mode: if m["doubleSided"] == true {
            None
        } else {
            Some(bevy::render::render_resource::Face::Back)
        },
        ..default()
    }
}

fn load_image(path: &std::path::Path, srgb: bool, material: &serde_json::Value) -> Option<Image> {
    let mut rgba = image::open(path).ok()?.into_rgba8();
    crate::native_texture::cartoon_texture(&mut rgba, material);
    let (width, height) = rgba.dimensions();
    let mut output = Image::new(
        bevy::render::render_resource::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        rgba.into_raw(),
        if srgb {
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb
        } else {
            bevy::render::render_resource::TextureFormat::Rgba8Unorm
        },
        RenderAssetUsages::default(),
    );
    output.sampler = bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        address_mode_u: bevy::image::ImageAddressMode::Repeat,
        address_mode_v: bevy::image::ImageAddressMode::Repeat,
        ..default()
    });
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::AssetApp, mesh::MeshPlugin};

    #[test]
    fn cutout_materials_match_the_source_half_alpha_threshold() {
        let material = standard_material(&serde_json::json!({"alpha":"mask"}));
        assert_eq!(material.alpha_mode, AlphaMode::Mask(0.5));
    }

    #[test]
    fn portrait_edits_reuse_meshes_and_keep_export_materials_current() {
        use serde_json::json;
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), MeshPlugin))
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(
                NativeAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap(),
            )
            .add_plugins(NativeCharacterPlugin);
        let mut recipe = AraRecipe::default();
        recipe.cartoon.enabled = true;
        recipe.cartoon.strength = 1.;
        recipe.params["eyebrows"] = json!("eyebrow006");
        let entity = app
            .world_mut()
            .spawn((
                CharacterShape(crate::CharacterRecipe {
                    customization: Some(recipe.clone()),
                    ..default()
                }),
                Transform::default(),
            ))
            .id();
        app.finish();
        app.cleanup();
        let wait = |app: &mut App, recipe: &AraRecipe| {
            let start = Instant::now();
            loop {
                app.update();
                assert!(app.world().get::<CharacterBuildError>(entity).is_none());
                if app
                    .world()
                    .get::<NativeInstance>(entity)
                    .is_some_and(|i| i.character.recipe == *recipe)
                {
                    return start.elapsed();
                }
                assert!(
                    start.elapsed() < Duration::from_secs(60),
                    "{}",
                    app.world().resource::<NativeBuildQueue>().status
                );
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        let elapsed = wait(&mut app, &recipe);
        eprintln!("initial fit {elapsed:?}");
        let snapshots = |app: &App| {
            let w = app.world();
            let instance = w.get::<NativeInstance>(entity).unwrap();
            let materials = w.resource::<Assets<StandardMaterial>>();
            instance
                .children
                .iter()
                .map(|&e| {
                    let part = w.get::<NativeMesh>(e).unwrap().part;
                    let handle = w.get::<MeshMaterial3d<StandardMaterial>>(e).unwrap();
                    let image = materials
                        .get(&handle.0)
                        .unwrap()
                        .base_color_texture
                        .as_ref()
                        .map(Handle::id);
                    (instance.character.parts[part].name.clone(), e, image)
                })
                .collect::<Vec<_>>()
        };
        // Retire temporary textures from the initial material setup first.
        app.update();
        let image_count = app.world().resource::<Assets<Image>>().len();
        for (key, value, part) in [
            ("studioFreckles", "full", "Body"),
            ("studioLips", "berry", "Body"),
            ("studioLids", "copper", "Body"),
            ("studioLidIntensity", "bold", "Body"),
            ("studioBrowColour", "#6c605a", "Eyebrows"),
            ("studioBrowDensity", "full", "Eyebrows"),
            ("studioIrisSize", "large", "Eyes"),
            ("studioPupil", "wide", "Eyes"),
            ("studioEyeShine", "bright", "Eyes"),
            ("studioIrisDepth", "deep", "Eyes"),
            ("studioCatchlight", "window", "Eyes"),
        ] {
            let before = snapshots(&app);
            recipe.params[key] = json!(value);
            app.world_mut()
                .get_mut::<CharacterShape>(entity)
                .unwrap()
                .0
                .customization = Some(recipe.clone());
            let elapsed = wait(&mut app, &recipe);
            eprintln!("{key} {elapsed:?}");
            // Asset tracking consumes the replaced strong handle's drop
            // event on the following frame. Repeated edits must not retain
            // every previous skin or eye atlas.
            app.update();
            assert_eq!(app.world().resource::<Assets<Image>>().len(), image_count, "{key}");
            let after = snapshots(&app);
            assert_eq!(before.len(), after.len());
            for ((name, entity, old), (next, new_entity, new)) in before.iter().zip(&after) {
                assert_eq!((name, entity), (next, new_entity));
                assert_eq!(old != new, name == part, "{name}");
            }
            let instance = app.world().get::<NativeInstance>(entity).unwrap();
            let material = &instance
                .character
                .parts
                .iter()
                .find(|p| p.name == part)
                .unwrap()
                .material;
            assert_eq!(material[key], value);
        }
        // Changing relief and undoing it must both rebuild the brow
        // geometry. A texture-only update would save a different silhouette.
        let arch = |app: &App| {
            app.world().get::<NativeInstance>(entity).unwrap().character.parts.iter()
                .find(|part| part.name == "Eyebrows").unwrap().positions.clone()
        };
        let flat = arch(&app);
        for density in ["plush", "full"] {
            recipe.params["studioBrowDensity"] = json!(density);
            app.world_mut().get_mut::<CharacterShape>(entity).unwrap().0.customization =
                Some(recipe.clone());
            wait(&mut app, &recipe);
            let current = arch(&app);
            assert_eq!(flat.len(), current.len());
            if density == "plush" {
                // Built parts are in metres. Check for at least a millimetre of lift.
                assert!(flat.iter().zip(&current).any(|(a, b)| b[1] - a[1] > 0.001));
            } else {
                assert_eq!(flat, current);
            }
        }
        let mut mixed = recipe.clone();
        mixed.params["studioLips"] = json!("rose");
        mixed.params["height"] = json!(0.93);
        assert!(portrait_change(&recipe, &mixed).is_none());
    }

    #[test]
    fn permanent_failure_is_not_retried_and_despawn_prunes_queue() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), MeshPlugin))
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(
                NativeAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap(),
            )
            .add_plugins(NativeCharacterPlugin);
        let mut recipe = AraRecipe::default();
        recipe.params["height"] = serde_json::json!(10.);
        let entity = app
            .world_mut()
            .spawn((
                CharacterShape(crate::CharacterRecipe {
                    customization: Some(recipe),
                    ..default()
                }),
                Transform::default(),
            ))
            .id();
        app.finish();
        app.cleanup();
        app.update();
        std::thread::sleep(std::time::Duration::from_millis(200));
        for _ in 0..20 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(app.world().get::<CharacterBuildError>(entity).is_some());
        for _ in 0..20 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(15));
            let queue = app.world().resource::<NativeBuildQueue>();
            assert_eq!(queue.failed.len(), 1);
            assert!(queue.running.is_none());
            assert!(queue.pending.is_empty());
        }
        app.world_mut().despawn(entity);
        app.update();
        assert!(app.world().resource::<NativeBuildQueue>().failed.is_empty());
    }
}

#[cfg(test)]
mod profile;
