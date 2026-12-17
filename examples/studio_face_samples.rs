//! Emit the actual animation weights used by the portrait review poses.
use human_editor::native_face::sample;

fn main() {
    let mut samples = serde_json::Map::new();
    for (name, clip, time) in [
        ("rest", "idle", 0.8),
        ("speech", "talk", 0.45),
        ("laugh_trough", "laugh", 0.295),
        ("laugh", "laugh", 0.49),
    ] {
        let [_, jaw, smile, ..] = sample(time, clip);
        samples.insert(name.into(), serde_json::json!([jaw, smile]));
    }
    println!("{}", serde_json::Value::Object(samples));
}
