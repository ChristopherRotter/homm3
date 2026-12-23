//! `--dump FILE`: a run's maps one by one, tab-separated, so two runs or two variants compare case
//! by case (a mean over some hundred cases moves by less than its noise). A line `M` a map, a line
//! `Z` a zone, a line `C` a connection, a line `F` the motion of the map its layout keeps and how
//! alike the players are served.

use std::fmt::Write;

use h3_rmg::{LayoutMeasure, LayoutObjective};

use crate::drawn::Drawn;
use crate::fair::Fair;
use crate::model::Expected;

/// The objectives the cost takes, in the dump's order.
const TAKEN: [LayoutObjective; 8] = [
    LayoutObjective::Teleports,
    LayoutObjective::Unmade,
    LayoutObjective::Size,
    LayoutObjective::WorstSize,
    LayoutObjective::Spread,
    LayoutObjective::Levels,
    LayoutObjective::NoZone,
    LayoutObjective::Sea,
];

fn estimate(e: &Expected) -> String {
    let all = [
        e.miss, 0.0, e.size, e.worst, e.spread, e.levels, e.no_zone, e.sea,
    ];
    all.map(|v| format!("{:.2}", 100.0 * v)).join("\t")
}

/// A map's lines.
#[allow(clippy::too_many_arguments)]
pub fn lines(
    head: &str,
    cost: f64,
    ms: f64,
    layout: &LayoutMeasure,
    model: &(Expected, Vec<[bool; 2]>),
    drawn: Option<&(Drawn, Expected)>,
) -> String {
    let mut out = format!("M\t{head}\t{cost:.3}\t{ms:.2}");
    for o in TAKEN {
        let _ = write!(out, "\t{:.2}", f64::from(layout.get(o).score()) / 100.0);
    }
    let none = Expected::default();
    let of = |e: &Expected| estimate(e);
    let _ = writeln!(
        out,
        "\t{}\t{}",
        of(&model.0),
        of(drawn.map_or(&none, |(_, e)| e))
    );
    // How unlike the players' start zones' land is, and their ways to the zones beside them.
    out.truncate(out.trim_end().len());
    for unlike in layout.starts {
        let _ = match unlike {
            Some(v) => write!(out, "\t{:.2}", f64::from(v) / 100.0),
            None => write!(out, "\t-"),
        };
    }
    out.push('\n');
    // Per zone its land and spread as measured, its land and coast as drawn.
    for z in &layout.zones {
        let (land, coast) = drawn.map_or((0, 0), |(d, _)| (d.land[z.zone][0], d.coast[z.zone]));
        let _ = writeln!(
            out,
            "Z\t{head}\t{}\t{}\t{land}\t{coast}\t{}",
            z.level, z.land, z.spread
        );
    }
    for (k, (c, [across, meets])) in layout.connections.iter().zip(&model.1).enumerate() {
        let common = drawn.map_or(0, |(d, _)| d.common[k]);
        let ways: String = c.ways.iter().map(|w| format!("{w:?},")).collect();
        let _ = writeln!(
            out,
            "C\t{head}\t{}\t{}\t{common}\t{ways}",
            u8::from(*across),
            u8::from(*meets)
        );
    }
    out
}

/// A map's line `F`.
pub fn fair(head: &str, motion: Option<&str>, f: Option<Fair>) -> String {
    let f = f.unwrap_or_default();
    let shares = [f.land, f.around, f.near, f.apart, f.distance];
    let shares = shares.map(|v| format!("{:.2}", 100.0 * v)).join("\t");
    format!("F\t{head}\t{}\t{shares}\n", motion.unwrap_or("none"))
}
