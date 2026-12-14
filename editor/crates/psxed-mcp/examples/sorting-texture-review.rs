//! Append two closeups to the standard route and compare against a saved baseline.
//! Run from the editor root with an editor-enabled frontend and the eight standard
//! views already captured into texture-before and texture-after:
//!
//! ```text
//! OUT=../PSoXide/output/cortex-plan
//! cargo run -p psxed-mcp --example sorting-views -- projects/cortex-sorting "$OUT/texture-after" --route
//! cargo run -p psxed-mcp --example sorting-texture-review -- projects/cortex-sorting "$OUT"
//! ```
//!
//! Run with --closeups after the output path on the original project to capture
//! just its two details. That mode never overwrites existing baseline images.
use base64::{engine::general_purpose::STANDARD, Engine};
use psxed_mcp::shot::{eye_shot, heading_toward, render, RenderOpts};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let project = PathBuf::from(args.next().ok_or("expected project directory")?);
    let out = PathBuf::from(args.next().ok_or("expected review directory")?);
    let baseline = match args.next() {
        None => false,
        Some(arg) if arg == "--closeups" => true,
        _ => return Err("expected --closeups or no flag".into()),
    };
    let frontend = PathBuf::from(
        env::var_os("PSOXIDE_FRONTEND").unwrap_or_else(|| "target/debug/psoxide-emulator".into()),
    );
    let before = out.join("texture-before");
    let after = out.join("texture-after");
    let output = if baseline { &before } else { &after };
    let opts = RenderOpts {
        hide_overlays: true,
        ..RenderOpts::default()
    };
    for (name, eye, target) in [
        ("intake", [128960, 2368, 10176], [130304, 1472, 5440]),
        ("tread", [131200, 2048, 14912], [126720, 640, 14528]),
    ] {
        let file = output.join(format!("{name}.png"));
        let (yaw, pitch) = heading_toward(eye, target)?;
        let png = render(&frontend, &project, eye_shot(eye, yaw, pitch), opts, output)?;
        if baseline && file.exists() {
            if fs::read(&file)? != png {
                return Err(format!("baseline mismatch for {}", file.display()).into());
            }
        } else {
            fs::write(&file, png)?;
        }
    }
    if baseline {
        return Ok(());
    }
    let mut pairs = Vec::new();
    for (name, label) in [
        ("stairs", "Landing"),
        ("cradle", "Cradle"),
        ("intake", "Intake"),
        ("overlook", "Overlook"),
        ("tread", "Treads"),
        ("return", "Ascent"),
        ("gallery", "Gallery"),
        ("west", "West hall"),
        ("turn", "Elbow"),
        ("slit", "Recess"),
    ] {
        let path = format!("{name}.png");
        let old = fs::read(before.join(&path))?;
        let new = fs::read(after.join(&path))?;
        let changed = old != new;
        for image in [&old, &new] {
            let frame = image::load_from_memory(image)?;
            if (frame.width(), frame.height()) != (640, 480) {
                return Err(format!("unexpected preview dimensions in {path}").into());
            }
        }
        println!(
            "{label}: {}",
            if changed { "different" } else { "identical" }
        );
        let url = |png: &[u8]| format!("data:image/png;base64,{}", STANDARD.encode(png));
        pairs.push((label, url(&old), url(&new), changed));
    }
    let html = include_str!("sorting/texture-review.html")
        .replace("/*CAPTURES*/[]", &serde_json::to_string(&pairs)?);
    fs::write(out.join("texture-review.html"), html)?;
    Ok(())
}
