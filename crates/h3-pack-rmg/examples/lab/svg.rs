//! A run's picture (the input's viewer as a dump): each level's cells by zone, the zones' centres
//! with their base size and size error, the template's connections by the way step 6 made.

use std::fmt::Write as _;

use h3_rmg::{LayoutMeasure, StepState, WORST, Way, ZoneMeasure};

const CELL: i32 = 6;
const TOP: i32 = 46;

/// The zone's colour: hues a golden angle apart; paler for water.
fn colour(zone: usize, water: bool) -> String {
    let hue = zone * 137 % 360;
    match water {
        true => format!("hsl({hue},30%,82%)"),
        false => format!("hsl({hue},45%,{}%)", 58 + zone % 3 * 7),
    }
}

/// The map as step 6 left it, under `title`.
pub fn draw(state: &StepState<'_>, layout: &LayoutMeasure, title: &str) -> String {
    let (w, h, levels) = state.cells.size();
    let left = |level: i32| level * (w + 4) * CELL + 10;
    let (width, height) = (left(levels - 1) + w * CELL + 10, TOP + h * CELL + 10);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         font-family=\"sans-serif\">\n<rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>\n\
         <text x=\"10\" y=\"18\" font-size=\"14\">{title}</text>\n\
         <text x=\"10\" y=\"36\" font-size=\"11\" fill=\"#444\">connections: by land green, \
         shipyard cyan, gates blue, monoliths red dashed; zone: base size, size error</text>\n"
    );
    let known = layout.zones.len();
    for level in 0..levels {
        let _ = writeln!(
            out,
            "<rect x=\"{}\" y=\"{TOP}\" width=\"{}\" height=\"{}\" fill=\"#222\"/>",
            left(level),
            w * CELL,
            h * CELL
        );
        for y in 0..h {
            // Runs of one zone and kind of ground.
            let kind = |x: i32| {
                let c = state.cells.get(x, y, level)?;
                let zone = usize::from(c.zone_byte());
                (zone < state.zones.len()).then_some((zone, c.land() == 8))
            };
            let mut x = 0;
            while x < w {
                let from = x;
                let run = kind(x);
                while x < w && kind(x) == run {
                    x += 1;
                }
                let Some((zone, water)) = run else {
                    continue;
                };
                let fill = if zone < known {
                    colour(zone, water)
                } else {
                    "#9fc3e6".to_owned()
                };
                let _ = writeln!(
                    out,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{CELL}\" fill=\"{fill}\"/>",
                    left(level) + from * CELL,
                    TOP + y * CELL,
                    (x - from) * CELL
                );
            }
        }
    }
    let at = |zone: usize| {
        let [x, y, z] = state.zones[zone].position;
        [left(z) + x * CELL + CELL / 2, TOP + y * CELL + CELL / 2]
    };
    for c in &layout.connections {
        let [a, b] = state.template.connections[c.connection].zones.map(at);
        let style = if c.teleported() {
            "stroke=\"#d00000\" stroke-dasharray=\"6 4\""
        } else if c.ways.contains(&Way::Gates) {
            "stroke=\"#1040d0\""
        } else if c.ways.contains(&Way::Shipyard) {
            "stroke=\"#0090a0\""
        } else {
            "stroke=\"#107010\""
        };
        let _ = writeln!(
            out,
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke-width=\"2.5\" {style}/>",
            a[0], a[1], b[0], b[1]
        );
    }
    for z @ ZoneMeasure { zone, size, .. } in &layout.zones {
        let [x, y] = at(z.zone);
        let row = &state.template.zones[*zone];
        let _ = writeln!(
            out,
            "<circle cx=\"{x}\" cy=\"{y}\" r=\"4\" fill=\"#000\"/><text x=\"{}\" y=\"{}\" \
             font-size=\"11\" stroke=\"#fff\" stroke-width=\"3\" paint-order=\"stroke\">{} · {} \
             %</text>",
            x + 6,
            y - 5,
            row.base_size,
            (size * 100).div_ceil(WORST)
        );
    }
    out.push_str("</svg>\n");
    out
}
