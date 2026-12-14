//! Repeatable sorting hall editor views. From the editor root run
//! cargo run -p psxed-mcp --example sorting-views -- projects/rib-room-h /tmp/before
//! Add --route after the output directory for the two new corridor views.
//! Set PSOXIDE_FRONTEND to a different editor-enabled binary if needed.
//! Distances below are in sectors at 1,280 editor units per sector.
use psxed_mcp::shot::{eye_shot, heading_toward, render, RenderOpts};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let project = PathBuf::from(args.next().ok_or("expected project directory")?);
    let out = PathBuf::from(args.next().ok_or("expected output directory")?);
    let frontend = PathBuf::from(
        env::var_os("PSOXIDE_FRONTEND").unwrap_or_else(|| "target/debug/psoxide-emulator".into()),
    );
    let mut views = vec![
        ("cradle", [101.5, 2.7, 13.6], [101.5, 0.3, 6.0]),
        ("stairs", [93.5, 5.7, 12.25], [101.5, 1.3, 6.5]),
        ("gallery", [93.0, 5.0, 6.0], [101.5, 1.4, 6.5]),
        ("return", [106.0, 2.5, 12.5], [96.0, 1.6, 9.5]),
        ("overlook", [106.75, 8.55, 8.5], [100.75, 1.75, 6.0]),
        ("west", [94.0, 5.0, 7.0], [82.0, 5.2, 7.0]),
    ];
    let mode = args.next();
    if mode.as_deref() == Some(std::ffi::OsStr::new("--intake")) {
        views = vec![
            ("reveal", [9.45, 5.48, 10.3], [10.84, 4.94, 1.]),
            ("rib", [10.55, 5.78, 18.8], [10.55, 5.42, 6.]),
            ("sill", [10.2, 5., 8.5], [10.6, 4.8, 0.]),
            ("portal", [10.1, 5.65, 18.5], [10.6, 5.6, 8.]),
            ("threshold", [10.5, 5.05, 25.5], [10.5, 5.4, 9.]),
            ("crossing", [5., 5.75, 25.4], [11., 4.8, 19.]),
            ("ramp", [3.5, 3., 17.], [9., 3., 12.]),
            ("bend", [17.5, 4.96, 37.], [17.5, 5., 30.]),
            ("trench", [3.5, 1.6, 15.], [4., 5., 6.]),
            ("crown", [10.5, 5., 17.], [6., 8., 12.]),
        ];
    } else if mode.is_some_and(|arg| arg == "--route") {
        views.extend([
            ("turn", [83.6, 5.02, 9.25], [80.25, 5.15, 2.0]),
            ("slit", [81.0, 4.9, 6.5], [81.0, 5.3, 0.0]),
        ]);
    }
    let units = |v: f32| (1280. * v).round() as i32;
    for (name, position, target) in views {
        let pos = position.map(units);
        let (yaw, pitch) = heading_toward(pos, target.map(units))?;
        let shot = eye_shot(pos, yaw, pitch);
        let opts = RenderOpts {
            hide_overlays: true,
            ..RenderOpts::default()
        };
        let png = render(&frontend, &project, shot, opts, &out)?;
        let file = out.join(format!("{name}.png"));
        fs::write(&file, png).map_err(|e| e.to_string())?;
        println!("{} {pos:?} -> {:?}", file.display(), target.map(units));
    }
    Ok(())
}
