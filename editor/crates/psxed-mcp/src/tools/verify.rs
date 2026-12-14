//! VERIFY: screenshots from chosen poses and headless playtests.

use std::path::PathBuf;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::ErrorData;
use schemars::JsonSchema;
use serde::Deserialize;

use psxed_mcp::route::{self, Leg};
use psxed_mcp::shot::{self, ShotSpec};
use psxed_mcp::{cost, play, track};

use super::{png_block, EditorServer};

/// Most shots one screenshot call renders.
const MAX_SHOTS: usize = 8;
#[derive(Debug, Deserialize, JsonSchema)]
struct CadenceReq {
    /// Saved emulator run directory containing route.csv.
    run_dir: PathBuf,
    /// Compare run_dir against this saved run. Both need identical tape.csv
    /// files and full coverage of the explicit first_poll and end_poll range.
    reference_dir: Option<PathBuf>,
    /// First controller poll, inclusive. Omit to include boot.
    first_poll: Option<u64>,
    /// End controller poll, exclusive. Omit for the whole remainder.
    end_poll: Option<u64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct PressureReq {
    /// Saved profile directory containing route.csv and window-samples.tsv.
    run_dir: PathBuf,
    /// Start of the reference 100-refresh window, a multiple of 100.
    reference_tick: usize,
    /// Start of the window to investigate, a multiple of 100.
    target_tick: usize,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct GridDrawReq {
    /// Directory printed by the diagnostic replay containing guest.log.
    run_dir: PathBuf,
    /// First camera-pose simulation tick, inclusive. Defaults to zero.
    first_tick: Option<u32>,
    /// Stop before this simulation tick. Defaults to the end of the replay.
    end_tick: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ScreenshotReq {
    /// Scene index. Omit for the first scene with a grid world.
    scene: Option<usize>,
    /// A single shot, given inline (position/look_at, or target/node with
    /// distance, yaw, pitch). With `shots`, only its hide_player, hide_actors,
    /// hide_overlays and clean are used, as the default for every shot.
    #[serde(flatten)]
    single: ShotSpec,
    /// Several shots in one call (at most 8), each a pose of its own.
    shots: Option<Vec<ShotSpec>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct PlaytestReq {
    /// A scripted pad route: legs of `polls` ticks with a left stick (or a
    /// `dir`), a camera stick and held buttons, played after a warm-up while
    /// the level loads. With a route the run reports frame cost and returns
    /// selected frames. Without one, the older fixed-schedule run is used.
    route: Option<Vec<Leg>>,
    /// Route only: polls (ticks, 60 a second) before the first leg, while the
    /// level loads. A CROSS tap clears any screen that waits for one. Default
    /// 450, about when a small grid level starts; raise it for a big level.
    warmup_polls: Option<u32>,
    /// Route only: which frames to return, as polls AFTER the route starts
    /// (0 is the first leg's first poll). Default: four evenly spaced through
    /// the route. The nearest captured frame is used (within a few ticks).
    frames: Option<Vec<u32>>,
    /// Route only: record the player's position every update (the guest's
    /// camera-pose-log feature) and report where the player was at each
    /// returned frame, plus the start, end and height range of the path.
    /// Reports camera collisions with route polls, minimum camera arm
    /// lengths and player locations in editor units. The logging costs a little
    /// guest time, so for a precise cost read run once without it. Default
    /// false.
    track_player: Option<bool>,
    /// Visit up to 64 ordered grounded boxes on the route, each [[minX,minY,minZ],[maxX,maxY,maxZ]] in editor units. Enables tracking.
    ground_zones: Option<Vec<[[i32; 3]; 2]>>,
    /// Verify the first grapple in a route. Give the expected grounded player
    /// position [x,y,z] in editor units. Requires 30 attached and then 30
    /// grounded ticks within [128,32,128] of the landing. Enables tracking.
    grapple_landing: Option<[i32; 3]>,
    /// Require a charged heavy strike on one enemy from this landing.
    /// Needs grapple_landing and a Cortex stance-exchange diagnostic disc.
    grapple_strike: Option<bool>,
    /// Route only: build the disc with the guest's emulator-telemetry feature
    /// so the cost summary has render and world cycles per frame. Default
    /// true for a route. It costs guest RAM, so a level near the cap may not
    /// link with it: when you did not ask for it explicitly the build falls
    /// back to a plain disc and the summary is frame cadence from the
    /// emulator's route log, with a note. Pass false to skip the attempt.
    telemetry: Option<bool>,
    /// Route only. Include emulator CPU costs per displayed frame and stall breakdown. Defaults to false. When enabled guest telemetry defaults to false.
    cpu_cycles: Option<bool>,
    /// Controller polls to run for (no route). One poll is one simulation
    /// tick. Under about 3000 the run is still in the menu and loading flow;
    /// 7000 reaches gameplay. Default 7000.
    polls: Option<u32>,
    /// Reuse the disc from the last build instead of building (saved projects
    /// only: a staged document always rebuilds). Default false; the build
    /// takes about half a minute and the run a further one to two.
    skip_build: Option<bool>,
    /// No route: button schedule, `tick:button[:hold]` comma separated.
    /// Defaults to tapping cross through the title, the world message and
    /// the mid-load splash, all of which wait on it.
    press: Option<String>,
    /// No route: hold the left stick forward. Default true.
    walk: Option<bool>,
}

#[rmcp::tool_router(router = verify_router, vis = "pub(super)")]
impl EditorServer {
    #[rmcp::tool(
        description = "Compare instruction samples per refresh and per displayed frame in two 100-refresh windows of one Cortex release profile. Use emulator route ticks from the profile summary. Reports subsystem totals and ranks functions by added samples per frame. Samples measure instruction activity, not stall cycles."
    )]
    async fn route_pressure(
        &self,
        Parameters(req): Parameters<PressureReq>,
    ) -> Result<CallToolResult, ErrorData> {
        let read = |file: &str| {
            let path = req.run_dir.join(file);
            std::fs::read_to_string(&path)
                .map_err(|e| ErrorData::invalid_params(format!("{} {e}", path.display()), None))
        };
        let report = cost::compare_windows(
            &read("route.csv")?,
            &read("window-samples.tsv")?,
            req.reference_tick,
            req.target_tick,
        )
        .map_err(|e| ErrorData::invalid_params(e, None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(report)]))
    }

    #[rmcp::tool(
        description = "Measure display cadence in a saved emulator route.csv over a controller poll range. Use this for release builds without guest telemetry. Reports actual recorded poll bounds, bus-time FPS, complete intervals over the two-refresh budget and the worst gap. Use controller polls, not camera ticks."
    )]
    async fn route_cadence(
        &self,
        Parameters(req): Parameters<CadenceReq>,
    ) -> Result<CallToolResult, ErrorData> {
        let path = req.run_dir.join("route.csv");
        let log = std::fs::read_to_string(&path)
            .map_err(|e| ErrorData::invalid_params(format!("{} {e}", path.display()), None))?;
        let invalid = |e: String| ErrorData::invalid_params(e, None);
        let route = cost::Table::parse(&log).map_err(invalid)?;
        let report = if let Some(reference) = req.reference_dir {
            let (Some(first), Some(end)) = (req.first_poll, req.end_poll) else {
                return Err(invalid("Comparison needs first_poll and end_poll".into()));
            };
            let read = |path: PathBuf| {
                std::fs::read(&path).map_err(|e| invalid(format!("{} {e}", path.display())))
            };
            let csv = String::from_utf8(read(reference.join("route.csv"))?)
                .map_err(|e| invalid(e.to_string()))?;
            let baseline = cost::Table::parse(&csv).map_err(invalid)?;
            cost::compare_cadence(
                (&baseline, &read(reference.join("tape.csv"))?),
                (&route, &read(req.run_dir.join("tape.csv"))?),
                first,
                end,
            )
        } else {
            cost::route_window(&route, req.first_poll.unwrap_or(0), req.end_poll)
        }
        .map_err(invalid)?;
        Ok(CallToolResult::success(vec![ContentBlock::text(report)]))
    }

    #[rmcp::tool(
        description = "Rank rooms by submitted grid geometry in a saved diagnostic replay. Reports peak ticks, projected vertices, packets and distant tile replacements. Use camera-pose simulation ticks, independent of display ticks and input polls. Requires a run directory from scripts/cortex/crosscut.sh."
    )]
    async fn grid_draw_report(
        &self,
        Parameters(req): Parameters<GridDrawReq>,
    ) -> Result<CallToolResult, ErrorData> {
        let path = req.run_dir.join("guest.log");
        let log = std::fs::read_to_string(&path)
            .map_err(|e| ErrorData::invalid_params(format!("{} {e}", path.display()), None))?;
        let report = psxed_mcp::draws::report(
            &log,
            req.first_tick.unwrap_or(0),
            req.end_tick.unwrap_or(u32::MAX),
        )
        .map_err(|e| ErrorData::invalid_params(e, None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(report)]))
    }

    #[rmcp::tool(
        description = "Render the editor's 3D preview (the PS1 renderer) from one or several camera poses. Poses: an EXACT eye (position plus look_at, or yaw_deg and pitch_deg; the camera is at position, no orbit) or an orbit around a target point or a node with distance, yaw and pitch. Heading: yaw_deg 0 looks north (-Z), 90 west (-X), 180 south, 270 east; pitch_deg positive looks UP (an orbit's raw pitch is the other way round). Up to 8 shots in one call via shots. It renders the STAGED document, saved or not. hide_player, hide_actors, hide_overlays (entity bounds boxes and light bulbs) or clean (all three; the preview has no HUD) leave things out: a shot from the entrance is inside the player's model unless hide_player is set. All positions are editor units (a new grid project's sector is 1280); use grid_plan for layout and this for materials, lighting, scale and whether a pose actually sees what you meant."
    )]
    async fn screenshot(
        &self,
        Parameters(req): Parameters<ScreenshotReq>,
    ) -> Result<CallToolResult, ErrorData> {
        let frontend = self.frontend_path()?;
        // The hiding switches given beside `shots` are the default for every
        // shot that does not set its own.
        let defaults = req.single.clone();
        let specs: Vec<ShotSpec> = match req.shots {
            Some(list) if !list.is_empty() => list
                .into_iter()
                .map(|mut spec| {
                    spec.hide_player = spec.hide_player.or(defaults.hide_player);
                    spec.hide_actors = spec.hide_actors.or(defaults.hide_actors);
                    spec.hide_overlays = spec.hide_overlays.or(defaults.hide_overlays);
                    spec.clean = spec.clean.or(defaults.clean);
                    spec
                })
                .collect(),
            _ => vec![req.single],
        };
        if specs.len() > MAX_SHOTS {
            return Err(ErrorData::invalid_params(
                format!("at most {MAX_SHOTS} shots per call"),
                None,
            ));
        }
        let (solved, dirty) = self.with(|workspace| {
            let dirty = workspace.is_dirty();
            let project = workspace.document()?;
            let mut solved = Vec::new();
            for (i, spec) in specs.iter().enumerate() {
                let shot =
                    shot::solve(project, req.scene, spec).map_err(|e| format!("shot {i}: {e}"))?;
                solved.push((
                    spec.label
                        .clone()
                        .unwrap_or_else(|| format!("shot {}", i + 1)),
                    shot,
                    spec.render_opts(),
                ));
            }
            Ok((solved, dirty))
        })?;
        let mut blocks = Vec::new();
        // One scratch copy per way of hiding actors (the guard deletes it).
        let mut roots: Vec<(Option<shot::ActorHide>, psxed_mcp::edit::RenderRoot)> = Vec::new();
        for (label, shot, opts) in solved {
            let hide = opts.actor_hide();
            if !roots.iter().any(|(h, _)| *h == hide) {
                let root = self.with(|workspace| workspace.render_root_without(hide))?;
                roots.push((hide, root));
            }
            let root = &roots
                .iter()
                .find(|(h, _)| *h == hide)
                .expect("the root was just made")
                .1;
            let png = shot::render(&frontend, &root.path, shot, opts, self.scratch.as_path())
                .map_err(|error| ErrorData::internal_error(format!("{label}: {error}"), None))?;
            blocks.push(ContentBlock::text(format!(
                "{label}: {}{}{}",
                shot::describe(&shot),
                shot::describe_opts(opts),
                if dirty {
                    " (staged edits, not saved)"
                } else {
                    ""
                }
            )));
            blocks.push(png_block(&png));
        }
        Ok(CallToolResult::success(blocks))
    }

    #[rmcp::tool(
        description = "Cook the (staged) project to a real PS1 disc, boot it in the emulator and play it headlessly: the only check that the level RUNS rather than merely cooking. With `route` (legs of stick, camera and button input over polls, e.g. walk forward 300 polls) it plays that path, returns frames along it, and summarises frame cost: fps, presentation periods, and with telemetry true the render and world cycle mean, p90, max and frames over the 1,128,960-cycle 30 fps budget. Set ground_zones for ordered grounded visits. Set grapple_landing to the expected player position in editor units to check a grapple and landing. Without a route it runs the older fixed schedule. Slow: about half a minute to build, then roughly 8 seconds per thousand polls. Read port1-polls first: a run far short of the request stalled on a screen waiting for input."
    )]
    async fn playtest(
        &self,
        Parameters(req): Parameters<PlaytestReq>,
    ) -> Result<CallToolResult, ErrorData> {
        let cpu_cycles = req.cpu_cycles.unwrap_or(false);
        let zones = req.ground_zones.as_deref().unwrap_or_default();
        if !zones.is_empty()
            && (req.route.is_none()
                || req.track_player == Some(false)
                || zones.len() > 64
                || zones.iter().any(|[lo, hi]| (0..3).any(|i| lo[i] > hi[i])))
        {
            return Err(ErrorData::invalid_params(
                "ground_zones requires a tracked route and at most 64 ordered min/max boxes",
                None,
            ));
        }
        if cpu_cycles && req.route.is_none() {
            return Err(ErrorData::invalid_params("cpu_cycles needs a route", None));
        }
        if req.grapple_strike == Some(true) && req.grapple_landing.is_none() {
            return Err(ErrorData::invalid_params(
                "grapple_strike needs grapple_landing",
                None,
            ));
        }
        if req.grapple_landing.is_some() && (req.route.is_none() || req.track_player == Some(false))
        {
            return Err(ErrorData::invalid_params(
                "grapple_landing needs a route and player tracking",
                None,
            ));
        }
        let frontend = self.frontend_path()?;
        let root = self.with(|workspace| workspace.render_root())?;
        let internal = |e: String| ErrorData::internal_error(e, None);
        // A level the cook refuses fails here in a second, in the cook's words.
        self.with(|workspace| {
            let project = workspace.document()?;
            psxed_mcp::grid::read::cook_gate(project, &root.path)
        })?;
        let reuse = req.skip_build.unwrap_or(false) && !root.is_staged();
        let track = req
            .track_player
            .unwrap_or(req.grapple_landing.is_some() || !zones.is_empty());
        let routed = req.route.is_some();
        let telemetry_asked = req.telemetry;
        let mut telemetry = telemetry_asked.unwrap_or(routed && !cpu_cycles);
        let mut notes = String::new();
        let cue = if reuse {
            play::last_cue(&root.path).map_err(internal)?
        } else {
            let first = play::build_disc_with(
                &frontend,
                &root.path,
                play::GuestFeatures { telemetry, track },
            );
            match first {
                Ok(cue) => cue,
                Err(error) if telemetry && telemetry_asked.is_none() => {
                    // Not asked for by name: fall back to the plain disc.
                    telemetry = false;
                    notes.push_str(&format!(
                        "the telemetry build failed, so this is a plain disc (cost is frame cadence only): {}\n",
                        error.lines().find(|l| !l.trim().is_empty()).unwrap_or("")
                    ));
                    play::build_disc_with(
                        &frontend,
                        &root.path,
                        play::GuestFeatures {
                            telemetry: false,
                            track,
                        },
                    )
                    .map_err(internal)?
                }
                Err(error) => return Err(internal(error)),
            }
        };

        let Some(legs) = &req.route else {
            return self.legacy_playtest(&frontend, &cue, &req, &root.path);
        };
        let warmup = req.warmup_polls.unwrap_or(route::DEFAULT_WARMUP);
        let built = route::build(warmup, legs).map_err(internal)?;
        let work = self.scratch.join("playtest");
        std::fs::create_dir_all(&work)
            .map_err(|e| internal(format!("create {}: {e}", work.display())))?;
        let tape = work.join("tape.csv");
        std::fs::write(&tape, &built.csv)
            .map_err(|e| internal(format!("write {}: {e}", tape.display())))?;
        let route_len = built.polls - built.start;
        let interval = (built.polls / 50).clamp(10, 60);
        let run = play::run_route_with_cycles(
            &frontend,
            &cue,
            &work,
            &tape,
            built.polls,
            interval,
            track,
            cpu_cycles,
        )
        .map_err(internal)?;

        let mut text = notes;
        text.push_str(&run.report.route_summary(built.polls));
        text.push_str(&format!(
            "route: {} leg(s), {route_len} polls ({:.1} s) after a {warmup} poll warm-up{}\n",
            legs.len(),
            f64::from(route_len) / 60.0,
            if root.is_staged() {
                "; played the staged document (not saved)"
            } else {
                ""
            }
        ));
        match cost::summarize(
            &run.route_csv,
            run.profile_csv.as_deref(),
            u64::from(built.start),
        ) {
            Ok(summary) => text.push_str(&summary),
            Err(e) => text.push_str(&format!("frame cost unavailable: {e}\n")),
        }
        if let Some(csv) = run.cpu_cycles_csv.as_deref() {
            text.push_str(
                &cost::cpu_summary(&run.route_csv, csv, u64::from(built.start))
                    .map_err(internal)?,
            );
        }
        if telemetry && telemetry_asked == Some(true) && !text.contains("guest telemetry") {
            text.push_str(
                "telemetry was asked for but no telemetry rows came back; the disc may not have been built with it (skip_build reuses the last disc)\n",
            );
        }

        let wanted: Vec<u32> = match &req.frames {
            Some(list) if !list.is_empty() => list.clone(),
            _ => (0..4).map(|i| route_len * i / 3).collect(),
        };
        let mut failed = false;
        if track {
            let samples = track::parse(&run.log, &run.route_csv);
            if !zones.is_empty() {
                match track::ground_route(&samples, u64::from(built.start), zones) {
                    Ok(report) => text.push_str(&report),
                    Err(reason) => {
                        failed = true;
                        text.push_str(&format!("\n{reason}\n"));
                    }
                }
            }
            let polls: Vec<u64> = wanted.iter().map(|p| u64::from(*p)).collect();
            text.push_str(&track::describe(&samples, u64::from(built.start), &polls));
            text.push_str(&track::describe_events(
                &track::events(&run.log, &run.route_csv),
                u64::from(built.start),
            ));
        }
        if let Some(target) = req.grapple_landing {
            match psxed_mcp::grapple::check(&run.log, target) {
                Ok(report) => {
                    text.push_str(&format!("\n{report}\n"));
                    if req.grapple_strike == Some(true) {
                        match psxed_mcp::grapple::charged_cut(&run.log, &report) {
                            Ok(tick) => {
                                text.push_str(&format!("Charged drop connected at tick {tick}.\n"))
                            }
                            Err(reason) => {
                                failed = true;
                                text.push_str(&format!("Drop failed. {reason}\n"));
                            }
                        }
                    }
                }
                Err(reason) => {
                    failed = true;
                    text.push_str(&format!("\nGrapple failed. {reason}\n"));
                }
            }
        }
        let mut blocks = vec![ContentBlock::text(String::new())];
        let mut seen = std::collections::BTreeSet::new();
        for rel in wanted.iter().take(8) {
            let poll = u64::from(built.start) + u64::from(*rel);
            let Some((tick, path)) = play::frame_near_poll(&run.route_csv, &run.frames, poll)
            else {
                continue;
            };
            if !seen.insert(tick) {
                continue;
            }
            let png = std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|raw| shot::png_from_ppm(&raw))
                .map_err(internal)?;
            blocks.push(ContentBlock::text(format!(
                "frame near route poll {rel} (route tick {tick})"
            )));
            blocks.push(png_block(&png));
        }
        let final_png = std::fs::read(&run.final_ppm)
            .map_err(|e| e.to_string())
            .and_then(|raw| shot::png_from_ppm(&raw))
            .map_err(internal)?;
        blocks.push(ContentBlock::text("final frame".to_string()));
        blocks.push(png_block(&final_png));
        blocks[0] = ContentBlock::text(text);
        // The frames and logs are scratch; the disc is the big file.
        let _ = std::fs::remove_dir_all(work.join("frames"));
        Ok(if failed {
            CallToolResult::error(blocks)
        } else {
            CallToolResult::success(blocks)
        })
    }
}

impl EditorServer {
    fn frontend_path(&self) -> Result<PathBuf, ErrorData> {
        shot::find_frontend(self.frontend.as_deref().map(PathBuf::as_path))
            .map_err(|error| ErrorData::internal_error(error, None))
    }

    /// The fixed-schedule run: tap through the menus, optionally walk forward.
    fn legacy_playtest(
        &self,
        frontend: &std::path::Path,
        cue: &std::path::Path,
        req: &PlaytestReq,
        _project_dir: &std::path::Path,
    ) -> Result<CallToolResult, ErrorData> {
        let internal = |e: String| ErrorData::internal_error(e, None);
        let polls = req.polls.unwrap_or(7000).clamp(300, 60_000);
        let schedule = req
            .press
            .clone()
            .unwrap_or_else(|| play::menu_press_schedule(polls.min(5200)));
        let dump = self.scratch.join("playtest.ppm");
        let report = play::run_disc(
            frontend,
            cue,
            &dump,
            polls,
            &schedule,
            req.walk.unwrap_or(true),
        )
        .map_err(internal)?;
        let png = std::fs::read(&dump)
            .map_err(|e| format!("read the dumped frame: {e}"))
            .and_then(|raw| shot::png_from_ppm(&raw))
            .map_err(internal)?;
        let _ = std::fs::remove_file(&dump);
        Ok(CallToolResult::success(vec![
            ContentBlock::text(format!(
                "{}\ndisc: {}",
                report.summary(polls),
                cue.display()
            )),
            png_block(&png),
        ]))
    }
}
