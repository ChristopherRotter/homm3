//! The market's rates (ADV-MKT-002, E08 T132a1; increment 14's design note §2, survey
//! `docs/rules/surveys/E08-trades.md` §4): what a Trading Post, a Freelancer's Guild and a Black
//! Market trade at, and the town's Marketplace with its own count (E08 decisions 361, 370).
//!
//! Every step is the original's x87 arithmetic (`market_resources_proc` 0x5ECFE0,
//! `market_creature_rate` 0x5ECE80, `market_buy_artifact_proc` 0x5ED9E0), computed exactly in
//! integers with [`X87`] (ADR-0003: no floats): an integer or a product stored to binary32, a
//! quotient at the FPU's 53 bits stored to binary32, and the rounding `trunc(x + 0.5)` at 53 bits
//! (the runtime's `_ftol` after an `fadd` of 0.5). A rate is a [`Lot`]: so many given for one
//! wanted, or one given for so many. The original's rounding is the rule (D-71, E08 decision
//! 365), not a quirk.
//!
//! Since E09 T89b2 (TWN-MKT-006, the town epic's design note §165) a second [`Trader`]: the
//! original computer's own lot (`market_trade_factor` 0x5ECD20), its gain on a sale for the cost
//! resource and its Artifact Merchants' price (`ai_artifact_market_price` 0x524550), at the
//! FPU's 53 bits with no store to binary32 (`TWN-QUIRK-38`, under AI-QUIRK-1's flag: the game
//! picks the trader).

use alloc::vec::Vec;

use h3_content::ResourceId;
use h3_kernel::arith::{DOUBLE_BITS, SINGLE_BITS, SINGLE_FRAC_BITS, X87};
use h3_kernel::{CanonicalHash, StateHasher};

/// A rate as the original states it (ADV-MKT-002): `give` of the given for `take` of the wanted,
/// one of the two 1, both at least 1. A trade is a whole number of lots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lot {
    /// How many of the given one lot takes.
    pub give: u32,
    /// How many of the wanted one lot gives.
    pub take: u32,
}

/// Who trades at a market's window (ADV-MKT-002, TWN-MKT-006; E09 T89b2, the town epic's design
/// note §165): the lots, the gains and the Artifact Merchants' prices it gets. The game picks it
/// (a town's window and since E12 T41 a Black Market's the computer's for a player whose setup is
/// not human while AI-QUIRK-1's flag is on, `TWN-QUIRK-38`, `ADV-QUIRK-92`; any other map market's
/// the human's); the creature sale and the
/// artifact sale are the human's for both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trader {
    /// The human's screens (`market_resources_proc` 0x5ECFE0, `market_buy_artifact_proc`
    /// 0x5ED9E0): [`MarketParams::resource_lot`], [`MarketParams::artifact_price`], whole lots.
    Human,
    /// The original computer's own arithmetic (`market_trade_factor` 0x5ECD20,
    /// `ai_market_trades` 0x42AC20, `ai_artifact_market_price` 0x524550):
    /// [`MarketParams::computer_lot`], [`MarketParams::computer_artifact_price`] and
    /// [`Trader::gain`]'s sale for the cost resource; never better than the human's.
    Computer,
}

impl Trader {
    /// Both, in their tables' order.
    const BOTH: [Self; 2] = [Self::Human, Self::Computer];

    /// The trader's place in the derived tables.
    const fn index(self) -> usize {
        match self {
            Self::Human => 0,
            Self::Computer => 1,
        }
    }

    /// What `lots` lots of `lot` gain of the wanted resource (ADV-MKT-003; TWN-MKT-006): the
    /// human's `lots × take`; the computer's the same for a lot of more than one given, and for a
    /// lot of one given for n wanted trunc(lots / fl64(1 / n)), both operations at 53 bits
    /// (`ai_market_trades` 0x42AD7A, 0x42AD96: the gain over the factor fl64(1 / n) the lot was
    /// read from), which is one short of lots × n where fl64(1 / n) lies above 1 / n and the
    /// quotient falls under the integer (T-47, `TWN-QUIRK-38`: in the base pack n = 75 and 150,
    /// 3 781 of the lots from 1 to 20 000 each; three gems for 224 gold at two Marketplaces).
    // rule: ADV-MKT-003, TWN-MKT-006
    pub fn gain(self, lot: Lot, lots: u32) -> u64 {
        let whole = u64::from(lots) * u64::from(lot.take);
        match self {
            Self::Computer if lot.give == 1 && lot.take > 1 => {
                // fl64(1 / n) · 2^SCALE (the same rounding: a power of two), and the gain's
                // quotient as lots · 2^SCALE over it, the same value; a quotient of 2^64 or more
                // saturates (no treasury holds it).
                let unit = X87::int(1 << SCALE);
                let factor = unit.over(X87::int(u64::from(lot.take)));
                factor
                    .and_then(|f| X87::int(u64::from(lots) << SCALE).over(f))
                    .map_or(whole, X87::trunc)
            }
            _ => whole,
        }
    }
}

/// Why [`MarketParams::new`] refused its tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarketParamsError {
    /// The two value tables are empty or differ in length (one value per resource each).
    Values,
    /// A value is 0: a rate would divide by it.
    ZeroValue,
    /// No row, or more than `u8::MAX` (a count is a `u8`).
    Rows,
    /// A factor is 0.
    ZeroFactor,
    /// The cost resource is not one the value tables value (E08 T133b, ADV-Q60).
    Cost,
}

/// The market's parameters (ADV-MKT-002; the adventure part's `[market]`, Tier 2): a value per
/// resource for the trades and the sale (the original's `resource_values` 0x68C482: 250, 500,
/// 250, 500, 500, 500, 1) and one for an artifact's price (`resource_values_artifacts` 0x68C492:
/// 125, 250, 125, 250, 250, 250, 1), both in the core's resource order; and three factors per
/// count of Marketplaces from 1, in hundredths (`market_resource_rates` 0x678344,
/// `market_artifact_rates` 0x678370, `market_creature_rates` 0x67839C), each used as the binary32
/// nearest it, as the executable holds them. A creature's and an artifact's value is their cost in
/// the parameters' cost resource (the original's gold: the creature record's +0x38, the
/// artifact's cost; E08 T133b, ADV-Q60 (a)), which [`Self::cost`] names and the caller reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketParams {
    cost: ResourceId,
    values: Vec<u16>,
    artifact_values: Vec<u16>,
    rows: Vec<Row>,
    /// By [`Trader`] (E09 T89b2), then by count from 1, then by the given resource, then by the
    /// wanted one: each trade's lot ([`Self::trader_lot`]; E09 T58a2, computed once at the build,
    /// not hashed: the listing and the view read every pair's at every step inside a window).
    lots: [Vec<Option<Lot>>; 2],
    /// By [`Trader`], then by count from 1, then by resource: the least of it one lot of a trade
    /// takes ([`Self::trader_cheapest_lot`]; E09 T58a2, derived, not hashed).
    cheapest: [Vec<Option<u32>>; 2],
    /// By [`Trader`], then by resource: the most of [`Self::trader_cheapest_lot`] over every
    /// count ([`Self::trader_cheapest_at_every_count`]; derived, not hashed).
    worst: [Vec<Option<u32>>; 2],
}

/// One count's three factors, each the binary32 nearest its hundredths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Row {
    resources: X87,
    artifacts: X87,
    creatures: X87,
}

/// The scale of a stored quotient: `f32(v / a) · 2^32` is `f32(v · 2^32 / a)` exactly (the two
/// roundings do not depend on a power of two), and the scaled value keeps every bit [`X87`]
/// holds for any quotient of a `u16` value by a product of a `u32` cost and a factor of at most
/// 655.35, so a small quotient (a dear creature sold for gold) loses nothing.
const SCALE: u32 = 32;

impl MarketParams {
    /// The parameters: the cost resource (a creature's and an artifact's value is their cost in
    /// it), the two value tables by resource and, by count from 1, the resources', the
    /// artifacts' and the creatures' factors in hundredths.
    pub fn new(
        cost: ResourceId,
        values: Vec<u16>,
        artifact_values: Vec<u16>,
        rows: &[[u16; 3]],
    ) -> Result<Self, MarketParamsError> {
        if values.is_empty() || values.len() != artifact_values.len() {
            return Err(MarketParamsError::Values);
        }
        if cost.index() >= values.len() {
            return Err(MarketParamsError::Cost);
        }
        if values.iter().chain(&artifact_values).any(|&v| v == 0) {
            return Err(MarketParamsError::ZeroValue);
        }
        if rows.is_empty() || rows.len() > usize::from(u8::MAX) {
            return Err(MarketParamsError::Rows);
        }
        let factor = |hundredths: u16| match hundredths {
            0 => Err(MarketParamsError::ZeroFactor),
            p => Ok(single_ratio(p)),
        };
        let rows = rows
            .iter()
            .map(|&[r, a, c]| {
                Ok(Row {
                    resources: factor(r)?,
                    artifacts: factor(a)?,
                    creatures: factor(c)?,
                })
            })
            .collect::<Result<_, _>>()?;
        let mut params = Self {
            cost,
            values,
            artifact_values,
            rows,
            lots: [Vec::new(), Vec::new()],
            cheapest: [Vec::new(), Vec::new()],
            worst: [Vec::new(), Vec::new()],
        };
        params.derive_lots();
        Ok(params)
    }

    /// Fills the derived tables (E09 T58a2; since E09 T89b2 for each [`Trader`]): each count's
    /// lot of each pair of two resources (the arithmetic [`Self::resource_lot`] and
    /// [`Self::computer_lot`] name), then for each count and resource the least of it a lot of a
    /// trade for another resource takes, then for each resource the most of those over the counts
    /// (none where a count has none).
    fn derive_lots(&mut self) {
        let width = self.values.len();
        let resources = || (0..width).filter_map(ResourceId::from_index);
        for trader in Trader::BOTH {
            let mut lots = Vec::with_capacity(self.rows.len() * width * width);
            for row in &self.rows {
                for (give, &given) in self.values.iter().enumerate() {
                    let a = stored(u32::from(given))
                        .times(row.resources)
                        .round(SINGLE_BITS);
                    for (take, &wanted) in self.values.iter().enumerate() {
                        let wanted = u32::from(wanted);
                        let of = || match trader {
                            Trader::Human => lot(a, wanted),
                            Trader::Computer => computer_lot(given, wanted, row.resources),
                        };
                        lots.push((give != take).then(of).flatten());
                    }
                }
            }
            self.lots[trader.index()] = lots;
            let mut cheapest = Vec::with_capacity(self.rows.len() * width);
            for count in 1..=self.counts() {
                for give in resources() {
                    let least = resources()
                        .filter_map(|take| self.trader_lot(trader, count, give, take))
                        .map(|lot| lot.give.max(1))
                        .min();
                    cheapest.push(least);
                }
            }
            self.worst[trader.index()] = (0..width)
                .map(|give| {
                    (cheapest.iter().skip(give).step_by(width))
                        .try_fold(0, |most: u32, least| least.map(|least| most.max(least)))
                })
                .collect();
            self.cheapest[trader.index()] = cheapest;
        }
    }

    /// The resource a creature's and an artifact's cost is read in for the market (E08 T133b,
    /// ADV-Q60 (a): the base pack's gold, the original's creature record's +0x38 and artifact
    /// cost).
    pub const fn cost(&self) -> ResourceId {
        self.cost
    }

    /// The counts of Marketplaces the parameters know: 1 to this.
    pub fn counts(&self) -> u8 {
        // At most `u8::MAX` rows (`new`).
        u8::try_from(self.rows.len()).unwrap_or(u8::MAX)
    }

    /// The least of `give` one lot of a trade for another resource takes at `count` Marketplaces
    /// (E09 T58a2: the legal listing's test of a town's window, `h3_game`'s, without a lot's
    /// arithmetic): the least [`Self::resource_lot`]'s `give` (at least 1) over every other
    /// resource the parameters value; none outside the counts, for a resource they do not value,
    /// or with no other resource. The human's [`Self::trader_cheapest_lot`].
    pub fn cheapest_lot(&self, count: u8, give: ResourceId) -> Option<u32> {
        self.trader_cheapest_lot(Trader::Human, count, give)
    }

    /// [`Self::cheapest_lot`] of `trader`'s lots (E09 T89b2: [`Self::computer_lot`]'s for the
    /// computer).
    pub fn trader_cheapest_lot(&self, trader: Trader, count: u8, give: ResourceId) -> Option<u32> {
        let row = usize::from(count).checked_sub(1)?;
        let width = self.values.len();
        (give.index() < width)
            .then(|| self.cheapest[trader.index()].get(row * width + give.index()))
            .flatten()
            .copied()
            .flatten()
    }

    /// The most of [`Self::cheapest_lot`] of `give` over every count (E09 T58a2): a treasury
    /// holding it pays a lot of `give` at any count; none where a count has none. The human's
    /// [`Self::trader_cheapest_at_every_count`].
    pub fn cheapest_at_every_count(&self, give: ResourceId) -> Option<u32> {
        self.trader_cheapest_at_every_count(Trader::Human, give)
    }

    /// [`Self::cheapest_at_every_count`] of `trader`'s lots (E09 T89b2).
    pub fn trader_cheapest_at_every_count(&self, trader: Trader, give: ResourceId) -> Option<u32> {
        self.worst[trader.index()]
            .get(give.index())
            .copied()
            .flatten()
    }

    /// The value of `resource` in a trade and a creature sale, if the parameters value it.
    pub fn value(&self, resource: ResourceId) -> Option<u16> {
        self.values.get(resource.index()).copied()
    }

    /// The value of `resource` in an artifact's price, if the parameters value it.
    pub fn artifact_value(&self, resource: ResourceId) -> Option<u16> {
        self.artifact_values.get(resource.index()).copied()
    }

    /// The binary32 bit patterns of the resources', the artifacts' and the creatures' factors at
    /// `count` Marketplaces (the original-data check compares them with the executable's
    /// tables); none outside the counts.
    pub fn factor_bits(&self, count: u8) -> Option<[u32; 3]> {
        let row = self.row(count)?;
        Some([
            row.resources.to_f32_bits(),
            row.artifacts.to_f32_bits(),
            row.creatures.to_f32_bits(),
        ])
    }

    /// The lot of a trade of `give` for `take` at `count` Marketplaces (screen 0,
    /// `market_resources_proc` 0x5ECFE0): a = f32(v(give) × R), q = f32(v(take) / a); q ≥ 1
    /// gives round(q) of `give` for one `take`, else one `give` for round(1 / q) of `take`. None
    /// for a resource for itself, a count outside the parameters, a resource they do not value,
    /// or a lot past `u32`.
    // rule: ADV-MKT-002
    pub fn resource_lot(&self, count: u8, give: ResourceId, take: ResourceId) -> Option<Lot> {
        self.trader_lot(Trader::Human, count, give, take)
    }

    /// The original computer's lot of a trade of `give` for `take` at `count` Marketplaces
    /// (TWN-MKT-006, `TWN-QUIRK-38`; `market_trade_factor` 0x5ECD20, from `ai_market_trades`
    /// 0x42AC20; survey `E09-last-rules.md` §4.1): f = v(take) / (v(give) × R) at 53 bits (both
    /// values exact, R the resources' binary32 factor widened, no store to binary32); f ≥ 1 gives
    /// trunc(f + fl64(0.999)) of `give` for one `take`, else one `give` for trunc(1 / f) of
    /// `take`, whose gain [`Trader::gain`] gives. Never better than [`Self::resource_lot`]: in the
    /// base pack 98 of its 420 cells are worse (a gem for 4 crystal at five, the human's 3; 174
    /// gold for a gem at six, the human's 175). None as [`Self::resource_lot`].
    // rule: TWN-MKT-006
    pub fn computer_lot(&self, count: u8, give: ResourceId, take: ResourceId) -> Option<Lot> {
        self.trader_lot(Trader::Computer, count, give, take)
    }

    /// `trader`'s lot ([`Self::resource_lot`], [`Self::computer_lot`]), read from the table the
    /// build computed (`derive_lots`).
    pub fn trader_lot(
        &self,
        trader: Trader,
        count: u8,
        give: ResourceId,
        take: ResourceId,
    ) -> Option<Lot> {
        // E09 T58a2: read from the table the build computed (`derive_lots`).
        let width = self.values.len();
        let row = usize::from(count).checked_sub(1)?;
        if give.index() >= width || take.index() >= width {
            return None;
        }
        let at = (row * width + give.index()) * width + take.index();
        self.lots[trader.index()].get(at).copied().flatten()
    }

    /// Every lot of a trade of `trader` at `count` Marketplaces with its given and its wanted,
    /// the given then the wanted in the core's order, a resource for itself and a pair without a
    /// lot left out (E09 T89b2: the view's and the listing's trades, ADV-MKT-008, read from the
    /// count's row of the table the build computed); none outside the counts.
    pub fn trader_lots(
        &self,
        trader: Trader,
        count: u8,
    ) -> impl Iterator<Item = (ResourceId, ResourceId, Lot)> + '_ {
        let width = self.values.len();
        let cells = width * width;
        let row = usize::from(count).checked_sub(1);
        let lots = &self.lots[trader.index()];
        let table = row.and_then(|row| lots.get(row * cells..(row + 1) * cells));
        let pairs = (0..width).flat_map(move |give| (0..width).map(move |take| (give, take)));
        pairs
            .zip(table.unwrap_or_default())
            .filter_map(|((give, take), lot)| {
                let pair = ResourceId::from_index(give).zip(ResourceId::from_index(take));
                lot.zip(pair).map(|(lot, (give, take))| (give, take, lot))
            })
    }

    /// The lot of a creature of cost `cost` (in [`Self::cost`]'s resource) sold for `take` at `count` Marketplaces (screen 4,
    /// `market_creature_rate` 0x5ECE80): a = f32(f32(cost) × C), q = f32(v(take) / a); q ≥ 1
    /// gives round(q) creatures for one `take`, else one creature for round(1 / q) of `take`. None
    /// for a creature of no cost, a count outside the parameters, a resource they do not
    /// value, or a lot past `u32`.
    // rule: ADV-MKT-002
    pub fn creature_lot(&self, count: u8, cost: u32, take: ResourceId) -> Option<Lot> {
        let row = self.row(count)?;
        let wanted = value(&self.values, take)?;
        lot(stored(cost).times(row.creatures).round(SINGLE_BITS), wanted)
    }

    /// The price in `pay` of an artifact of cost `cost` (in [`Self::cost`]'s resource) at `count` Marketplaces (screen 2,
    /// `market_buy_artifact_proc` 0x5ED9E0): a = f32(f32(w(pay)) × A), round(f32(f32(cost) /
    /// a)). None for an artifact of no cost, a price that rounds to 0 (no price, as the
    /// original's 0), a count outside the parameters, a resource they do not value, or a price
    /// past `u32`.
    // rule: ADV-MKT-002
    pub fn artifact_price(&self, count: u8, cost: u32, pay: ResourceId) -> Option<u32> {
        let row = self.row(count)?;
        let a = stored(value(&self.artifact_values, pay)?)
            .times(row.artifacts)
            .round(SINGLE_BITS);
        // `a` is above 0 (a value from 1 times a factor from 0.01).
        let quotient = stored(cost).over(a).unwrap_or(X87::ZERO).round(SINGLE_BITS);
        match u32::try_from(half_up(quotient)) {
            Ok(0) | Err(_) => None,
            Ok(price) => Some(price),
        }
    }

    /// The original computer's price in `pay` of an artifact of cost `cost` (in [`Self::cost`]'s
    /// resource) at `count` Marketplaces (TWN-MKT-006, `TWN-QUIRK-38`; `ai_artifact_market_price`
    /// 0x524550, survey `E09-last-rules.md` §4.1): p = trunc(f32(cost) / A) at 53 bits (A the
    /// artifacts' binary32 factor), p in the cost resource, trunc(2p / v(pay)) in another with
    /// the trades' values (`resource_value` 0x5ECD10, not the purchase's table). The same as
    /// [`Self::artifact_price`] or one unit less, never more (61.0 % of the costs 50 to 20 000 by
    /// 50 at the ten counts in the seven resources; 5 × cost − 1 gold at one Marketplace). None
    /// as [`Self::artifact_price`], and for a price of 0 (T-48: the original's computer would
    /// take the artifact for nothing; fixed by construction).
    // rule: TWN-MKT-006
    pub fn computer_artifact_price(&self, count: u8, cost: u32, pay: ResourceId) -> Option<u32> {
        let row = self.row(count)?;
        let wanted = value(&self.values, pay)?;
        // `row.artifacts` is above 0 (`new` refuses a factor of 0).
        let p = stored(cost).over(row.artifacts).map_or(0, X87::trunc);
        let price = if pay == self.cost {
            p
        } else {
            // `wanted` is above 0 (`new` refuses a value of 0).
            p.saturating_mul(2) / u64::from(wanted)
        };
        match u32::try_from(price) {
            Ok(0) | Err(_) => None,
            Ok(price) => Some(price),
        }
    }

    /// `trader`'s price ([`Self::artifact_price`], [`Self::computer_artifact_price`]).
    pub fn trader_artifact_price(
        &self,
        trader: Trader,
        count: u8,
        cost: u32,
        pay: ResourceId,
    ) -> Option<u32> {
        match trader {
            Trader::Human => self.artifact_price(count, cost, pay),
            Trader::Computer => self.computer_artifact_price(count, cost, pay),
        }
    }

    /// What an artifact of cost `cost` (in [`Self::cost`]'s resource) sells for in `take` at
    /// `count` Marketplaces (screen 3, the town's: `market_artifact_sale_rate` 0x5ECDC0; E09
    /// T58b, TWN-MKT-005): a = f32(f32(cost) × A), q = f32(a / f32(v(take))) with v the trades'
    /// value table (the original's `resource_values` 0x68C482, not the purchase's), at least 1,
    /// then round(q) units: an artifact of no cost sells for 1. None for a count outside the
    /// parameters, a resource they do not value, or a price past `u32`.
    // rule: ADV-MKT-002, TWN-MKT-005
    pub fn artifact_sale(&self, count: u8, cost: u32, take: ResourceId) -> Option<u32> {
        let row = self.row(count)?;
        let wanted = stored(value(&self.values, take)?);
        let a = stored(cost).times(row.artifacts).round(SINGLE_BITS);
        // `wanted` is above 0 (`new` refuses a value of 0).
        let quotient = a.over(wanted).unwrap_or(X87::ZERO).round(SINGLE_BITS);
        u32::try_from(half_up(quotient.max(X87::int(1)))).ok()
    }

    /// The row of `count` Marketplaces, from 1.
    fn row(&self, count: u8) -> Option<Row> {
        self.rows.get(usize::from(count).checked_sub(1)?).copied()
    }
}

impl CanonicalHash for MarketParams {
    /// The cost resource (v24, E08 T133b), the two value tables as length and entries, then the
    /// rows as their number and each one's three factors as binary32 bit patterns (E08 T132a2:
    /// in the adventure part's hash, v23).
    fn hash_into(&self, h: &mut StateHasher) {
        self.cost.hash_into(h);
        for table in [&self.values, &self.artifact_values] {
            h.write_len(table.len());
            table.iter().for_each(|&v| h.write_u16(v));
        }
        h.write_len(self.rows.len());
        for row in &self.rows {
            for factor in [row.resources, row.artifacts, row.creatures] {
                h.write_u32(factor.to_f32_bits());
            }
        }
    }
}

/// A resource's value in `table`.
fn value(table: &[u16], resource: ResourceId) -> Option<u32> {
    table.get(resource.index()).map(|&v| u32::from(v))
}

/// The binary32 nearest `hundredths / 100` (one rounding, as the executable's constants).
fn single_ratio(hundredths: u16) -> X87 {
    // The denominator is not 0.
    X87::ratio(u32::from(hundredths), 100, SINGLE_BITS).unwrap_or(X87::ZERO)
}

/// An integer as the original keeps it: `fild`, then a store to binary32.
fn stored(n: u32) -> X87 {
    X87::int(u64::from(n)).round(SINGLE_BITS)
}

/// `trunc(x + 0.5)`, the addition at the FPU's 53 bits (`fadd` of 0.5, then `_ftol`).
fn half_up(x: X87) -> u64 {
    x.plus(HALF).trunc()
}

/// One half, exact.
const HALF: X87 = X87::fixed(1 << (SINGLE_FRAC_BITS - 1));

/// `2^-SCALE`, exact.
const UNSCALE: X87 = X87::fixed(1 << (SINGLE_FRAC_BITS - SCALE));

/// The lot for a given whose value times its factor is `a` (stored), against one wanted of value
/// `wanted`: q = f32(wanted / a), held scaled by `2^SCALE`; none when `a` is 0 (a creature of no
/// gold cost) or the lot passes `u32`.
fn lot(a: X87, wanted: u32) -> Option<Lot> {
    let unit = X87::int(1 << SCALE);
    let scaled = X87::int(u64::from(wanted) << SCALE)
        .over(a)?
        .round(SINGLE_BITS);
    let (give, take) = if scaled >= unit {
        // q itself, exact (a binary32 of at least 1 times a power of two).
        (half_up(scaled.times(UNSCALE)), 1)
    } else {
        // 1 / q at 53 bits: the same quotient as `2^SCALE` over the scaled q, which is above 0
        // (at least 2^-10 for any value, cost and factor the parameters take).
        (1, half_up(unit.over(scaled).unwrap_or(X87::MAX)))
    };
    match (u32::try_from(give), u32::try_from(take)) {
        (Ok(give), Ok(take)) => Some(Lot { give, take }),
        _ => None,
    }
}

/// The original computer's lot for a given of value `given` against one wanted of value `wanted`
/// at the resources' factor `rate` (`market_trade_factor` 0x5ECD20): f = wanted / (given × rate),
/// each operation at 53 bits and f held scaled by `2^SCALE` (the same rounding); f ≥ 1 gives
/// trunc(f + fl64(0.999)) given for one, else one given for trunc(1 / f) at 53 bits. None when the
/// lot passes `u32`.
fn computer_lot(given: u16, wanted: u32, rate: X87) -> Option<Lot> {
    let unit = X87::int(1 << SCALE);
    // `given × rate` is above 0 (`new` refuses a value or a factor of 0), at least 0.01, so the
    // scaled f is at least 2^-10 · 2^SCALE for any value, and the lots below stay in `u32` (at
    // most 6 553 500 given or 42 948 222 wanted for `u16` values and factors).
    let product = X87::int(u64::from(given)).times(rate);
    let scaled = X87::int(u64::from(wanted) << SCALE)
        .over(product)
        .unwrap_or(X87::ZERO);
    let (give, take) = if scaled >= unit {
        // f itself, exact (a value of at least 1 with 53 bits times a power of two).
        let almost = X87::ratio(999, 1000, DOUBLE_BITS).unwrap_or(X87::ZERO);
        (scaled.times(UNSCALE).plus(almost).trunc(), 1)
    } else {
        (1, unit.over(scaled).map_or(u64::MAX, X87::trunc))
    };
    let take = u32::try_from(take).ok();
    u32::try_from(give)
        .ok()
        .zip(take)
        .map(|(give, take)| Lot { give, take })
}

#[cfg(test)]
mod tests;
