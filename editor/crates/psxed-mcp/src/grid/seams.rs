//! Check a designer-selected continuous patch. Open courts, stairs and
//! skylights are intentional elsewhere, so never scan or fill a whole map.
use super::{check_rect, read::MapShow, Cells};
use psxed_project::grid::GridRoom;

/// Check all shared edges of a rectangular run in one room. A missing
/// surface is a gap even if both of its neighbours are also absent.
pub fn check(room: &GridRoom, cells: Cells, show: MapShow) -> Result<String, String> {
    let rect = cells.rect();
    if rect.clipped_to(room) != Some(rect) {
        return Err(format!(
            "Requested sectors {:?}..{:?} extend outside {}",
            rect.min, rect.max, room.name
        ));
    }
    check_rect(&rect)?;
    let mut edges = 0;
    for ceiling in [false, true] {
        if matches!(
            (show, ceiling),
            (MapShow::Floor, true) | (MapShow::Ceiling, false)
        ) {
            continue;
        }
        let kind = if ceiling { "ceiling" } else { "floor" };
        let corners = |cell| {
            let [x, z] = room
                .local(cell)
                .ok_or_else(|| format!("Outside room at {cell:?}"))?;
            if room.sector(x, z).is_none() && !room.leaves.in_sector(cell).is_empty() {
                return Err(format!(
                    "Nonstandard leaf at {cell:?}. Check individual leaves."
                ));
            }
            let s = room
                .sector(x, z)
                .ok_or_else(|| format!("Missing sector at {cell:?}"))?;
            if !s.is_single_span() {
                return Err(format!(
                    "Multiple storeys at {cell:?}. Select a single-storey run."
                ));
            }
            let surface = if ceiling {
                s.ground_ceiling()
            } else {
                s.ground_floor()
            };
            surface
                .map(|p| p.heights)
                .ok_or_else(|| format!("Missing {kind} at {cell:?}"))
        };
        for z in rect.min[1]..=rect.max[1] {
            for x in rect.min[0]..=rect.max[0] {
                let cell = [x, z];
                let h = corners(cell)?;
                // Compare the same two endpoints in world order (NW NE SE SW).
                for (axis, a, b) in [(0, [1, 2], [0, 3]), (1, [3, 2], [0, 1])] {
                    if cell[axis] == rect.max[axis] {
                        continue;
                    }
                    let mut next = cell;
                    next[axis] += 1;
                    let other = corners(next)?;
                    let here = a.map(|i| h[i]);
                    let there = b.map(|i| other[i]);
                    if here != there {
                        return Err(format!("Uneven {kind} between {cell:?} and {next:?}. Edge heights {here:?} and {there:?} in grid units."));
                    }
                    edges += 1;
                }
            }
        }
    }
    Ok(format!(
        "Continuous {show:?} across {} sectors in {}. Checked {edges} shared edges.",
        rect.count(),
        room.name
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use psxed_project::grid::{GridSector, GridSurface};
    fn patch() -> (GridRoom, Cells) {
        let mut r = GridRoom::new_derived("vault", 2, 2);
        r.origin = [-3, -8];
        for x in 0..2 {
            for z in 0..2 {
                let mut top = GridSurface::flat(2048, None);
                let y = 2048 + 64 * x as i32 + 128 * z as i32;
                top.heights = [y, y + 64, y + 192, y + 128];
                r.set_sector(
                    x,
                    z,
                    Some(GridSector::with_surfaces(
                        Some(GridSurface::flat(0, None)),
                        Some(top),
                    )),
                );
            }
        }
        (
            r,
            Cells {
                from: [-2, -7],
                to: Some([-3, -8]),
            },
        )
    }
    #[test]
    fn slope_and_one_bad_corner() {
        let (mut r, c) = patch();
        assert!(check(&r, c, MapShow::Both).unwrap().contains("8 shared"));
        r.sector_mut(1, 1)
            .unwrap()
            .ground_ceiling_mut()
            .unwrap()
            .heights[0] += 64;
        assert!(check(&r, c, MapShow::Ceiling)
            .unwrap_err()
            .contains("Uneven ceiling"));
    }
    #[test]
    fn open_and_outside() {
        let (mut r, mut c) = patch();
        r.sector_mut(1, 0).unwrap().set_ground_ceiling(None);
        assert!(check(&r, c, MapShow::Floor).is_ok());
        assert!(check(&r, c, MapShow::Both)
            .unwrap_err()
            .contains("Missing ceiling at [-2, -8]"));
        c.to = Some([i32::MIN, 0]);
        assert!(check(&r, c, MapShow::Floor).is_err());
    }
}
