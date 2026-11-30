//! Editor 3D viewport for grid projects.
//!
//! The preview renders the grid world's surfaces through the PSX-style
//! ordering-table path, and then draws the
//! project's models, lights, particles, sky, and editor overlays. The camera,
//! projection, packet limits, and material handling intentionally mirror the
//! playtest renderer so the editor is a useful approximation of console output.
//!
//! Scene geometry stays on the PSX-style path. Editor-only
//! affordances such as bounds, selection, and paint previews are
//! returned as host-drawn overlay lines so they can use fractional UI
//! strokes without PSX integer-pixel limitations.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use emulator_core::gpu::GpuCmdLogEntry;
use psx_engine::{PRIMITIVE_PACKET_SLOT_WORDS, PrimitivePacketArena, PrimitivePacketScratch};
use psx_gpu::material::{BlendMode, TextureMaterial};
use psx_gpu::ot::OrderingTable;
use psx_gpu::prim::QuadGouraud;
use psx_gpu::prim::QuadTexturedMaterial;
use psx_gpu::prim::TriGouraud;
use psx_gpu::prim::TriTextured;
use psx_gpu::prim::TriTexturedGouraud;
use psx_gte::math::{Mat3I16, Vec3I16, Vec3I32};
use psx_gte::scene as gte_scene;

use psxed_project::{
    NodeId, NodeKind, ProjectDocument, ResourceData, ResourceId, Scene, SceneNode, SkyMode,
    SkyVisibility, Transform3,
};

use crate::editor_textures::{EditorTextures, MaterialSlot};
use psxed_ui::ViewportCameraState;

mod backdrop;
mod camera;
mod depth;
mod grid;
mod grid_cache;
mod grid_light;
mod overlays;
mod particles;
mod poi;
mod primitives;
mod props;
mod shading;
mod state;

use backdrop::*;
use camera::*;
use depth::*;
use grid::*;
use overlays::*;
use particles::*;
use poi::*;
use primitives::*;
use props::*;
use shading::*;
pub(crate) use state::document_generation;
use state::*;

/// Most triangles of each kind the preview submits in one frame. A grid
/// world can put its whole face budget (16,383 faces, two triangles each at
/// worst) in front of the camera at once, so this is sized for that; the
/// scratch size is asserted against the 16 MiB OT window below. Anything
/// beyond it is counted in `PreviewScratch::dropped` and reported loudly
/// through `psxed_ui::report_preview_overflow`, never dropped silently.
const TRI_CAP: usize = 16384;
const SKY_QUAD_CAP: usize = psxed_project::SKY_CYCLORAMA_QUAD_MAX;
const PROJECTED_SKY_PACKET_WORDS: usize = if psx_engine::sky::VIEW_RAY_SKY_PACKET_WORDS
    > psx_engine::sky::VIEW_RAY_CUBE_SKY_PACKET_WORDS
{
    psx_engine::sky::VIEW_RAY_SKY_PACKET_WORDS
} else {
    psx_engine::sky::VIEW_RAY_CUBE_SKY_PACKET_WORDS
};
const PROJECTED_SKY_PACKET_SLOTS: usize =
    PROJECTED_SKY_PACKET_WORDS.div_ceil(PRIMITIVE_PACKET_SLOT_WORDS);
/// Model scratch mirrors editor-playtest's runtime model caps so the
/// editor preview exercises the same overflow behavior.
const PREVIEW_MODEL_VERTEX_CAP: usize = 1024;
const PREVIEW_MODEL_SOURCE_VERTEX_CAP: usize = PREVIEW_MODEL_VERTEX_CAP;
const PREVIEW_MODEL_FACE_CAP: usize = 2048;
const PREVIEW_MODEL_PART_CAP: usize = 128;
const PREVIEW_MODEL_COMMAND_CAP: usize = TRI_CAP;
const PREVIEW_PARTICLE_DRAW_CAP: usize = 64;
const PREVIEW_PARTICLE_MIN_SCREEN_SIZE: i16 = 2;
const PREVIEW_PARTICLE_MAX_SCREEN_SIZE: i16 = 18;
const PREVIEW_PARTICLE_TEXEL_U: u8 = 64;
const PREVIEW_PARTICLE_TEXEL_V: u8 = 0;
/// Cap on placed model-rendering nodes the editor preview will
/// render in one frame. Excess instances skip silently (the
/// manifest hasn't filtered them) -- keeps a runaway scene from
/// busting the per-frame budget.
const MAX_PREVIEW_MODEL_INSTANCES: usize = 8;
/// Cap on joints any one previewed model can carry. Matches
/// the runtime `JOINT_CAP` so a model that renders in
/// editor-playtest also renders here.
const PREVIEW_JOINT_CAP: usize = 32;
/// Ordering-table depth -- tradeoff between Z resolution and the
/// per-frame chain-walk cost. Close views of dense rooms need finer buckets than
/// the original 64-world-unit bands or adjacent trims can swap order.
const OT_DEPTH: usize = 4096;
const PREVIEW_GEOMETRY_SLOT_MIN: usize = 1;
const PREVIEW_CLEAR_SLOT: usize = OT_DEPTH - 1;
const PREVIEW_SKY_SLOT: usize = OT_DEPTH - 2;
// OT_DEPTH - 3 (the old far-vista ring slot) stays empty so the depth
// quantisation of every preview frame is unchanged.
const PREVIEW_GEOMETRY_SLOT_MAX: usize = OT_DEPTH - 4;
const OT_ADDRESS_WINDOW_BYTES: usize = 0x0100_0000;
const PREVIEW_SHADOW_DEPTH_BIAS: u32 = 128;
const PREVIEW_SHADOW_FLOOR_LIFT: i32 = 4;
const PREVIEW_SHADOW_RADIUS_SCALE_NUM: i32 = 5;
const PREVIEW_SHADOW_RADIUS_SCALE_DEN: i32 = 4;
const PREVIEW_SHADOW_RADIUS_MIN: i32 = 160;
const PREVIEW_SHADOW_RADIUS_MAX: i32 = 320;
const PREVIEW_SHADOW_UV_MAX: u8 = 63;

/// Default screen geometry -- matches the PSX 320×240 framebuffer the
/// editor's HwRenderer is sized to display.
const SCREEN_W: i32 = 320;
const SCREEN_H: i32 = 240;
const SCREEN_CX: i32 = SCREEN_W / 2;
const SCREEN_CY: i32 = SCREEN_H / 2;
/// Projection-plane distance (focal length). Bigger = narrower FOV.
const PROJ_H: i32 = 320;
const NEAR_Z: i32 = 64;
const PSX_VERTEX_MIN: i16 = -1024;
const PSX_VERTEX_MAX: i16 = 1023;
const PSX_TRI_MAX_DX: i32 = 1023;
const PSX_TRI_MAX_DY: i32 = 511;
const MAX_PREVIEW_HW_SPLIT_DEPTH: u8 = 5;
const EDITOR_PREVIEW_HOVER_STROKE_WIDTH: f32 = 1.5;
const EDITOR_PREVIEW_SELECTED_STROKE_WIDTH: f32 = 3.0;

/// Per-frame scratch -- primitives **and** OT must live in the same
/// memory region. `OrderingTable` stores 24-bit chain pointers (the
/// PS1 DMA encoding); `iter_packets` reconstructs full addresses by
/// OR-ing the OT slot's high 40 bits over the 24-bit chain entries.
/// That only works if every chained primitive sits in the same 16 MB
/// window as the OT itself -- heap-allocated `Vec<TriFlat>` lives in
/// a totally separate region on host and segfaults on dereference.
/// Keeping the array inline alongside the OT is necessary but not
/// sufficient on macOS: ASLR can place the static near the end of a
/// 16 MB window, so later arrays cross into the next window and the
/// 24-bit tag can no longer be reconstructed from the OT's high bits.
/// The 16 MB-aligned heap allocation below makes the whole scratch
/// arena live in one reconstructable address window and matches PS1's
/// flat 2 MB main RAM layout closely enough for host preview.
#[repr(C, align(16777216))]
struct PreviewScratch {
    ot: OrderingTable<OT_DEPTH>,
    depth_range: psx_engine::DepthRange,
    gte_depth_shift: u32,
    projected_sky_packets: PrimitivePacketScratch<PROJECTED_SKY_PACKET_SLOTS>,
    sky_quads: [QuadGouraud; SKY_QUAD_CAP],
    tris: [TriGouraud; TRI_CAP],
    tex_tris: [TriTexturedGouraud; TRI_CAP],
    /// Engine-side model instances render through
    /// `psx_engine::PrimitiveArena<TriTextured>` (the runtime model
    /// path emits flat-textured packets), so they keep their own
    /// pool now that world geometry rides Gouraud packets.
    model_tex_tris: [TriTextured; TRI_CAP],
    particle_quads: [QuadTexturedMaterial; PREVIEW_PARTICLE_DRAW_CAP],
    model_vertices: [psx_engine::ProjectedVertex; PREVIEW_MODEL_VERTEX_CAP],
    model_faces: [psx_engine::TexturedModelRenderFace; PREVIEW_MODEL_FACE_CAP],
    model_parts: [psx_asset::ModelPart; PREVIEW_MODEL_PART_CAP],
    model_source_vertices: [psx_asset::ModelVertex; PREVIEW_MODEL_SOURCE_VERTEX_CAP],
    model_joint_transforms: [psx_engine::JointViewTransform; PREVIEW_JOINT_CAP],
    /// `0` = next free slot in `tris` (flat-shaded);
    /// `tex_used` = next free slot in `tex_tris`.
    used: usize,
    /// Primitives or whole cells the frame could not take because a pool was
    /// full. Reported to the editor at the end of the frame.
    dropped: u32,
    sky_used: usize,
    tex_used: usize,
    model_tex_used: usize,
    particle_used: usize,
    /// Something in the frame was drawn from the animation clock.
    clock_used: bool,
    /// Host-drawn overlay lines for editor affordances. These stay
    /// outside the GP0 command log so the UI can draw fractional,
    /// overlaid strokes that are not limited by PSX integer pixels.
    overlay_lines: Vec<psxed_ui::EditorViewportOverlayLine>,
    /// GP0(02h) fill-rectangle packet: 1 tag word + 3 data words
    /// (`opcode|color`, `pack_xy(x, y)`, `pack_xy(w, h)`). Must live
    /// in the same aligned arena as the OT for the same reason the
    /// prim arrays do -- `iter_packets` reconstructs full pointers
    /// from the OT's 24-bit chain encoding plus the OT struct's high
    /// address bits, so chained packets must share that 16 MB region.
    clear_packet: [u32; 4],
}

const _: () = assert!(
    core::mem::size_of::<PreviewScratch>() <= OT_ADDRESS_WINDOW_BYTES,
    "editor preview scratch must fit in one 24-bit OT address window"
);

const EMPTY_TRI: TriGouraud =
    TriGouraud::new([(0, 0), (0, 0), (0, 0)], [(0, 0, 0), (0, 0, 0), (0, 0, 0)]);
const EMPTY_SKY_QUAD: QuadGouraud = QuadGouraud::new(
    [(0, 0), (0, 0), (0, 0), (0, 0)],
    [(0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0)],
);
const EMPTY_MODEL_TEX_TRI: TriTextured = TriTextured::new(
    [(0, 0), (0, 0), (0, 0)],
    [(0, 0), (0, 0), (0, 0)],
    0,
    0,
    (0x80, 0x80, 0x80),
);
const EMPTY_TEX_TRI: TriTexturedGouraud = TriTexturedGouraud::with_material(
    [(0, 0), (0, 0), (0, 0)],
    [(0, 0), (0, 0), (0, 0)],
    [(0x80, 0x80, 0x80); 3],
    TextureMaterial::opaque(0, 0, (0x80, 0x80, 0x80)),
);
const EMPTY_PARTICLE_QUAD: QuadTexturedMaterial = QuadTexturedMaterial::with_material(
    [(0, 0), (0, 0), (0, 0), (0, 0)],
    [(0, 0), (0, 0), (0, 0), (0, 0)],
    TextureMaterial::opaque(0, 0, (0, 0, 0)),
);

static SCRATCH: OnceLock<Mutex<Box<PreviewScratch>>> = OnceLock::new();

fn preview_scratch() -> &'static Mutex<Box<PreviewScratch>> {
    SCRATCH.get_or_init(|| Mutex::new(new_preview_scratch()))
}

fn new_preview_scratch() -> Box<PreviewScratch> {
    let mut scratch = Box::<PreviewScratch>::new_uninit();
    let ptr = scratch.as_mut_ptr();
    // SAFETY: every field is written exactly once before `assume_init`.
    // `Box::<PreviewScratch>::new_uninit()` asks the allocator for
    // the large alignment that static Mach-O sections did not
    // reliably preserve, so release builds can still reconstruct
    // 24-bit OT links from the OT's address window.
    unsafe {
        std::ptr::addr_of_mut!((*ptr).ot).write(OrderingTable::new());
        std::ptr::addr_of_mut!((*ptr).depth_range).write(psx_engine::DepthRange::new(
            4,
            (PREVIEW_GEOMETRY_SLOT_MAX as i32) << 2,
        ));
        std::ptr::addr_of_mut!((*ptr).gte_depth_shift).write(0);
        std::ptr::addr_of_mut!((*ptr).projected_sky_packets).write(PrimitivePacketScratch::ZERO);
        std::ptr::addr_of_mut!((*ptr).sky_quads).write([EMPTY_SKY_QUAD; SKY_QUAD_CAP]);
        std::ptr::addr_of_mut!((*ptr).tris).write([EMPTY_TRI; TRI_CAP]);
        std::ptr::addr_of_mut!((*ptr).tex_tris).write([EMPTY_TEX_TRI; TRI_CAP]);
        std::ptr::addr_of_mut!((*ptr).model_tex_tris).write([EMPTY_MODEL_TEX_TRI; TRI_CAP]);
        std::ptr::addr_of_mut!((*ptr).particle_quads)
            .write([EMPTY_PARTICLE_QUAD; PREVIEW_PARTICLE_DRAW_CAP]);
        std::ptr::addr_of_mut!((*ptr).model_vertices)
            .write([psx_engine::ProjectedVertex::new(0, 0, 0); PREVIEW_MODEL_VERTEX_CAP]);
        std::ptr::addr_of_mut!((*ptr).model_faces)
            .write([psx_engine::TexturedModelRenderFace::ZERO; PREVIEW_MODEL_FACE_CAP]);
        std::ptr::addr_of_mut!((*ptr).model_parts)
            .write([psx_asset::ModelPart::ZERO; PREVIEW_MODEL_PART_CAP]);
        std::ptr::addr_of_mut!((*ptr).model_source_vertices)
            .write([psx_asset::ModelVertex::ZERO; PREVIEW_MODEL_SOURCE_VERTEX_CAP]);
        std::ptr::addr_of_mut!((*ptr).model_joint_transforms)
            .write([psx_engine::JointViewTransform::ZERO; PREVIEW_JOINT_CAP]);
        std::ptr::addr_of_mut!((*ptr).used).write(0);
        std::ptr::addr_of_mut!((*ptr).dropped).write(0);
        std::ptr::addr_of_mut!((*ptr).sky_used).write(0);
        std::ptr::addr_of_mut!((*ptr).tex_used).write(0);
        std::ptr::addr_of_mut!((*ptr).model_tex_used).write(0);
        std::ptr::addr_of_mut!((*ptr).particle_used).write(0);
        std::ptr::addr_of_mut!((*ptr).clock_used).write(false);
        std::ptr::addr_of_mut!((*ptr).overlay_lines).write(Vec::new());
        std::ptr::addr_of_mut!((*ptr).clear_packet).write([0; 4]);
        scratch.assume_init()
    }
}

impl PreviewScratch {
    fn geometry_full(&self) -> bool {
        self.used >= TRI_CAP || self.tex_used >= TRI_CAP
    }
}

/// Render data for one editable 3D preview frame.
#[derive(Default)]
pub struct EditorPreviewFrame {
    /// Stamp of the build this frame came from (0: none), so a memo knows the
    /// frame it describes is the one it is asked about.
    serial: u64,
    /// PSX-style command log for the scene itself.
    pub cmd_log: Vec<GpuCmdLogEntry>,
    /// Host UI overlay lines for editor-only affordances.
    pub overlay_lines: Vec<psxed_ui::EditorViewportOverlayLine>,
}

// The two overlay entry points below exist for the pinned emulator frontend
// (`cli.rs`, `gfx.rs`), which still composites a brush surface grid and a leak
// pointfile when it assembles an editor frame. A grid world has neither, so
// both do nothing. Remove them when the frontend drops the calls.

/// No-op: the grid world has no brush surface grid.
pub(crate) fn prepend_bsp_surface_grid_overlay(
    _project: &ProjectDocument,
    _camera: ViewportCameraState,
    _grid_units: u16,
    _hidden_scene_nodes: &HashSet<NodeId>,
    _overlay_lines: &mut Vec<psxed_ui::EditorViewportOverlayLine>,
) {
}

/// No-op: the grid world has no leak pointfile.
pub(crate) fn append_bsp_leak_path_overlay(
    _project: &ProjectDocument,
    _camera: ViewportCameraState,
    _leak_path: &[[i32; 3]],
    _likely_opening: &[[i32; 3]],
    _hidden_scene_nodes: &HashSet<NodeId>,
    _overlay_lines: &mut Vec<psxed_ui::EditorViewportOverlayLine>,
) {
}

/// Build a fresh preview frame from `camera`'s orbit angles.
///
/// Even an empty scene emits its clear/sky frame so a project switch cannot
/// leave the persistent preview target showing pixels from the old scene.
#[allow(clippy::too_many_arguments)]
pub fn build_phase1_frame(
    project: &ProjectDocument,
    camera: ViewportCameraState,
    preview_bounds: bool,
    show_lights: bool,
    hidden_scene_nodes: &HashSet<NodeId>,
    selected: psxed_project::NodeId,
    character_motion: Option<psxed_ui::EditorCharacterMotionPreview>,
    selected_bounds: Option<([f32; 3], [f32; 3])>,
    entity_bounds: &[psxed_ui::EntityBounds],
    hovered_entity_node: Option<psxed_project::NodeId>,
    textures: &EditorTextures,
    assets: &crate::editor_assets::EditorAssets,
) -> EditorPreviewFrame {
    build_frame(
        project,
        camera,
        preview_bounds,
        show_lights,
        hidden_scene_nodes,
        selected,
        character_motion,
        selected_bounds,
        entity_bounds,
        hovered_entity_node,
        textures,
        assets,
        EditorPreviewFrame::default(),
        false,
    )
}

/// Build a preview frame while retaining the output vectors from a previous
/// frame. The live editor uses this path to avoid reallocating the command log
/// and overlay storage during camera navigation.
#[allow(clippy::too_many_arguments)]
pub fn build_phase1_frame_reusing(
    project: &ProjectDocument,
    camera: ViewportCameraState,
    preview_bounds: bool,
    show_lights: bool,
    hidden_scene_nodes: &HashSet<NodeId>,
    selected: psxed_project::NodeId,
    character_motion: Option<psxed_ui::EditorCharacterMotionPreview>,
    selected_bounds: Option<([f32; 3], [f32; 3])>,
    entity_bounds: &[psxed_ui::EntityBounds],
    hovered_entity_node: Option<psxed_project::NodeId>,
    textures: &EditorTextures,
    assets: &crate::editor_assets::EditorAssets,
    output: EditorPreviewFrame,
) -> EditorPreviewFrame {
    build_frame(
        project,
        camera,
        preview_bounds,
        show_lights,
        hidden_scene_nodes,
        selected,
        character_motion,
        selected_bounds,
        entity_bounds,
        hovered_entity_node,
        textures,
        assets,
        output,
        true,
    )
}

/// Both entry points. `live` is the editor's own viewport frame: only it may
/// be handed back unchanged and only it tells the editor whether the preview
/// moves with the clock. A one-shot build (the camera preview, the command line,
/// tests) leaves what the live frame remembers alone.
#[allow(clippy::too_many_arguments)]
fn build_frame(
    project: &ProjectDocument,
    camera: ViewportCameraState,
    preview_bounds: bool,
    show_lights: bool,
    hidden_scene_nodes: &HashSet<NodeId>,
    selected: psxed_project::NodeId,
    character_motion: Option<psxed_ui::EditorCharacterMotionPreview>,
    selected_bounds: Option<([f32; 3], [f32; 3])>,
    entity_bounds: &[psxed_ui::EntityBounds],
    hovered_entity_node: Option<psxed_project::NodeId>,
    textures: &EditorTextures,
    assets: &crate::editor_assets::EditorAssets,
    mut output: EditorPreviewFrame,
    live: bool,
) -> EditorPreviewFrame {
    let preview_context_node = project.active_scene().root;

    let mut scratch = preview_scratch()
        .lock()
        .expect("editor preview scratch mutex");
    let mut state = preview_state()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let document = state.observe(project);
    // A global light solve that finished since the last frame replaces the
    // flat ambient the faces were baked with.
    state.geometry.set_project_root(textures.project_root());
    state.geometry.poll_global_light();
    let key = FrameKey::new(
        document,
        state.geometry.global_light_generation(),
        camera,
        preview_bounds,
        show_lights,
        hidden_scene_nodes,
        selected,
        character_motion,
        selected_bounds,
        entity_bounds,
        hovered_entity_node,
        textures,
        assets,
    );
    if live && state.memo_hit(&key, &output) {
        // Nothing the frame is made from has changed, and nothing in it moves
        // with the clock: the frame already in `output` is the frame.
        psxed_ui::report_preview_overflow(state.memo_dropped());
        psxed_ui::publish_preview_animated(false);
        return output;
    }
    state
        .geometry
        .sync(project, document, textures.generation());
    if !live {
        // A one-shot frame has no later frame to refine in.
        state.geometry.finish_global_light();
    }
    // The gather refines in the background: keep the editor redrawing until
    // it lands.
    scratch.clock_used = state.geometry.global_light_pending();
    scratch.used = 0;
    scratch.dropped = 0;
    scratch.sky_used = 0;
    scratch.tex_used = 0;
    scratch.model_tex_used = 0;
    scratch.particle_used = 0;
    scratch.overlay_lines.clear();
    scratch.ot.clear();

    let world_camera = setup_gte_for_camera(camera);
    let grid_bounds = state.grid_bounds(project);
    scratch.depth_range =
        preview_scene_depth_range(grid_bounds, world_camera, hidden_scene_nodes, entity_bounds);
    scratch.gte_depth_shift = view_anchor().1;
    let resolved_sky = project
        .active_scene()
        .world_sky_for_node(preview_context_node)
        .unwrap_or_default()
        .resolved_for_room(false, [0; 3]);
    let preview_tick = preview_elapsed_vblanks();
    // A grid world's open ceilings show the scene sky directly.
    let grid_world = project.active_scene().world.grid().is_some();
    let sky_visible = resolved_sky.visibility == SkyVisibility::Always || grid_world;
    push_clear(&mut scratch, resolved_sky.lower_color);
    if sky_visible {
        match resolved_sky.mode {
            SkyMode::Panorama => push_cyclorama(&mut scratch, resolved_sky, world_camera),
            SkyMode::QuakeLayered | SkyMode::Cube => push_projected_scene_sky(
                &mut scratch,
                resolved_sky.mode,
                preview_view_rotation(camera),
                preview_tick,
                textures,
            ),
            SkyMode::Off => {}
        }
    }
    // The grid world renders once, against the camera GTE state installed
    // above.
    if grid_world {
        // The editor's view settings, read once here and passed down.
        walk_grid(
            project,
            textures,
            world_camera,
            &key.grid_view,
            &mut state.geometry,
            &mut scratch,
        );
    }
    // Box, Cylinder and Image props, from the geometry the cook emits.
    walk_props(
        project,
        textures,
        world_camera,
        hidden_scene_nodes,
        &mut scratch,
    );
    // POI beacons are world geometry, not host UI. Submitting them into the
    // same ordering table as the world lets nearer surfaces cover them,
    // matching the runtime beacon instead of painting through walls.
    walk_point_of_interest_beacons(
        project,
        hidden_scene_nodes,
        selected,
        hovered_entity_node,
        entity_bounds,
        preview_tick,
        &mut scratch,
    );
    // World-space light gizmos: lights draw their ring + bulb right after
    // the world, while the camera GTE state is still installed.
    if show_lights {
        walk_light_gizmos(
            project,
            world_camera,
            hidden_scene_nodes,
            selected,
            hovered_entity_node,
            &mut scratch,
        );
    }
    walk_particle_emitters(
        project,
        hidden_scene_nodes,
        textures,
        preview_tick,
        &mut scratch,
    );
    // World-space entity models: prime the camera GTE first, draw, then fall
    // through to the shared re-prime below for the bounds pass.
    let _ = setup_gte_for_camera(camera);
    // The light probes of a grid world light the models by where they stand,
    // as the cooked level does.
    let probes = project
        .active_scene()
        .world
        .grid()
        .and_then(|world| state.geometry.probe_store(world));
    walk_model_instances(
        project,
        textures,
        assets,
        selected,
        &world_camera,
        hidden_scene_nodes,
        preview_tick,
        character_motion,
        probes,
        &mut scratch,
    );

    // Re-prime the GTE with the camera matrix -- model
    // rendering left it set to the last joint's view, which
    // would project entity bound lines into junk.
    let _ = setup_gte_for_camera(camera);
    if preview_bounds {
        walk_entity_bounds(entity_bounds, selected, hovered_entity_node, &mut scratch);
    }
    if let Some((center, half_extents)) = selected_bounds {
        if !selected_node_is_image_prop(project, selected) {
            push_aabb_wireframe(&mut scratch, center, half_extents, ENTITY_BOUND_SELECTED);
        }
    }
    // SAFETY: the mutex guard keeps the preview packet arenas alive
    // while the OT is walked. `PreviewScratch` is 16 MB-aligned so the
    // OT's 24-bit packet links reconstruct addresses inside the same
    // host address window.
    // SAFETY: the mutex guard keeps every OT packet alive while it is walked.
    unsafe { psx_gpu_render::build_cmd_log_into(&scratch.ot, &mut output.cmd_log) };
    output.overlay_lines.clear();
    output
        .overlay_lines
        .extend_from_slice(&scratch.overlay_lines);
    psxed_ui::report_preview_overflow(scratch.dropped);
    let (clock_used, dropped) = (scratch.clock_used, scratch.dropped);
    // An editor that is not touched still has to redraw a preview that moves
    // with the clock; tell it whether this one does.
    if live {
        psxed_ui::publish_preview_animated(clock_used);
        state.remember(key, clock_used, dropped, &mut output);
    }
    output
}

fn component_children<'a>(
    scene: &'a Scene,
    host: &'a SceneNode,
) -> impl Iterator<Item = &'a SceneNode> + 'a {
    host.children.iter().filter_map(|id| scene.node(*id))
}

#[derive(Clone, Copy)]
struct PreviewModelReference {
    model_id: ResourceId,
    material_override: Option<ResourceId>,
    clip_override: Option<u16>,
    autoplay: bool,
    /// Frame the animator is parked on when `autoplay` is false. The cook and
    /// the inspector both honour this; the viewport used to pin frame 0, so
    /// scrubbing a pose in the inspector changed nothing on screen.
    pose_frame: u16,
    renderer_node: Option<NodeId>,
    animator_node: Option<NodeId>,
    visual_offset: [i16; 3],
    visual_yaw_q12: u16,
    visual_scale_q8: u16,
}

fn preview_model_reference(scene: &Scene, node: &SceneNode) -> Option<PreviewModelReference> {
    match &node.kind {
        NodeKind::MeshInstance {
            mesh: Some(model_id),
            material,
            animation_clip,
        } => Some(PreviewModelReference {
            model_id: *model_id,
            material_override: *material,
            clip_override: *animation_clip,
            autoplay: true,
            pose_frame: 0,
            renderer_node: None,
            animator_node: None,
            visual_offset: [0; 3],
            visual_yaw_q12: 0,
            visual_scale_q8: psxed_project::MODEL_SCALE_ONE_Q8,
        }),
        NodeKind::Entity => {
            let mut renderer = None;
            let mut animator = None;
            for child in component_children(scene, node) {
                match &child.kind {
                    NodeKind::ModelRenderer {
                        model: Some(model_id),
                        material,
                        visual_offset,
                        visual_scale_q8,
                    } if renderer.is_none() => {
                        renderer = Some((
                            child.id,
                            *model_id,
                            *material,
                            *visual_offset,
                            yaw_to_q12(child.transform.rotation_degrees[1]),
                            *visual_scale_q8,
                        ));
                    }
                    NodeKind::Animator {
                        clip,
                        autoplay,
                        pose_frame,
                        ..
                    } if animator.is_none() => {
                        animator = Some((child.id, *clip, *autoplay, *pose_frame));
                    }
                    _ => {}
                }
            }
            renderer.map(
                |(
                    renderer_node,
                    model_id,
                    material_override,
                    visual_offset,
                    visual_yaw_q12,
                    visual_scale_q8,
                )| {
                    PreviewModelReference {
                        model_id,
                        material_override,
                        clip_override: animator.and_then(|(_, clip, _, _)| clip),
                        autoplay: animator.is_none_or(|(_, _, autoplay, _)| autoplay),
                        pose_frame: animator.map_or(0, |(_, _, _, frame)| frame),
                        renderer_node: Some(renderer_node),
                        animator_node: animator.map(|(node_id, _, _, _)| node_id),
                        visual_offset,
                        visual_yaw_q12,
                        visual_scale_q8,
                    }
                },
            )
        }
        _ => None,
    }
}

fn valid_preview_clip(requested: u16, clip_count: usize) -> Option<u16> {
    if clip_count == 0 {
        None
    } else if usize::from(requested) < clip_count {
        Some(requested)
    } else {
        // Resource pruning and animation-set edits can leave an Animator's
        // saved local index stale. Keep the model visible on its first valid
        // clip instead of silently dropping the whole entity from the editor.
        Some(0)
    }
}

fn preview_reference_selected(
    selected: NodeId,
    host_id: NodeId,
    component_a: Option<NodeId>,
    component_b: Option<NodeId>,
    component_c: Option<NodeId>,
) -> bool {
    selected == host_id
        || component_a == Some(selected)
        || component_b == Some(selected)
        || component_c == Some(selected)
}

fn preview_reference_hidden(
    scene: &Scene,
    hidden_scene_nodes: &HashSet<NodeId>,
    host_id: NodeId,
    component_a: Option<NodeId>,
    component_b: Option<NodeId>,
    component_c: Option<NodeId>,
) -> bool {
    scene_node_hidden(scene, hidden_scene_nodes, host_id)
        || component_a.is_some_and(|id| scene_node_hidden(scene, hidden_scene_nodes, id))
        || component_b.is_some_and(|id| scene_node_hidden(scene, hidden_scene_nodes, id))
        || component_c.is_some_and(|id| scene_node_hidden(scene, hidden_scene_nodes, id))
}

fn scene_node_hidden(scene: &Scene, hidden_scene_nodes: &HashSet<NodeId>, id: NodeId) -> bool {
    let mut current = Some(id);
    while let Some(node_id) = current {
        if hidden_scene_nodes.contains(&node_id) {
            return true;
        }
        current = scene.node(node_id).and_then(|node| node.parent);
    }
    false
}

fn fallback_face_color(face: usize) -> (u8, u8, u8) {
    let shade = 0x6c + ((face as u8) % 3) * 0x14;
    (shade, shade, shade)
}

/// Ambient term for world-space preview lighting.
const PREVIEW_AMBIENT: [u8; 3] = [32; 3];

#[derive(Debug, Clone, Copy)]
pub(crate) struct PreviewCellBounds {
    min: [f64; 3],
    max: [f64; 3],
}

/// One convex polygon with explicit texel UVs through near-plane clipping,
/// projection and submission, as a fan of triangles in one ordering-table
/// slot. `colors` is per vertex, or `None` for the shade's uniform colour.
fn emit_uv_polygon(
    scratch: &mut PreviewScratch,
    camera: psx_engine::WorldCamera,
    shade: FaceShade,
    verts: &[[f64; 3]],
    uvs: &[[f64; 2]],
    colors: Option<&[(u8, u8, u8)]>,
) {
    if verts.len() > PREVIEW_FACE_VERTEX_CAP || uvs.len() < verts.len() {
        return;
    }
    let default_color = match shade {
        FaceShade::Flat { rgb, .. } => rgb,
        FaceShade::Textured { tint, .. } => tint,
    };
    let mut clip_vertices = [EMPTY_PREVIEW_CLIP_VERTEX; PREVIEW_FACE_VERTEX_CAP];
    for (index, vertex) in verts.iter().enumerate() {
        let world = psx_engine::WorldVertex::new(
            vertex[0].round() as i32,
            vertex[1].round() as i32,
            vertex[2].round() as i32,
        );
        clip_vertices[index] = PreviewClipVertex::new(
            camera.view_vertex(world),
            uvs[index],
            colors.map_or(default_color, |colors| colors[index]),
        );
    }
    let clipped = clip_preview_polygon(camera.projection, &clip_vertices[..verts.len()]);
    // The OT sorts a polygon by its average depth. A translucent surface that
    // runs through a lot of depth (a wall seen along its length) would sort at
    // its middle and land over nearer opaque geometry, so it is cut into depth
    // slices that each sort where they sit. Opaque faces keep their one slot.
    let translucent = matches!(
        shade,
        FaceShade::Textured { blend_mode, .. } if blend_mode != BlendMode::Opaque
    );
    if translucent {
        let mut slices = Vec::new();
        slice_polygon_by_depth(
            clipped.as_slice(),
            TRANSLUCENT_SLICE_DEPTH,
            TRANSLUCENT_SLICE_LEVELS,
            &mut slices,
        );
        for slice in &slices {
            emit_clipped_polygon(scratch, camera, shade, slice, colors.is_some());
        }
    } else {
        emit_clipped_polygon(scratch, camera, shade, clipped.as_slice(), colors.is_some());
    }
}

/// Project and submit one clipped convex polygon as a fan of triangles in the
/// ordering-table slot of its average depth.
fn emit_clipped_polygon(
    scratch: &mut PreviewScratch,
    camera: psx_engine::WorldCamera,
    shade: FaceShade,
    clipped: &[PreviewClipVertex],
    gouraud: bool,
) {
    if clipped.len() < 3 {
        return;
    }
    let surface_slot = clipped_surface_depth_slot(clipped, scratch.depth_range);
    let Some(anchor) = clipped
        .first()
        .and_then(|vertex| vertex.projected(camera.projection))
    else {
        return;
    };
    let Some(mut previous) = clipped
        .get(1)
        .and_then(|vertex| vertex.projected(camera.projection))
    else {
        return;
    };
    for vertex in &clipped[2..] {
        let Some(current) = vertex.projected(camera.projection) else {
            return;
        };
        let p = [anchor.0, previous.0, current.0];
        let uvs = [anchor.1, previous.1, current.1];
        let tri_colors = if gouraud {
            [anchor.2, previous.2, current.2]
        } else {
            let color = match shade {
                FaceShade::Flat { rgb, .. } => rgb,
                FaceShade::Textured { tint, .. } => tint,
            };
            [color; 3]
        };
        let _ = emit_face_tri_lit_at_slot(scratch, p, uvs, shade, tri_colors, surface_slot);
        previous = current;
    }
}

fn preview_projected_from_engine(
    projected: psx_engine::ProjectedVertex,
) -> psx_gte::scene::Projected {
    psx_gte::scene::Projected {
        sx: projected.sx,
        sy: projected.sy,
        sz: projected.sz.clamp(0, u16::MAX as i32) as u16,
    }
}

/// Per-frame tick used to advance animation phase for the
/// editor's looping model preview. Bumped once per
/// `build_phase1_frame` call. PSX angle / phase math needs
/// monotonic ticks rather than wall-clock, and the editor
/// frame rate fluctuates on host -- so this is "preview
/// frames", not real-time. Good enough for inspector preview.
static PREVIEW_START: OnceLock<Instant> = OnceLock::new();

// Tests that compare frames pin the animation clock here (a negative value
// leaves the wall clock in charge).
//
// One per test thread: a pin shared by the whole process moved the clock
// under every other preview test that happened to be running.
#[cfg(test)]
thread_local! {
    pub(crate) static TEST_TICK: std::cell::Cell<i64> = const { std::cell::Cell::new(-1) };
}

fn preview_elapsed_vblanks() -> u32 {
    #[cfg(test)]
    {
        let pinned = TEST_TICK.get();
        if pinned >= 0 {
            return pinned as u32;
        }
    }
    const VBLANKS_PER_SECOND: u128 = 60;
    let start = PREVIEW_START.get_or_init(Instant::now);
    let ticks = start
        .elapsed()
        .as_micros()
        .saturating_mul(VBLANKS_PER_SECOND)
        / 1_000_000;
    ticks.min(u128::from(u32::MAX)) as u32
}

/// One placed model the preview pass should render. Resolved
/// once per call to `walk_model_instances` so the per-instance
/// loop only does projection + emit work.
struct PreviewModelInstance<'a> {
    /// Cached parsed model. Owns no allocation; references
    /// bytes the caller keeps alive.
    model: psx_asset::Model<'a>,
    /// Cached parsed animation clip. Resolved through the
    /// preview / default clip rule.
    animation: psx_asset::Animation<'a>,
    /// Model atlas or replacement-material texture slot.
    texture: MaterialSlot,
    /// Render origin (world units). Model placement
    /// stays floor-anchored in `InstanceMeta`; this is lifted to
    /// the cooked model's centre before drawing.
    origin: psx_engine::WorldVertex,
    /// Y-axis rotation matrix used for mesh vertices.
    model_rotation: Mat3I16,
    /// Render-only scale from the ModelRenderer component.
    visual_scale_q8: u16,
    /// Lit and fogged model texture tint, matching editor-playtest's
    /// single-material actor lighting path.
    tint: (u8, u8, u8),
    /// PS1 optical blend selected by the authored material.
    blend_mode: BlendMode,
    /// Camera-reactive crystal roughness, when the material enables it. The
    /// engine model pass applies the same opaque facet bands the runtime does.
    crystal_roughness: Option<u8>,
    /// Optional independently blended second texture pass.
    secondary_layer: Option<PreviewModelSecondaryLayer>,
    /// Authored model face-sidedness after material override.
    face_sidedness: psxed_project::MaterialFaceSidedness,
    /// Whether the editor preview should advance this instance's
    /// animation phase. Disabled instances hold `pose_frame`.
    autoplay: bool,
    /// Frame held when `autoplay` is false.
    pose_frame: u16,
}

fn walk_model_instances(
    project: &ProjectDocument,
    textures: &EditorTextures,
    assets: &crate::editor_assets::EditorAssets,
    selected: psxed_project::NodeId,
    camera: &psx_engine::WorldCamera,
    hidden_scene_nodes: &HashSet<NodeId>,
    tick: u32,
    character_motion: Option<psxed_ui::EditorCharacterMotionPreview>,
    probes: Option<&psxed_project::grid::lighting::ProbeStore>,
    scratch: &mut PreviewScratch,
) {
    let scene = project.active_scene();
    let lights = collect_preview_lights(project);
    let fog = PreviewFog;
    let mut instances_meta: Vec<InstanceMeta> = Vec::new();
    for node in scene.nodes() {
        if instances_meta.len() >= MAX_PREVIEW_MODEL_INSTANCES {
            break;
        }
        let Some(reference) = preview_model_reference(scene, node) else {
            continue;
        };
        if preview_reference_hidden(
            scene,
            hidden_scene_nodes,
            node.id,
            reference.renderer_node,
            reference.animator_node,
            None,
        ) {
            continue;
        }
        let Some(model_resource) = project.resource(reference.model_id) else {
            continue;
        };
        let ResourceData::Model(model) = &model_resource.data else {
            continue;
        };
        if model.texture_path.is_none() {
            continue;
        }
        let Some(atlas_slot) = textures.model_atlas_slot(reference.model_id) else {
            continue;
        };
        let preview_transform = character_motion.filter(|preview| preview.entity == node.id);
        let requested_clip = preview_transform
            .map(|preview| preview.clip)
            .or(reference.clip_override)
            .unwrap_or(0);
        let Some(clip_local) = valid_preview_clip(
            requested_clip,
            project
                .resolved_model_animation_clips(reference.model_id)
                .len(),
        ) else {
            continue;
        };
        let translation = node.transform.translation;
        let mut origin = psx_engine::WorldVertex::new(
            translation[0].round() as i32,
            translation[1].round() as i32,
            translation[2].round() as i32,
        );
        let yaw_q12 = apply_character_motion_preview(
            node.id,
            &mut origin,
            yaw_to_q12(node.transform.rotation_degrees[1]),
            character_motion,
        );
        let model_rotation = euler_rotation_q12(
            yaw_to_q12(node.transform.rotation_degrees[0]),
            yaw_q12.wrapping_add(reference.visual_yaw_q12),
            yaw_to_q12(node.transform.rotation_degrees[2]),
        );
        instances_meta.push(InstanceMeta {
            mesh_id: reference.model_id,
            clip_local,
            origin,
            model_rotation,
            atlas: atlas_slot,
            material_override: reference.material_override,
            is_selected: preview_reference_selected(
                selected,
                node.id,
                reference.renderer_node,
                reference.animator_node,
                None,
            ),
            autoplay: preview_transform.is_some() || reference.autoplay,
            pose_frame: reference.pose_frame,
            yaw_q12,
            collision_radius: model.collision_radius as i32,
            world_height: model.world_height as i32,
            visual_offset: reference.visual_offset,
            visual_scale_q8: reference.visual_scale_q8,
        });
    }
    if instances_meta.is_empty() {
        return;
    }
    resolve_and_draw_model_instances(
        project,
        textures,
        assets,
        camera,
        fog,
        &lights,
        PREVIEW_AMBIENT,
        probes,
        tick,
        &instances_meta,
        scratch,
    );
}

/// Shared tail of the model walkers: resolve cached mesh/clip bytes for
/// each gathered `InstanceMeta`, shade, and draw shadows, gizmos, and the
/// instances themselves. Requires the GTE to hold the camera matrix on
/// entry (the model pass leaves joint-space state behind).
#[allow(clippy::too_many_arguments)]
fn resolve_and_draw_model_instances(
    project: &ProjectDocument,
    textures: &EditorTextures,
    assets: &crate::editor_assets::EditorAssets,
    camera: &psx_engine::WorldCamera,
    fog: PreviewFog,
    lights: &[psx_engine::PointLightSample],
    ambient: [u8; 3],
    probes: Option<&psxed_project::grid::lighting::ProbeStore>,
    tick: u32,
    instances_meta: &[InstanceMeta],
    scratch: &mut PreviewScratch,
) {
    // Resolve parsed model + animation per instance straight
    // out of the cache. Each meta carries its own
    // `(mesh_id, clip_local)` pair so two instances of the
    // same model with different clips resolve to two different
    // animation entries -- fixes the prior shared-buffer bug
    // where whichever clip got loaded first won.
    let mut instances: Vec<PreviewModelInstance> = Vec::new();
    for meta in instances_meta {
        let Some(mesh_bytes) = assets.mesh_bytes(meta.mesh_id) else {
            continue;
        };
        let Some(anim_bytes) = assets.clip_bytes(meta.mesh_id, meta.clip_local) else {
            continue;
        };
        let Ok(model) = psx_asset::Model::from_bytes(mesh_bytes) else {
            continue;
        };
        let Ok(animation) = psx_asset::Animation::from_bytes(anim_bytes) else {
            continue;
        };
        let origin = visual_model_origin(
            meta.origin,
            preview_clip_floor_lift(&model, &animation),
            preview_local_to_world(&model, meta.visual_scale_q8),
            meta.visual_offset,
            meta.model_rotation,
        );
        let material_override =
            preview_model_material_override(project, textures, meta.material_override);
        let texture = material_override
            .and_then(|material| material.texture)
            .unwrap_or(meta.atlas);
        let base_tint = material_override
            .map(|material| material.tint)
            .unwrap_or((0x80, 0x80, 0x80));
        // Runtime parity: shade from the posed frame's bounding sphere, the
        // same sphere `psx_game_runtime` builds out of the cooked frame bounds.
        let bounds_sphere = Some(preview_model_bounds_sphere(
            &model,
            &animation,
            preview_frame_q12(&animation, meta.autoplay, meta.pose_frame, tick),
            origin,
            meta.model_rotation,
            meta.visual_scale_q8,
        ));
        // Runtime parity: a grid world lights a model by the light probes
        // around its bounding sphere's centre.
        let probe = probes.and_then(|store| {
            bounds_sphere.and_then(|sphere| store.light_at(probe_point(sphere.center)))
        });
        instances.push(PreviewModelInstance {
            model,
            animation,
            texture,
            origin,
            model_rotation: meta.model_rotation,
            visual_scale_q8: meta.visual_scale_q8,
            tint: shade_model_tint(
                origin,
                bounds_sphere,
                *camera,
                fog,
                lights,
                ambient,
                probe,
                base_tint,
            ),
            blend_mode: material_override
                .map(|material| material.blend_mode)
                .unwrap_or(BlendMode::Opaque),
            crystal_roughness: material_override.and_then(|material| material.crystal_roughness),
            secondary_layer: material_override.and_then(|material| {
                material.secondary_layer.map(|mut layer| {
                    layer.tint = shade_model_tint(
                        origin,
                        bounds_sphere,
                        *camera,
                        fog,
                        lights,
                        ambient,
                        probe,
                        layer.tint,
                    );
                    layer
                })
            }),
            face_sidedness: material_override
                .map(|material| material.face_sidedness)
                .unwrap_or_else(|| {
                    if model.is_double_sided() {
                        psxed_project::MaterialFaceSidedness::Both
                    } else {
                        psxed_project::MaterialFaceSidedness::Front
                    }
                }),
            autoplay: meta.autoplay,
            pose_frame: meta.pose_frame,
        });
    }

    let shadow_slot = textures.shadow_slot();
    for meta in instances_meta {
        draw_model_shadow(meta, shadow_slot, *camera, scratch);
    }

    // Gizmos first while GTE still holds the camera matrix --
    // the engine model pass overrides rotation/translation
    // per joint so any project_vertex after a model render uses
    // joint-space, not world-space.
    for meta in instances_meta {
        if meta.is_selected {
            draw_model_selection_gizmo(meta, scratch);
        }
    }
    draw_preview_model_instances(camera, tick, &instances, scratch);
}

/// For every legacy Player Spawn or component player controller,
/// resolve its `character` link to a Model + idle clip and queue
/// an `InstanceMeta` so the same render path placed model instances
/// follow renders the character at the spawn. `(mesh_id, clip_local)`
/// is the cache key -- different player idle clips and different
/// placed-instance clips each resolve to their own animation entry.
///
/// Resolution rule mirrors the cooker:
/// 1. Explicit `character` assignment wins.
/// 2. If unset and exactly one Character resource exists,
///    auto-pick it.
/// 3. Otherwise skip the preview (the cook step's validation
///    will surface the missing character).
fn apply_character_motion_preview(
    entity: NodeId,
    origin: &mut psx_engine::WorldVertex,
    authored_yaw_q12: u16,
    preview: Option<psxed_ui::EditorCharacterMotionPreview>,
) -> u16 {
    let Some(preview) = preview.filter(|preview| preview.entity == entity) else {
        return authored_yaw_q12;
    };
    *origin = psx_engine::WorldVertex::new(preview.origin[0], preview.origin[1], preview.origin[2]);
    preview.yaw_q12
}

/// Selection gizmo for a placed model: a cyan vertical line
/// at the origin (visible against any backdrop) plus a yellow
/// forward arrow showing the yaw direction. The model itself
/// draws underneath the gizmo via the OT depth slot system.
///
/// Restores the camera GTE rotation/translation before
/// projecting because the engine model pass left the
/// GTE primed with the *last part's* joint transform.
fn draw_model_selection_gizmo(meta: &InstanceMeta, scratch: &mut PreviewScratch) {
    // Re-prime the GTE with the camera transform -- model
    // rendering left it set to the last joint's view.
    // `world_to_view` already does the anchor subtract so we
    // just need rotation+translation back to camera basis.
    // Cheap: re-derive from VIEW_ANCHOR + the existing camera
    // matrix is harder than just calling project_vertex with
    // the camera setup. Skip the explicit restore and use
    // the existing set_view_anchor → world_to_view pipeline
    // by projecting via gte_scene::project_vertex with the
    // camera matrix re-loaded explicitly.
    //
    // Pragmatic shortcut: emit screen-space lines built from
    // worldspace endpoints projected with `gte_scene::project_vertex`
    // after we restore the camera transform via setup_gte_for_camera.
    // We don't have access to the camera state here, so the gizmo
    // routes through the same world_to_view + project_vertex path
    // the room geometry uses *before* model rendering kicks in.
    // To make this work we run gizmo emit *before* model render
    // in the caller; for now route it through and accept that
    // gizmos may use the last-joint transform if rendered after
    // the model. We'll fix ordering in the caller.

    let height = meta.world_height.max(256);
    let origin_w = [meta.origin.x, meta.origin.y, meta.origin.z];
    let top_w = [meta.origin.x, meta.origin.y - height, meta.origin.z];
    let mid_w = [meta.origin.x, meta.origin.y - height / 4, meta.origin.z];
    let len = (height / 3).max(128);
    let s = sin_q12_turn(meta.yaw_q12);
    let c = cos_q12_turn(meta.yaw_q12);
    let forward_w = [
        meta.origin.x + ((s * len) >> 12),
        meta.origin.y - height / 4,
        meta.origin.z + ((c * len) >> 12),
    ];

    let origin_p = gte_scene::project_vertex(world_to_view(origin_w));
    let top_p = gte_scene::project_vertex(world_to_view(top_w));
    let mid_p = gte_scene::project_vertex(world_to_view(mid_w));
    let forward_p = gte_scene::project_vertex(world_to_view(forward_w));

    let cyan = FaceOutlineStyle {
        rgb: (0x40, 0xC8, 0xE8),
        thickness_px: EDITOR_PREVIEW_SELECTED_STROKE_WIDTH,
    };
    let yellow = FaceOutlineStyle {
        rgb: (0xF0, 0xC8, 0x40),
        thickness_px: EDITOR_PREVIEW_SELECTED_STROKE_WIDTH,
    };
    if origin_p.sz != 0 && top_p.sz != 0 {
        push_screen_line(scratch, origin_p, top_p, cyan);
    }
    if mid_p.sz != 0 && forward_p.sz != 0 {
        push_screen_line(scratch, mid_p, forward_p, yellow);
    }
}

fn draw_model_shadow(
    meta: &InstanceMeta,
    slot: MaterialSlot,
    camera: psx_engine::WorldCamera,
    scratch: &mut PreviewScratch,
) {
    let radius = preview_shadow_radius(meta.collision_radius);
    if radius <= 0 {
        return;
    }

    let x = meta.origin.x;
    let y = meta.origin.y.saturating_add(PREVIEW_SHADOW_FLOOR_LIFT);
    let z = meta.origin.z;
    let verts = [
        [x.saturating_sub(radius), y, z.saturating_sub(radius)],
        [x.saturating_add(radius), y, z.saturating_sub(radius)],
        [x.saturating_add(radius), y, z.saturating_add(radius)],
        [x.saturating_sub(radius), y, z.saturating_add(radius)],
    ];
    if !preview_vertices_in_front(camera, &verts) {
        return;
    }
    let projected = [
        gte_scene::project_vertex(world_to_view(verts[0])),
        gte_scene::project_vertex(world_to_view(verts[1])),
        gte_scene::project_vertex(world_to_view(verts[2])),
        gte_scene::project_vertex(world_to_view(verts[3])),
    ];
    if projected.iter().any(|p| p.sz == 0) {
        return;
    }

    const UVS: [(u8, u8); 4] = [
        (0, 0),
        (PREVIEW_SHADOW_UV_MAX, 0),
        (PREVIEW_SHADOW_UV_MAX, PREVIEW_SHADOW_UV_MAX),
        (0, PREVIEW_SHADOW_UV_MAX),
    ];
    push_shadow_tex_tri(
        scratch,
        [projected[0], projected[1], projected[2]],
        [UVS[0], UVS[1], UVS[2]],
        slot,
    );
    push_shadow_tex_tri(
        scratch,
        [projected[0], projected[2], projected[3]],
        [UVS[0], UVS[2], UVS[3]],
        slot,
    );
}

fn preview_shadow_radius(base_radius: i32) -> i32 {
    base_radius
        .saturating_mul(PREVIEW_SHADOW_RADIUS_SCALE_NUM)
        .checked_div(PREVIEW_SHADOW_RADIUS_SCALE_DEN)
        .unwrap_or(base_radius)
        .clamp(PREVIEW_SHADOW_RADIUS_MIN, PREVIEW_SHADOW_RADIUS_MAX)
}

struct InstanceMeta {
    mesh_id: ResourceId,
    /// Clip index inside the model's clip list. Two instances
    /// of the same model with different clip overrides carry
    /// different `clip_local` values, which keys the
    /// `EditorAssets::clip_bytes` lookup so each instance's
    /// animation lands separately.
    clip_local: u16,
    origin: psx_engine::WorldVertex,
    model_rotation: Mat3I16,
    atlas: MaterialSlot,
    /// Material resource selected by the ModelRenderer, if any.
    material_override: Option<ResourceId>,
    /// `true` when the placed instance is the currently
    /// selected scene node. Drives the selection gizmo.
    is_selected: bool,
    /// Yaw in PSX angle units, retained for the facing arrow.
    yaw_q12: u16,
    /// Frame to hold when `autoplay` is false.
    pose_frame: u16,
    /// Ground-contact radius used for the editor shadow decal.
    collision_radius: i32,
    /// Approximate world-space height for the facing arrow's
    /// vertical extent. Lifted from `ModelResource::world_height`.
    world_height: i32,
    /// Render-only calibration copied from ModelRenderer.
    visual_offset: [i16; 3],
    visual_scale_q8: u16,
    autoplay: bool,
}

/// The mesh's composed local-to-world scale, matching the runtime's
/// `visual_model_local_to_world`.
fn preview_local_to_world(
    model: &psx_asset::Model<'_>,
    visual_scale_q8: u16,
) -> psx_engine::LocalToWorldScale {
    let q12 = (model.local_to_world_q12() as u32 * visual_scale_q8.max(1) as u32
        + (psxed_project::MODEL_SCALE_ONE_Q8 as u32 / 2))
        / psxed_project::MODEL_SCALE_ONE_Q8 as u32;
    psx_engine::LocalToWorldScale::from_q12(q12.clamp(1, u16::MAX as u32) as u16)
}

/// Origin-to-feet distance for the animation the editor actually draws.
///
/// Runtime character rendering grounds a clip from the lowest posed vertex of
/// its first cooked frame. The editor used to lift every preview from the mesh
/// bind pose instead, which is observably wrong for clips whose root pose moves
/// the skeleton away from that bind pose (the Light Enemy idle is the clearest
/// example). Use the same frame-pair bounds routine as the cooker so preview
/// placement agrees with the game without mutating the authored transform.
fn preview_clip_floor_lift(
    model: &psx_asset::Model<'_>,
    animation: &psx_asset::Animation<'_>,
) -> i32 {
    let cycle_frames = animation.frame_count().saturating_sub(1).max(1);
    let next = if cycle_frames <= 1 { 0 } else { 1 };
    let floor_y =
        psxed_project::playtest::bake_model_frame_pair_bounds(model, animation, 0, next, 0).floor_y;
    if floor_y < 0 {
        floor_y.saturating_neg()
    } else {
        model.bind_pose_floor_lift()
    }
}

fn visual_model_origin(
    origin: psx_engine::WorldVertex,
    floor_lift: i32,
    local_to_world: psx_engine::LocalToWorldScale,
    visual_offset: [i16; 3],
    instance_rotation: Mat3I16,
) -> psx_engine::WorldVertex {
    // Same rule as the runtime: the origin sits the bind pose's
    // origin-to-feet distance (model units) above the floor point, scaled
    // with the SAME local-to-world the mesh is drawn with.
    let origin = psx_engine::WorldVertex::new(
        origin.x,
        origin
            .y
            .saturating_add(local_to_world.apply(floor_lift.max(0))),
        origin.z,
    );
    let offset = rotate_visual_offset(instance_rotation, visual_offset);
    psx_engine::WorldVertex::new(
        origin.x.saturating_add(offset[0]),
        origin.y.saturating_add(offset[1]),
        origin.z.saturating_add(offset[2]),
    )
}

fn rotate_visual_offset(rotation: Mat3I16, offset: [i16; 3]) -> [i32; 3] {
    let offset = [offset[0] as i32, offset[1] as i32, offset[2] as i32];
    let row = |r: [i16; 3]| -> i32 {
        let x = (r[0] as i32).saturating_mul(offset[0]);
        let y = (r[1] as i32).saturating_mul(offset[1]);
        let z = (r[2] as i32).saturating_mul(offset[2]);
        x.saturating_add(y).saturating_add(z) >> 12
    };
    [row(rotation.m[0]), row(rotation.m[1]), row(rotation.m[2])]
}

/// Convert editor-Y rotation in degrees to PSX angle units (Q12, 4096 per
/// turn). Delegates to the shared converter so preview and the playtest
/// writer can't diverge.
fn yaw_to_q12(degrees: f32) -> u16 {
    psxed_project::spatial::euler_degrees_to_q12(degrees)
}

/// Y-axis rotation matrix in Q12. Mirrors `yaw_rotation_matrix`
/// in editor-playtest's runtime.
fn yaw_rotation_q12(yaw_q12: u16) -> Mat3I16 {
    let s = clamp_i16(sin_q12_turn(yaw_q12));
    let c = clamp_i16(cos_q12_turn(yaw_q12));
    Mat3I16 {
        m: [[c, 0, s], [0, 0x1000, 0], [-s, 0, c]],
    }
}

/// Full instance rotation `Rz(roll) * Ry(yaw) * Rx(pitch)` in Q12.
/// Mirrors the runtime's `euler_q12_rotation` so a pitched/rolled
/// model prop previews exactly as it ships; keeps the cheaper
/// single-axis build for the common upright case.
fn euler_rotation_q12(pitch_q12: u16, yaw_q12: u16, roll_q12: u16) -> Mat3I16 {
    if pitch_q12 == 0 && roll_q12 == 0 {
        return yaw_rotation_q12(yaw_q12);
    }
    let rx = Mat3I16::rotate_x(psx_engine::Angle::from_q12(pitch_q12).rotate_y_arg());
    let ry = Mat3I16::rotate_y(psx_engine::Angle::from_q12(yaw_q12).rotate_y_arg());
    let rz = Mat3I16::rotate_z(psx_engine::Angle::from_q12(roll_q12).rotate_y_arg());
    rz.mul(&ry).mul(&rx)
}

/// Submit all preview models through the same engine model pass used
/// by editor-playtest. The editor keeps its own entry point and OT
/// lifetime, but model projection, culling, UV handling, and packet
/// emission now live behind `psx-engine`.
///
/// IMPORTANT: this clobbers the GTE rotation/translation
/// registers, so any caller relying on the camera-target
/// transform set by `setup_gte_for_camera` must restore it before
/// projecting non-model geometry.
fn draw_preview_model_instances(
    camera: &psx_engine::WorldCamera,
    tick: u32,
    instances: &[PreviewModelInstance<'_>],
    scratch: &mut PreviewScratch,
) {
    // World geometry and animated models have independent packet arenas.
    // A dense world can legitimately fill `tex_tris` while `model_tex_tris` is
    // still empty; checking the world counter here used to hide every model
    // preview in a large level.
    if instances.is_empty() || !preview_model_triangle_capacity_available(scratch.model_tex_used) {
        return;
    }

    let tex_start = scratch.model_tex_used;
    let mut triangles = psx_engine::PrimitiveArena::new(&mut scratch.model_tex_tris[tex_start..]);
    let mut model_commands = [psx_engine::WorldTriCommand::EMPTY; PREVIEW_MODEL_COMMAND_CAP];
    // SAFETY: the preview table and every packet it already links live in
    // `scratch` for the whole preview frame; the host walks them with
    // `iter_packets`, never by DMA.
    let mut ot = unsafe { psx_engine::OtFrame::resume(&mut scratch.ot) };
    let mut world = psx_engine::WorldRenderPass::new_deferred_sorted(&mut ot, &mut model_commands);

    for instance in instances {
        // An autoplaying clip advances with the clock; a parked pose does not.
        if instance.autoplay {
            scratch.clock_used = true;
        }
        if submit_preview_model_instance(
            &mut world,
            &mut triangles,
            camera,
            tick,
            instance,
            scratch.depth_range,
            &mut scratch.model_vertices,
            &mut scratch.model_faces,
            &mut scratch.model_parts,
            &mut scratch.model_source_vertices,
            &mut scratch.model_joint_transforms,
        ) {
            break;
        }
    }

    world.flush();
    scratch.model_tex_used = tex_start.saturating_add(triangles.len()).min(TRI_CAP);
}

#[allow(clippy::too_many_arguments)]
fn submit_preview_model_instance(
    world: &mut psx_engine::WorldRenderPass<'_, '_, OT_DEPTH>,
    triangles: &mut psx_engine::PrimitiveArena<'_, TriTextured>,
    camera: &psx_engine::WorldCamera,
    tick: u32,
    instance: &PreviewModelInstance<'_>,
    depth_range: psx_engine::DepthRange,
    projected_vertices: &mut [psx_engine::ProjectedVertex],
    face_pool: &mut [psx_engine::TexturedModelRenderFace],
    part_pool: &mut [psx_asset::ModelPart],
    source_vertex_pool: &mut [psx_asset::ModelVertex],
    joint_view_transforms: &mut [psx_engine::JointViewTransform],
) -> bool {
    let frame_q12 = preview_frame_q12(
        &instance.animation,
        instance.autoplay,
        instance.pose_frame,
        tick,
    );
    let material = TextureMaterial::opaque(
        instance.texture.clut_word,
        instance.texture.tpage_word,
        instance.tint,
    )
    .with_texture_window(instance.texture.texture_window)
    .with_blend_mode(instance.blend_mode);
    let options = preview_model_surface_options(
        material,
        instance.face_sidedness,
        MODEL_TEXTURE_SPLIT_MAX_EDGE,
        depth_range,
    )
    .with_model_uv_mapping(preview_model_uv_mapping(instance.crystal_roughness));
    let Some((geometry, faces)) = predecode_preview_model_geometry_faces(
        instance.model,
        face_pool,
        part_pool,
        source_vertex_pool,
    ) else {
        return false;
    };

    let secondary_layer = instance.secondary_layer.map(|layer| {
        let layer_material = TextureMaterial::blended(
            layer.texture.clut_word,
            layer.texture.tpage_word,
            layer.tint,
            layer.blend_mode,
        )
        .with_texture_window(layer.texture.texture_window);
        let [u, v] = layer.motion.offset_at_tick(tick, 60);
        let mapping = preview_model_uv_mapping(layer.crystal_roughness);
        psx_engine::TexturedModelLayer::new(layer_material)
            .with_uv_mapping(mapping)
            .with_uv_offset(if mapping.is_authored() {
                psx_engine::ModelUvOffset::new(u, v)
            } else {
                psx_engine::ModelUvOffset::ZERO
            })
    });
    let stats = world.submit_textured_model_predecoded_geometry_faces_layered(
        triangles,
        instance.model,
        instance.animation,
        frame_q12,
        *camera,
        instance.origin,
        instance.model_rotation,
        preview_model_local_to_world(instance.model, instance.visual_scale_q8),
        psx_engine::ModelPoseTranslation::ZERO,
        projected_vertices,
        joint_view_transforms,
        material,
        secondary_layer,
        options,
        faces,
        geometry,
        psx_engine::PoseBlends::default(),
    );
    stats.primitive_overflow || stats.command_overflow || stats.vertex_overflow
}

fn preview_model_triangle_capacity_available(model_tex_used: usize) -> bool {
    model_tex_used < TRI_CAP
}

fn preview_model_local_to_world(
    model: psx_asset::Model<'_>,
    visual_scale_q8: u16,
) -> psx_engine::LocalToWorldScale {
    let q12 = (model.local_to_world_q12() as u32)
        .saturating_mul(visual_scale_q8.max(1) as u32)
        .saturating_add((psxed_project::MODEL_SCALE_ONE_Q8 / 2) as u32)
        / psxed_project::MODEL_SCALE_ONE_Q8 as u32;
    psx_engine::LocalToWorldScale::from_q12(q12.clamp(1, u16::MAX as u32) as u16)
}

fn predecode_preview_model_geometry_faces<'a>(
    model: psx_asset::Model<'_>,
    face_pool: &'a mut [psx_engine::TexturedModelRenderFace],
    part_pool: &'a mut [psx_asset::ModelPart],
    vertex_pool: &'a mut [psx_asset::ModelVertex],
) -> Option<(
    psx_engine::TexturedModelGeometry<'a>,
    &'a [psx_engine::TexturedModelRenderFace],
)> {
    let part_count = model.part_count() as usize;
    let vertex_count = model.vertex_count() as usize;
    let face_count = model.face_count() as usize;
    if part_pool.len() < part_count
        || vertex_pool.len() < vertex_count
        || face_pool.len() < face_count
    {
        return None;
    }

    let mut i = 0usize;
    while i < part_count {
        part_pool[i] = model.part(i as u16)?;
        i += 1;
    }
    i = 0;
    while i < vertex_count {
        vertex_pool[i] = model.vertex(i as u16)?;
        i += 1;
    }

    let (max_u, max_v) = preview_model_uv_limits(model);
    i = 0;
    while i < face_count {
        let face = model.face(i as u16)?;
        face_pool[i] = psx_engine::TexturedModelRenderFace::new_with_palette_bank(
            [
                face.corners[0].vertex_index,
                face.corners[1].vertex_index,
                face.corners[2].vertex_index,
            ],
            [
                clamp_preview_model_uv(face.corners[0].uv, max_u, max_v),
                clamp_preview_model_uv(face.corners[1].uv, max_u, max_v),
                clamp_preview_model_uv(face.corners[2].uv, max_u, max_v),
            ],
            model.face_palette_bank(i as u16)?,
        );
        i += 1;
    }

    Some((
        psx_engine::TexturedModelGeometry::new(
            &part_pool[..part_count],
            &vertex_pool[..vertex_count],
        ),
        &face_pool[..face_count],
    ))
}

/// Parked animators hold their authored pose frame. Same convention as the
/// runtime's model instances: whole frames in the high bits of a Q12 phase,
/// clamped so an authored frame past the end of a shorter clip still draws.
fn preview_frame_q12(
    animation: &psx_asset::Animation<'_>,
    autoplay: bool,
    pose_frame: u16,
    tick: u32,
) -> u32 {
    if autoplay {
        animation.phase_at_tick_q12(tick, 60)
    } else {
        u32::from(pose_frame.min(animation.frame_count().saturating_sub(1))) << 12
    }
}

fn preview_model_uv_mapping(crystal_roughness: Option<u8>) -> psx_engine::ModelUvMapping {
    match crystal_roughness {
        Some(roughness) => psx_engine::ModelUvMapping::CameraCrystal { roughness },
        None => psx_engine::ModelUvMapping::Authored,
    }
}

fn preview_model_uv_limits(model: psx_asset::Model<'_>) -> (u8, u8) {
    (
        preview_model_uv_max(model.texture_width()),
        preview_model_uv_max(model.texture_height()),
    )
}

fn preview_model_uv_max(size: u16) -> u8 {
    size.saturating_sub(1).min(u16::from(u8::MAX)) as u8
}

fn clamp_preview_model_uv(uv: (u8, u8), max_u: u8, max_v: u8) -> (u8, u8) {
    (uv.0.min(max_u), uv.1.min(max_v))
}

/// Projected edge threshold of the runtime model pass: `0` keeps the packed
/// model batch. Mirrors `MODEL_TEXTURE_SPLIT_MAX_EDGE` in the editor-playtest
/// guest, which no project setting overrides.
const MODEL_TEXTURE_SPLIT_MAX_EDGE: u16 = 0;

/// Model draw options, matching `psx_game_runtime`'s model pass.
///
/// `texture_split_max_edge` is the projected edge threshold the runtime model
/// pass uses ([`MODEL_TEXTURE_SPLIT_MAX_EDGE`]). Splitting has
/// to stay ENABLED for parity even though these meshes never subdivide at the
/// default edge of zero: `split_textured_triangles && max_edge == 0` is what
/// selects the engine's packed model batch, and the packed batch is the only
/// path that applies the camera-crystal facet bands. The editor used to force
/// splitting off, which silently routed every preview model down a different
/// raster path from the game and hid the crystal response entirely.
fn preview_model_surface_options(
    material: TextureMaterial,
    face_sidedness: psxed_project::MaterialFaceSidedness,
    texture_split_max_edge: u16,
    depth_range: psx_engine::DepthRange,
) -> psx_engine::WorldSurfaceOptions {
    let cull_mode = match face_sidedness {
        psxed_project::MaterialFaceSidedness::Front => psx_engine::CullMode::Back,
        psxed_project::MaterialFaceSidedness::Back => psx_engine::CullMode::Front,
        psxed_project::MaterialFaceSidedness::Both => psx_engine::CullMode::None,
    };
    psx_engine::WorldSurfaceOptions::new(
        psx_engine::DepthBand::new(PREVIEW_GEOMETRY_SLOT_MIN, PREVIEW_GEOMETRY_SLOT_MAX),
        depth_range,
    )
    .with_depth_policy(psx_engine::DepthPolicy::Average)
    .with_cull_mode(cull_mode)
    .with_material_layer(material)
    .with_textured_triangle_splitting(true)
    .with_textured_triangle_max_edge(texture_split_max_edge)
}

/// Shade one model's single material tint from its world-space bounding
/// sphere, the way `psx_game_runtime::shade_model_material_at_bounds` does.
///
/// Sampling a dimensionless origin made the editor darker than the game: the
/// runtime widens every light's cutoff by the receiver radius, so a light
/// starts reaching a visible limb before the actor's root crosses the cutoff.
/// `sphere` carries the runtime's `(center, radius)`; `None` keeps the old
/// point sample for models whose bounds cannot be baked.
fn shade_model_tint(
    origin: psx_engine::WorldVertex,
    sphere: Option<PreviewModelBoundsSphere>,
    camera: psx_engine::WorldCamera,
    fog: PreviewFog,
    lights: &[psx_engine::PointLightSample],
    ambient: [u8; 3],
    probe: Option<[u8; 3]>,
    base_tint: (u8, u8, u8),
) -> (u8, u8, u8) {
    let (point, receiver_radius) = match sphere {
        Some(sphere) => (sphere.center, sphere.radius.max(0)),
        None => (origin, 0),
    };
    let lit = match probe {
        // The light probe holds the lamps and their shadows already; nothing
        // is added on top of it, as in the game.
        Some([r, g, b]) => psx_engine::modulate_material_tint(
            psx_engine::MaterialTint::from_tuple(base_tint),
            psx_engine::LightingRgb::new(u32::from(r), u32::from(g), u32::from(b)),
        )
        .to_tuple(),
        None => psx_engine::shade_material_tint_with_lights(
            psx_engine::MaterialTint::from_tuple(base_tint),
            [point.x, point.y, point.z],
            psx_engine::Rgb8::from_array(ambient),
            lights.iter().map(|light| psx_engine::PointLightSample {
                radius: light.radius.saturating_add(receiver_radius),
                ..*light
            }),
        )
        .to_tuple(),
    };
    fog.apply_rgb(lit, camera.view_vertex(point).z)
}

/// A preview point (the editor's authored units) in the runtime units the
/// light probes are baked in: the cook divides the same way, so a model stands
/// in the same probe cell here as in the game.
fn probe_point(point: psx_engine::WorldVertex) -> [i32; 3] {
    let d = psxed_project::units::WORLD_UNIT_DIVISOR;
    [point.x, point.y, point.z].map(|v| (v + d / 2).div_euclid(d))
}

/// World-space bounding sphere of one posed model instance, in the editor's
/// authored units (the cook divides the same numbers by
/// `psxed_project::units::WORLD_UNIT_DIVISOR`, and its light radii with them).
#[derive(Clone, Copy)]
struct PreviewModelBoundsSphere {
    center: psx_engine::WorldVertex,
    radius: i32,
}

/// Bake the current animation frame pair's bounds exactly like the cook, then
/// place them like `psx_game_runtime::model_world_bounds`: rotate the scaled
/// model-local centre onto the instance and scale the radius by the renderer's
/// visual scale.
fn preview_model_bounds_sphere(
    model: &psx_asset::Model<'_>,
    animation: &psx_asset::Animation<'_>,
    frame_q12: u32,
    origin: psx_engine::WorldVertex,
    rotation: Mat3I16,
    visual_scale_q8: u16,
) -> PreviewModelBoundsSphere {
    let cycle_frames = animation.frame_count().saturating_sub(1).max(1);
    let a = ((frame_q12 >> 12) % u32::from(cycle_frames)) as u16;
    let b = if cycle_frames <= 1 || a + 1 >= cycle_frames {
        0
    } else {
        a + 1
    };
    let bounds = psxed_project::playtest::bake_model_frame_pair_bounds(
        model,
        animation,
        a,
        b,
        // The cook divides this pad by WORLD_UNIT_DIVISOR because it bakes
        // against an engine-unit blob; the editor's blob is still authored.
        psxed_project::playtest::MODEL_FRAME_BOUNDS_PAD_UNITS,
    );
    let center = rotate_bounds_center(
        rotation,
        [
            scale_model_q8(bounds.center[0], visual_scale_q8),
            scale_model_q8(bounds.center[1], visual_scale_q8),
            scale_model_q8(bounds.center[2], visual_scale_q8),
        ],
    );
    PreviewModelBoundsSphere {
        center: psx_engine::WorldVertex::new(
            origin.x.saturating_add(center[0]),
            origin.y.saturating_add(center[1]),
            origin.z.saturating_add(center[2]),
        ),
        radius: scale_model_q8(bounds.radius, visual_scale_q8).max(0),
    }
}

fn scale_model_q8(value: i32, scale_q8: u16) -> i32 {
    value.saturating_mul(i32::from(scale_q8.max(1))) / i32::from(psxed_project::MODEL_SCALE_ONE_Q8)
}

fn rotate_bounds_center(rotation: Mat3I16, center: [i32; 3]) -> [i32; 3] {
    let row = |r: [i16; 3]| -> i32 {
        let x = i32::from(r[0]).saturating_mul(center[0]);
        let y = i32::from(r[1]).saturating_mul(center[1]);
        let z = i32::from(r[2]).saturating_mul(center[2]);
        x.saturating_add(y).saturating_add(z) >> 12
    };
    [row(rotation.m[0]), row(rotation.m[1]), row(rotation.m[2])]
}

#[derive(Clone, Copy)]
struct PreviewModelMaterialOverride {
    texture: Option<MaterialSlot>,
    blend_mode: BlendMode,
    tint: (u8, u8, u8),
    /// `ModelUvMapping::CameraCrystal` roughness when the authored material
    /// enables the camera-reactive crystal over a texture the cook resolves.
    /// The runtime picks the same mapping in `model_material_and_cull`.
    crystal_roughness: Option<u8>,
    secondary_layer: Option<PreviewModelSecondaryLayer>,
    face_sidedness: psxed_project::MaterialFaceSidedness,
}

#[derive(Clone, Copy)]
struct PreviewModelSecondaryLayer {
    texture: MaterialSlot,
    blend_mode: BlendMode,
    tint: (u8, u8, u8),
    crystal_roughness: Option<u8>,
    motion: psxed_project::MaterialUvMotion,
}

/// Crystal/probe authoring, resolved the way `cook_props_lights` cooks it.
/// `crystal` is `true` when the cook would give the override its own texture
/// asset, which is what selects `CameraCrystal` over the retired room-probe
/// screen-space mapping in `psx_game_runtime::model_material_and_cull`.
fn preview_reflection_settings(
    texture_mode: psxed_project::MaterialTextureMode,
    psxt_path: Option<&str>,
    reflection: psxed_project::ReflectionProbeMaterial,
) -> Option<(psxed_project::ReflectionProbeMaterial, bool)> {
    if texture_mode != psxed_project::MaterialTextureMode::ReflectiveProbe && !reflection.enabled {
        return None;
    }
    let cooks_own_texture = matches!(
        texture_mode,
        psxed_project::MaterialTextureMode::Generated
            | psxed_project::MaterialTextureMode::Transition
    ) || psxt_path.is_some_and(|path| !path.trim().is_empty());
    Some((reflection, cooks_own_texture))
}

/// `LevelModelMaterialOverride::reflection_roughness_level`, from authoring
/// units: `cook_props_lights` stores `roughness >> 6` clamped to three.
fn preview_reflection_roughness_level(roughness: u8) -> u8 {
    (roughness >> 6).min(3)
}

/// The runtime scales a reflective override's tint by its strength before
/// lighting it (`model_material_and_cull`). Previewing the authored tint
/// unscaled made the editor's crystal materials read brighter than the game.
fn preview_reflection_tint(tint: (u8, u8, u8), strength: u8) -> (u8, u8, u8) {
    let scale = |channel: u8| ((u16::from(channel) * u16::from(strength) + 127) / 255) as u8;
    (scale(tint.0), scale(tint.1), scale(tint.2))
}

fn preview_model_material_override(
    project: &ProjectDocument,
    textures: &EditorTextures,
    material_id: Option<ResourceId>,
) -> Option<PreviewModelMaterialOverride> {
    let material_id = material_id?;
    let material = project
        .resource(material_id)
        .and_then(|resource| match &resource.data {
            ResourceData::Material(material) => Some(material),
            _ => None,
        })?;
    let replacement_texture = match material.texture_mode {
        // An image-less simple material deliberately inherits the model atlas.
        psxed_project::MaterialTextureMode::SimpleImage => material
            .psxt_path
            .as_deref()
            .is_some_and(|path| !path.trim().is_empty())
            .then(|| textures.slot(material_id))
            .flatten(),
        // Generated and probe materials have no `psxt_path`: their preview
        // texture is baked directly into the editor texture cache.
        psxed_project::MaterialTextureMode::Generated
        | psxed_project::MaterialTextureMode::Transition
        | psxed_project::MaterialTextureMode::ReflectiveProbe => textures.slot(material_id),
    };
    let reflection = preview_reflection_settings(
        material.texture_mode,
        material.psxt_path.as_deref(),
        material.reflection,
    );
    // A reflective override only reaches the runtime's reflection path once its
    // texture resolves; without a slot the preview keeps the plain material.
    let reflection = reflection.filter(|_| replacement_texture.is_some());
    let mut tint = (material.tint[0], material.tint[1], material.tint[2]);
    if let Some((reflection, _)) = reflection {
        tint = preview_reflection_tint(tint, reflection.strength);
    }
    Some(PreviewModelMaterialOverride {
        texture: replacement_texture,
        blend_mode: psx_blend_mode(material.blend_mode),
        tint,
        crystal_roughness: reflection.and_then(|(reflection, crystal)| {
            crystal.then(|| preview_reflection_roughness_level(reflection.roughness))
        }),
        secondary_layer: material.enabled_secondary_layer().and_then(|layer| {
            let texture = textures.secondary_slot(material_id)?;
            let reflection = preview_reflection_settings(
                layer.texture_mode,
                layer.psxt_path.as_deref(),
                layer.reflection,
            );
            let mut tint = (layer.tint[0], layer.tint[1], layer.tint[2]);
            if let Some((reflection, _)) = reflection {
                tint = preview_reflection_tint(tint, reflection.strength);
            }
            Some(PreviewModelSecondaryLayer {
                texture,
                blend_mode: psx_blend_mode(layer.blend_mode),
                tint,
                crystal_roughness: reflection.and_then(|(reflection, crystal)| {
                    crystal.then(|| preview_reflection_roughness_level(reflection.roughness))
                }),
                motion: layer.motion,
            })
        }),
        face_sidedness: material.sidedness(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A preview frame's scene commands, as comparable text.
    fn preview_commands(project: &ProjectDocument, hidden: &HashSet<NodeId>) -> Vec<String> {
        let camera = ViewportCameraState {
            mode: psxed_ui::ViewportCameraMode::Orbit,
            yaw_q12: 320,
            // Orbit eye Y is target - r * sin(pitch): this looks down.
            pitch_q12: 4096 - 400,
            radius: 4096,
            target: [512, 256, 512],
            position: [0; 3],
        };
        let frame = build_phase1_frame(
            project,
            camera,
            false,
            false,
            hidden,
            NodeId::ROOT,
            None,
            None,
            &[],
            None,
            &EditorTextures::new(),
            &crate::editor_assets::EditorAssets::new(),
        );
        frame
            .cmd_log
            .iter()
            .map(|entry| format!("{entry:?}"))
            .collect()
    }

    /// A grid scene with one room of `size` x `size` flat sectors, a floor,
    /// a ceiling, or both, at the default scale (1344 editor units a sector).
    fn grid_project(floor: bool, ceiling: bool) -> ProjectDocument {
        use psxed_project::grid::{GridRoom, GridSurface, GridWorld, SceneWorld};
        let mut room = GridRoom::new("hall", 2, 2);
        for x in 0..2 {
            for z in 0..2 {
                let sector = room.sector_or_insert(x, z).unwrap();
                if floor {
                    sector.set_ground_floor(Some(GridSurface::flat(0, None)));
                }
                if ceiling {
                    sector.set_ground_ceiling(Some(GridSurface::flat(1024, None)));
                }
            }
        }
        let mut project = ProjectDocument::new("grid-preview");
        project.active_scene_mut().world = SceneWorld::Grid(GridWorld {
            rooms: vec![room],
            ..GridWorld::new()
        });
        project
    }

    #[test]
    fn grid_floors_draw_from_above_and_ceilings_are_culled_from_above() {
        let empty = preview_commands(&grid_project(false, false), &HashSet::new());
        let floor = preview_commands(&grid_project(true, false), &HashSet::new());
        let ceiling = preview_commands(&grid_project(false, true), &HashSet::new());
        assert!(
            floor.len() > empty.len(),
            "floor drew {} commands against {} for an empty grid",
            floor.len(),
            empty.len()
        );
        assert_eq!(
            ceiling, empty,
            "a ceiling faces down and must not draw for a camera above it"
        );
    }

    /// The editor's own path: each frame reuses the last one's output and may
    /// be handed back unchanged (the memo), so an edit made while the 3D view
    /// is hidden (a floor drawn in the plan) must show in the first 3D frame.
    #[test]
    fn a_floor_added_between_two_live_frames_shows_in_the_second() {
        use psxed_project::grid::GridSurface;
        let camera = ViewportCameraState {
            mode: psxed_ui::ViewportCameraMode::Orbit,
            yaw_q12: 320,
            pitch_q12: 4096 - 400,
            radius: 4096,
            target: [512, 256, 512],
            position: [0; 3],
        };
        let live = |project: &ProjectDocument, previous: EditorPreviewFrame| {
            build_phase1_frame_reusing(
                project,
                camera,
                false,
                false,
                &HashSet::new(),
                NodeId::ROOT,
                None,
                None,
                &[],
                None,
                &EditorTextures::new(),
                &crate::editor_assets::EditorAssets::new(),
                previous,
            )
        };
        let mut project = grid_project(true, false);
        let first = live(&project, EditorPreviewFrame::default());
        let before = first.cmd_log.len();
        // A third column of floor beside the room, added to the same room.
        let world = project.active_scene_mut().world.grid_mut().unwrap();
        let room = &mut world.rooms[0];
        room.width = 3;
        for z in 0..2 {
            room.sector_or_insert(2, z)
                .unwrap()
                .set_ground_floor(Some(GridSurface::flat(0, None)));
        }
        let second = live(&project, first);
        assert!(
            second.cmd_log.len() > before,
            "the live frame after the edit drew {} commands, the one before {}",
            second.cmd_log.len(),
            before
        );
    }

    /// The Paint tool's preview draws the face under the pointer with the
    /// paint material, from a copy of the world, and leaves the document and
    /// every other frame alone.
    #[test]
    fn a_paint_preview_changes_the_frame_and_nothing_else() {
        use psxed_project::grid::edit::FaceRef;
        let mut project = grid_project(true, false);
        let mut red = psxed_project::MaterialResource::opaque(None);
        red.tint = [220, 30, 30];
        let moss = project.add_resource("moss", psxed_project::ResourceData::Material(red));
        let hidden = HashSet::new();
        let before = project.clone();
        let publish = |paint: Option<psxed_ui::PaintGhost>| {
            psxed_ui::publish_grid_preview_view_for_tests(psxed_ui::GridPreviewView {
                paint,
                ..psxed_ui::GridPreviewView::default()
            });
        };
        let ghost = |turns| psxed_ui::PaintGhost {
            target: psxed_ui::PaintTarget::Faces {
                faces: vec![FaceRef::floor(0, [0, 0])],
                tri: None,
            },
            material: moss,
            orient: psxed_ui::PaintOrient {
                turns,
                flip: [false, false],
                ..Default::default()
            },
        };
        publish(None);
        let plain = preview_commands(&project, &hidden);
        publish(Some(ghost(0)));
        let previewed = preview_commands(&project, &hidden);
        assert!(plain != previewed, "the painted face draws differently");
        assert_eq!(project, before, "the document is untouched");
        // The preview goes with the paint, leaving the frame as it was.
        publish(None);
        assert!(preview_commands(&project, &hidden) == plain);
        // A paint that changes nothing (the material the face already has)
        // previews as nothing.
        let mut painted = project.clone();
        let world = painted.active_scene_mut().world.grid_mut().unwrap();
        assert!(ghost(0).apply(world));
        publish(Some(ghost(0)));
        let with_ghost = preview_commands(&painted, &hidden);
        publish(None);
        assert!(
            with_ghost == preview_commands(&painted, &hidden),
            "repainting a face the same changes nothing"
        );
        publish(None);
    }

    /// A model with a light probe is lit by it and by nothing on top, as in
    /// the game; one outside every probe keeps the cooked lights it had.
    #[test]
    fn a_model_in_a_probe_takes_the_probe_light_and_nothing_on_top() {
        let camera = psx_engine::WorldCamera::orbit_yaw(
            psx_engine::WorldProjection::new(160, 120, 200, 40),
            psx_engine::WorldVertex::ZERO,
            0,
            200,
            psx_engine::Angle::ZERO,
        );
        let origin = psx_engine::WorldVertex::new(0, 0, 0);
        let lamp = psx_engine::PointLightSample::from_color_intensity(
            [0, 0, 0],
            4096,
            [255; 3],
            psx_engine::Q8::ONE,
        );
        let shade = |probe| {
            shade_model_tint(
                origin,
                None,
                camera,
                PreviewFog,
                &[lamp],
                [32; 3],
                probe,
                (128, 128, 128),
            )
        };
        // The lamp is at the model and would light it fully; a probe in the
        // lamp's shadow says otherwise, and wins.
        assert!(shade(None).0 > 200);
        assert_eq!(shade(Some([100, 60, 28])), (100, 60, 28));
        // The base tint modulates it like any light.
        let half = shade_model_tint(
            origin,
            None,
            camera,
            PreviewFog,
            &[lamp],
            [32; 3],
            Some([100, 60, 28]),
            (64, 64, 64),
        );
        assert_eq!(half, (50, 30, 14));
        // And the preview puts the model in the probe cell the game would:
        // the same division by the world unit divisor.
        assert_eq!(
            probe_point(psx_engine::WorldVertex::new(1344 / 2, 512, 8)),
            [42, 32, 1]
        );
        assert_eq!(
            probe_point(psx_engine::WorldVertex::new(-1, -8, -9)),
            [0, 0, -1]
        );
    }

    #[test]
    fn grid_lighting_reaches_the_preview_commands() {
        let mut project = grid_project(true, false);
        let unlit = preview_commands(&project, &HashSet::new());
        let root = project.active_scene().root;
        let lamp = project.active_scene_mut().add_node(
            root,
            "Lamp",
            NodeKind::PointLight {
                color: [255, 200, 120],
                intensity: 2.0,
                radius: 4.0,
            },
        );
        project
            .active_scene_mut()
            .node_mut(lamp)
            .unwrap()
            .transform
            .translation = [600.0, 700.0, 600.0];
        let lit = preview_commands(&project, &HashSet::new());
        assert_ne!(
            unlit, lit,
            "a lamp over the floor did not change its colours"
        );
    }

    #[test]
    fn box_image_and_cylinder_props_draw_in_the_preview() {
        use psxed_project::{MaterialResource, ResourceData};
        let mut project = ProjectDocument::new("props-in-preview");
        let material = project.add_resource(
            "Crate",
            ResourceData::Material(MaterialResource::opaque(None)),
        );
        let empty = preview_commands(&project, &HashSet::new()).len();
        let root = project.active_scene().root;
        let mut materials = [Some(material); psxed_project::BOX_PROP_FACE_COUNT];
        // A face without a material is skipped, as the cook skips it.
        materials[4] = None;
        let crate_id = project.active_scene_mut().add_node(
            root,
            "Crate",
            NodeKind::BoxProp {
                materials,
                uvs: [psxed_project::UvTransform::default(); psxed_project::BOX_PROP_FACE_COUNT],
                vertices: psxed_project::box_prop_vertices_for_size(512),
                collision_enabled: true,
                break_flags: 0,
                erosion: psxed_project::BoxPropErosion::default(),
            },
        );
        project
            .active_scene_mut()
            .node_mut(crate_id)
            .unwrap()
            .transform
            .translation = [512.0, 0.0, 512.0];
        let with_box = preview_commands(&project, &HashSet::new()).len();
        assert!(with_box > empty, "the Box Prop draws in the preview");
        assert_eq!(
            preview_commands(&project, &HashSet::from([crate_id])).len(),
            empty,
            "a hidden prop is not drawn"
        );

        let card = project.active_scene_mut().add_node(
            root,
            "Banner",
            NodeKind::ImageProp {
                material: Some(material),
                width: 256,
                height: 512,
                cylindrical_billboard: false,
                collision_enabled: false,
                collision_size: [256, 512, 64],
                destructible: None,
            },
        );
        project
            .active_scene_mut()
            .node_mut(card)
            .unwrap()
            .transform
            .translation = [256.0, 0.0, 256.0];
        let with_card = preview_commands(&project, &HashSet::new()).len();
        assert!(with_card > with_box, "the Image Prop draws in the preview");

        project.active_scene_mut().add_node(
            root,
            "Pillar",
            NodeKind::CylinderProp {
                materials: [Some(material); psxed_project::CYLINDER_PROP_MATERIAL_COUNT],
                uvs: Default::default(),
                geometry: psxed_project::CylinderPropGeometry::default(),
                collision_enabled: true,
            },
        );
        assert!(
            preview_commands(&project, &HashSet::new()).len() > with_card,
            "the Cylinder Prop draws in the preview"
        );
    }

    #[test]
    fn hiding_a_light_hides_its_gizmo_but_keeps_its_lighting() {
        // Hide is editor-only: the light still ships, so the preview keeps
        // lighting the room with it.
        let mut project = grid_project(true, false);
        let root = project.active_scene().root;
        let light = project.active_scene_mut().add_node(
            root,
            "Warm",
            NodeKind::PointLight {
                color: [255, 160, 64],
                intensity: 2.0,
                radius: 2.0,
            },
        );
        project
            .active_scene_mut()
            .node_mut(light)
            .unwrap()
            .transform
            .translation = [512.0, 256.0, 512.0];
        let shown = preview_commands(&project, &HashSet::new());
        let hidden = preview_commands(&project, &HashSet::from([light]));
        assert!(!shown.is_empty());
        assert_eq!(
            shown, hidden,
            "hiding the light changed the preview lighting"
        );
    }

    #[test]
    fn light_enemy_preview_grounds_from_idle_pose_instead_of_bind_pose() {
        let model = psx_asset::Model::from_bytes(include_bytes!(
            "../../../../projects/default/assets/models/rust_mantis/rust_mantis.psxmdl"
        ))
        .expect("tracked Light Enemy model");
        let animation = psx_asset::Animation::from_bytes(include_bytes!(
            "../../../../projects/default/assets/animations/rust_mantis_starter/idle.psxanim"
        ))
        .expect("tracked Light Enemy idle clip");

        let bind_lift = model.bind_pose_floor_lift();
        let posed_lift = preview_clip_floor_lift(&model, &animation);
        assert!(
            posed_lift > bind_lift,
            "fixture must expose the editor/runtime grounding mismatch: bind={bind_lift}, posed={posed_lift}"
        );

        let local_to_world = preview_local_to_world(&model, 448);
        let rotation = yaw_rotation_q12(0);
        let bind_origin = visual_model_origin(
            psx_engine::WorldVertex::new(0, 0, 0),
            bind_lift,
            local_to_world,
            [0, -640, 0],
            rotation,
        );
        let posed_origin = visual_model_origin(
            psx_engine::WorldVertex::new(0, 0, 0),
            posed_lift,
            local_to_world,
            [0, -640, 0],
            rotation,
        );
        assert!(
            posed_origin.y > bind_origin.y,
            "posed grounding must recover the buried preview: bind_y={}, posed_y={}",
            bind_origin.y,
            posed_origin.y,
        );
    }

    /// The default project's player seen from far away and far off the view
    /// axis (the editor's overview) is a small standing figure, not a streak.
    /// Past about 8,000 units off axis the model path's X rows overflowed the
    /// GTE's i16 range, so single-joint vertices collapsed onto one column
    /// while the blended seam vertices did not, and the triangles between them
    /// drew a long thin line lying along the screen.
    #[test]
    fn a_far_off_axis_player_keeps_a_standing_figure_aspect() {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../projects/default");
        let project = ProjectDocument::load_from_path(&root.join("project.ron"))
            .expect("tracked default project");
        let scene = project.active_scene();
        let player = scene
            .nodes()
            .iter()
            .find(|node| node.name == "Aletha (Player)")
            .expect("default player actor");
        let spawn = player.transform.translation;
        let mut hidden = HashSet::from([player.id]);
        hidden.extend(player.children.iter().copied());

        let mut textures = EditorTextures::new();
        textures.refresh(&project, &root);
        textures.refresh_models(&project, &root);
        let mut assets = crate::editor_assets::EditorAssets::new();
        assets.refresh(&project, &root);

        // The two frames of each pair are compared packet by packet: pin the
        // clock, or whatever animates between them is counted as the player.
        TEST_TICK.set(77);
        let frame = |camera: ViewportCameraState, hidden: &HashSet<NodeId>| {
            build_phase1_frame(
                &project,
                camera,
                false,
                false,
                hidden,
                NodeId::ROOT,
                None,
                None,
                &[],
                None,
                &textures,
                &assets,
            )
        };
        let key = |entry: &GpuCmdLogEntry| format!("{entry:?}");

        // The same camera on either side of the player, 9,500 units off axis.
        for (yaw_q12, side) in [(0u16, -1.0f32), (2048, 1.0)] {
            let camera = ViewportCameraState {
                mode: psxed_ui::ViewportCameraMode::Orbit,
                yaw_q12,
                pitch_q12: 300,
                radius: 24000,
                target: [(spawn[0] + side * 9500.0) as i32, 1000, spawn[2] as i32],
                position: [0; 3],
            };
            let with_player = frame(camera, &HashSet::new());
            let without = frame(camera, &hidden);
            let mut remaining: Vec<String> = without.cmd_log.iter().map(key).collect();
            let (mut x0, mut x1, mut y0, mut y1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
            let mut triangles = 0;
            for entry in &with_player.cmd_log {
                if let Some(at) = remaining.iter().position(|k| *k == key(entry)) {
                    remaining.swap_remove(at);
                    continue;
                }
                // Textured triangle (0x24..=0x27) or Gouraud (0x34..=0x37).
                let words: &[usize] = match entry.opcode {
                    0x24..=0x27 => &[1, 3, 5],
                    0x34..=0x37 => &[1, 4, 7],
                    _ => continue,
                };
                triangles += 1;
                for &w in words {
                    let word = entry.fifo.as_slice()[w];
                    let (x, y) = (word as u16 as i16 as i32, (word >> 16) as u16 as i16 as i32);
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y0 = y0.min(y);
                    y1 = y1.max(y);
                }
            }
            let (width, height) = (x1 - x0, y1 - y0);
            assert!(
                triangles >= 40,
                "yaw {yaw_q12}: only {triangles} triangles drawn"
            );
            assert!(
                height * 10 >= width * 13 && width >= 3,
                "yaw {yaw_q12}: the player is {width} x {height} on screen, not a standing figure"
            );
        }
    }
}

#[cfg(test)]
mod perf;
