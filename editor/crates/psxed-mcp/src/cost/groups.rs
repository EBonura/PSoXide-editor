pub(crate) fn group(name: &str) -> usize {
    if name.contains("psx_grid::render::") {
        0
    } else if name.contains("facet_reflection") {
        1
    } else if name.contains("psx_grid::collision::")
        || name.contains("psx_grid::walk::")
        || name.contains("psx_engine::collision_query::")
    {
        2
    } else if name.contains("psx_engine::render3d::")
        || name.contains("model_rendering::")
        || name.contains("psx_asset::tracks::")
    {
        3
    } else if name.contains("psx_pad::") {
        4
    } else if name == "[outside mapped functions]" {
        5
    } else {
        6
    }
}
