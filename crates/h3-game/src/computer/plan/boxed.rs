//! A bounded search read in a box around its start before the whole map: a search reads every
//! tile of its box ahead (`h3_adventure`'s spots), and the reach of one hero's day (a
//! colleague's claims, an enemy's threat) is a small part of a large map.
//!
//! The box changes nothing a search finds as long as no step of it would leave the box: then
//! every node, its values and the order of the reached places are the whole map's. A step
//! leaves it from a node on the box's own edge, not the map's, or through a passage (a
//! teleporter, a Castle Gate), which the caller's asks see ([`super::gates::Threat`]). So the box
//! grows until neither happened.

use h3_adventure::{ComputerSearch, Pos, SearchStart, SearchWindow};

/// The prices of a step the boxes are as wide as the search's bound allows: plain ground's (100)
/// and the best road's (50).
const STRIDES: [u32; 2] = [100, 50];

/// `search` from `start` on a map of `width` × `height`, read in the first box around the start
/// that it does not leave, else over the whole map: a box a step wider than the start's bound goes
/// at each of [`STRIDES`]. `passed` tells whether the last search went through a passage, which may
/// lead anywhere: the whole map then, as at once for a box as large.
pub(in crate::computer) fn boxed(
    (width, height): (u16, u16),
    start: &SearchStart,
    search: impl Fn(&SearchStart) -> Option<ComputerSearch>,
    passed: impl Fn() -> bool,
) -> Option<ComputerSearch> {
    let whole = SearchWindow {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    for stride in STRIDES {
        let window = around(start, stride, (width, height));
        if window == whole {
            break;
        }
        let near = search(&SearchStart {
            window: Some(window),
            ..*start
        })?;
        if passed() {
            break;
        }
        if !edge(window, (width, height)).any(|(x, y)| {
            let tile = Pos::new(x, y, start.from.level);
            near.node(tile).is_some() || near.pass_node(tile).is_some()
        }) {
            return Some(near);
        }
    }
    search(start)
}

/// The box around `start`'s tile a step wider than its bound goes at `stride` a step, on the map.
fn around(start: &SearchStart, stride: u32, (width, height): (u16, u16)) -> SearchWindow {
    let within = u16::try_from(start.bound / stride).unwrap_or(u16::MAX);
    let (before, after) = (within.saturating_add(1), within.saturating_add(2));
    let from = start.from;
    SearchWindow {
        left: from.x.saturating_sub(before),
        top: from.y.saturating_sub(before),
        right: from.x.saturating_add(after).min(width),
        bottom: from.y.saturating_add(after).min(height),
    }
}

/// The columns and rows of `window`'s tiles from which a step leaves it: its own edges, not the
/// map's.
fn edge(window: SearchWindow, (width, height): (u16, u16)) -> impl Iterator<Item = (u16, u16)> {
    let columns = [
        (window.left > 0).then_some(window.left),
        (window.right < width).then(|| window.right - 1),
    ];
    let rows = [
        (window.top > 0).then_some(window.top),
        (window.bottom < height).then(|| window.bottom - 1),
    ];
    let columns = columns.into_iter().flatten();
    let rows = rows.into_iter().flatten();
    let upright = columns.flat_map(move |x| (window.top..window.bottom).map(move |y| (x, y)));
    let level = rows.flat_map(move |y| (window.left..window.right).map(move |x| (x, y)));
    upright.chain(level)
}

#[cfg(test)]
mod tests;
