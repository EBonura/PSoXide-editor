//! Shared three-bay covered entrance for the Cleft and the Return Channel.
use psxed_mcp::grid::{read::MapShow, seams, Cells};
use psxed_project::grid::GridRoom;

pub fn join(r: &mut GridRoom) -> Result<(), String> {
    for x in 3..=5 {
        let ceiling = |z| {
            r.sector(x, z)
                .and_then(|s| s.ground_ceiling())
                .cloned()
                .ok_or_else(|| format!("Expected ceiling in bay {x},{z}"))
        };
        let mut panel = ceiling(13)?;
        let rib = ceiling(11)?.heights;
        let hall = panel.heights;
        panel.heights = [rib[3], rib[2], hall[1], hall[0]];
        r.sector_mut(x, 12)
            .ok_or("Missing floor below lining")?
            .set_ground_ceiling(Some(panel));
    }
    seams::check(
        r,
        Cells {
            from: r.world_cell(3, 11),
            to: Some(r.world_cell(5, 13)),
        },
        MapShow::Both,
    )?;
    Ok(())
}
