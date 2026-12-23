//! What `--tune` sets of the variant `drawn` (`search.rs`), apart from it: [`crate::model::Tuning`] holds
//! them, and the example `look` takes the model without that search.

#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// The starts, how many of them are refined, how many of those the drawn maps judge.
    pub starts: f64,
    pub kept: f64,
    pub drawn: f64,
    /// The share of the work for the drawn maps.
    pub draws: f64,
    /// The step of the last descent's moves, a share of the map's side: its first and its last.
    pub far: f64,
    pub near: f64,
    /// What drawing and measuring a cell costs, about, in site pairs.
    pub cell: f64,
    /// With water the share of the moves that change the sizes' factor too, and by how much.
    pub scaled: f64,
    pub scaling: f64,
    /// On two levels a round's share of the draws that move level 0's zones and draw that level
    /// alone; the rest move level 1's below it, that level alone drawn (0: both levels a draw).
    pub above: f64,
    /// The weight, in the drawn maps' score, of how unlike the players are served
    /// ([`crate::fair::Fair::mean`]); of the port, of its own measure (RMG-AIM-013).
    pub fair: f64,
    /// With a variant's repair (branch `e30/borders`): the part of the draws' work spent, at the end, on
    /// maps already repaired, and what a cell's repair costs beside its draw, in site pairs.
    pub seen: f64,
    pub mend: f64,
    /// The layouts that reach the repaired maps where others are drawn before.
    pub finalists: f64,
    /// The part of their weight the sizes keep in what is judged unrepaired.
    pub sized: f64,
    /// The refinement on cells kept from move to move ([`crate::fast`]; 1: on), a connection's lack
    /// of a common border as a slope there (1: on).
    pub kept_cells: f64,
    pub soft: f64,
    /// The common border and the common ground from which that refinement takes a connection for
    /// safe, in place of the model's.
    pub border: f64,
    pub ground: f64,
    /// The start by [`crate::embed`]'s energy in place of the input's stage 1 (1: on), and that
    /// energy's shape.
    pub embed: f64,
    pub shrink: f64,
    pub edge: f64,
    pub touch: f64,
    pub over: f64,
    pub pull: f64,
    pub cross: f64,
    pub balance: f64,
    pub heat: f64,
    pub cool: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            starts: 4.0,
            kept: 4.0,
            drawn: 4.0,
            draws: 0.5,
            far: 0.1,
            near: 0.03,
            cell: 2.5,
            scaled: 0.0,
            scaling: 0.1,
            above: 0.5,
            fair: 0.0,
            seen: 0.0,
            mend: 15.0,
            finalists: 1.0,
            sized: 1.0,
            kept_cells: 1.0,
            soft: 1.0,
            border: 12.0,
            ground: 150.0,
            embed: 1.0,
            shrink: 0.9,
            edge: 0.8,
            touch: 0.95,
            over: 0.5,
            pull: 0.3,
            cross: 0.5,
            balance: 4.0,
            heat: 0.5,
            cool: 0.01,
        }
    }
}

impl Options {
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        *match name {
            "starts" => &mut self.starts,
            "kept" => &mut self.kept,
            "drawn" => &mut self.drawn,
            "draws" => &mut self.draws,
            "far" => &mut self.far,
            "near" => &mut self.near,
            "cell" => &mut self.cell,
            "scaled" => &mut self.scaled,
            "scaling" => &mut self.scaling,
            "above" => &mut self.above,
            "fair" => &mut self.fair,
            "seen" => &mut self.seen,
            "mend" => &mut self.mend,
            "finalists" => &mut self.finalists,
            "sized" => &mut self.sized,
            "keep" => &mut self.kept_cells,
            "soft" => &mut self.soft,
            "safe_border" => &mut self.border,
            "safe_ground" => &mut self.ground,
            "embed" => &mut self.embed,
            "shrink" => &mut self.shrink,
            "edge" => &mut self.edge,
            "touch" => &mut self.touch,
            "over" => &mut self.over,
            "pull" => &mut self.pull,
            "cross" => &mut self.cross,
            "balance" => &mut self.balance,
            "heat" => &mut self.heat,
            "cool" => &mut self.cool,
            _ => return None,
        } = value;
        Some(())
    }
}
