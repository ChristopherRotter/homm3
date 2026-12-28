//! A dwelling's popup on the town screen (E24 M7 T2c2b; `docs/epics/E24-design-m7.md` §7.18): the
//! held popup a right press on a dwelling or a horde shows (`dwelling_popup_town` 0x551750: the
//! town's creature at the faction's index and its available count, then the popup 0x551780, held
//! by `popup_run_held` 0x602A40), and the town's creatures it and the hover's "Recruit %s" name
//! (MCL-STUB-200 lifted). [`TownCreatures`] holds a faction's fourteen creatures and its hordes'
//! hire levels from the engine's ruleset, [`DwellingArt`] the popup's assets (the layout's
//! `[dwelling]`), [`popup`] its dialog: `crtoinfo.pcx` in the viewing player's colours, the
//! creature's plural, its town's background and the creature standing, "Available: n", "Cost Per
//! Troop" and its gold, and its first other resource beside it. *Provisional* (M7's review list):
//! the facts' source is the engine's ruleset and the kept counts until T3 takes the engine's view.

use alloc::string::String;
use alloc::vec::Vec;

use h3_content::{CreatureTypeId, ResourceId};
use h3_game::GameRuleset;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Def, Dialog, Item, Label, Picture, Shown, State};
use h3_view::tables::Tables;
use serde::Deserialize;

use super::growth::FACTION_KEYS;

/// The string catalogue's keys the popup shows texts by (`clients/text/keys.toml`; the creature's
/// plural is the `creature` family's).
pub const KEYS: [&str; 4] = [
    "map.town.available",
    "map.town.available-word",
    "map.town.cost-label",
    "map.town.cost",
];

/// A faction's creatures by index (`town_creatures` 0x6747B4: the seven levels, then their
/// upgrades).
pub const INDEXES: usize = 14;
/// The creature levels.
const LEVELS: u8 = 7;
/// The first dwelling.
const DWELLING: u8 = 30;

/// The resources in the original's order (`resource_names`: wood, mercury, ore, sulfur, crystal,
/// gems, gold), by the engine's keys.
pub(crate) const RESOURCE_KEYS: [&str; 7] = [
    "base:wood",
    "base:mercury",
    "base:ore",
    "base:sulfur",
    "base:crystal",
    "base:gems",
    "base:gold",
];
/// Gold's place among them.
const GOLD: usize = 6;

/// The popup's place on the screen and its size (`dialog_base_create` at 0x55183A: (356, 16),
/// 160 × 320, the flags 0x12: a shadow).
pub const PLACE: [i32; 2] = [356, 16];
/// Its size.
const SIZE: [i32; 2] = [160, 320];

/// The popup's items' ids (the original's, 0x551780).
pub mod id {
    /// The background (`crtoinfo.pcx`).
    pub const BACKGROUND: u16 = 0;
    /// The cost's label (GENRLTXT 347).
    pub const COST_LABEL: u16 = 500;
    /// The gold's picture (`resource.def` frame 6).
    pub const GOLD: u16 = 504;
    /// The other resource's picture.
    pub const RESOURCE: u16 = 508;
    /// The gold's cost.
    pub const GOLD_COST: u16 = 512;
    /// The other resource's cost.
    pub const RESOURCE_COST: u16 = 516;
    /// The available count ("%s %d", GENRLTXT 218).
    pub const AVAILABLE: u16 = 521;
    /// The creature (its DEF standing).
    pub const CREATURE: u16 = 534;
    /// The creature's town's background.
    pub const TOWN: u16 = 542;
    /// The creature's plural.
    pub const NAME: u16 = 546;
}

/// The popup's assets (the layout's `[dwelling]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DwellingArt {
    /// Its background (`crtoinfo.pcx`, 161 × 324), in the viewing player's colours.
    pub picture: String,
    /// The creatures' backgrounds by town: none's first, then the factions' (creature_backgrounds
    /// 0x68290C).
    pub towns: Vec<String>,
    /// The texts' font.
    pub font: String,
    /// Its palette.
    pub font_palette: String,
    /// The costs' resources' DEF (`resource.def`).
    pub resources: String,
}

/// A creature of a town: the original's number, its battle DEF, its town (none a neutral's) and its
/// cost by the original's resources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Creature {
    /// The original's number.
    pub number: u16,
    /// Its battle DEF.
    pub def: String,
    /// Its town's faction, none for a neutral creature.
    pub town: Option<u8>,
    /// Its cost per troop, by the original's resources (gold the last).
    pub cost: [u32; 7],
}

/// A faction's town creatures from the engine's ruleset (`town_creatures` 0x6747B4 at faction ×
/// 14) and its hordes' hire levels (`horde1_hire_levels` 0x68A364, `horde2_hire_levels`
/// 0x68A378: the building and the index it grows at); since E24 M7 T8 (R2-4) the buildings a
/// click opens a town-only window of, by the record's roles (`town_screen_proc`'s cases by the
/// original's ids, 0x5D3935, 0x5D3BB0).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TownCreatures {
    /// The creatures by index (0 to 6 the levels, 7 to 13 their upgrades), none a level the
    /// ruleset lacks.
    pub creatures: Vec<Option<Creature>>,
    /// The hordes: (building, index).
    pub hordes: Vec<(u8, u8)>,
    /// The buildings that sell a war machine (the record's `war_machine`: the Blacksmith, a
    /// Stronghold's Ballista Yard), by original id in the record's order.
    pub smiths: Vec<u8>,
    /// The Skeleton Transformer (the record's `transformer` role), by original id.
    pub transformer: Option<u8>,
}

/// The creature `handle` of `rules`, numbered and drawn by the battle's asset tables `tables` (its
/// original number and DEF by its key); none for a creature either lacks.
fn creature(rules: &GameRuleset, tables: &Tables, handle: CreatureTypeId) -> Option<Creature> {
    let core = rules.core();
    let key_of = |r: ResourceId| {
        core.resources()
            .get(r.index())
            .map_or("", |i| i.key.as_str())
    };
    let entry = (core.creature_key(handle)).and_then(|key| tables.creatures.get(key.as_str()))?;
    let info = core.creature(handle)?;
    let cost = RESOURCE_KEYS.map(|k| {
        info.cost
            .iter()
            .find(|&&(r, _)| key_of(r) == k)
            .map_or(0, |&(_, amount)| amount)
    });
    Some(Creature {
        number: entry.original,
        def: entry.def.clone(),
        town: info.faction.and_then(|f| u8::try_from(f.index()).ok()),
        cost,
    })
}

/// The creature of the original's number `number` (E24 L10: the Kingdom Overview's popup's, whose
/// rows hold the numbers), as [`TownCreatures::of`] gives a town's; none for no creature's number.
#[must_use]
pub fn numbered(rules: &GameRuleset, tables: &Tables, number: u16) -> Option<Creature> {
    let of = |key: &str| tables.creatures.get(key).is_some_and(|e| e.original == number);
    let core = rules.core();
    let handle = (0..core.creatures().len())
        .filter_map(|k| u16::try_from(k).ok().map(CreatureTypeId::from_raw))
        .find(|&handle| core.creature_key(handle).is_some_and(|key| of(key.as_str())))?;
    creature(rules, tables, handle)
}

impl TownCreatures {
    /// The town creatures of the faction `faction` (the original's code) in `rules`, numbered and
    /// drawn by the battle's asset tables `tables` (a creature's original number and DEF by its
    /// key, as the creature dialog's); none for a faction the rules lack.
    #[must_use]
    pub fn of(rules: &GameRuleset, tables: &Tables, faction: u8) -> Option<Self> {
        let core = rules.core();
        let record = FACTION_KEYS
            .get(usize::from(faction))
            .and_then(|key| core.faction_by_key(key))
            .and_then(|f| rules.towns().town(f))?;
        let creature = |handle: CreatureTypeId| creature(rules, tables, handle);
        let mut creatures = Vec::with_capacity(INDEXES);
        for upgraded in [false, true] {
            for level in 0..usize::from(LEVELS) {
                let handle = record
                    .creatures
                    .get(level)
                    .and_then(|at| at.step(u8::from(upgraded)));
                creatures.push(handle.and_then(creature));
            }
        }
        let hordes = record
            .buildings
            .iter()
            .filter_map(|b| {
                let horde = b.roles.horde?;
                let index = horde.line.saturating_sub(1) + if horde.step != 0 { LEVELS } else { 0 };
                b.original_id.map(|id| (id, index))
            })
            .collect();
        let smiths = (record.buildings.iter())
            .filter(|b| b.war_machine.is_some())
            .filter_map(|b| b.original_id)
            .collect();
        let transformer = (record.buildings.iter())
            .find(|b| b.roles.transformer)
            .and_then(|b| b.original_id);
        Some(Self {
            creatures,
            hordes,
            smiths,
            transformer,
        })
    }

    /// The creature at `index`.
    #[must_use]
    pub fn at(&self, index: u8) -> Option<&Creature> {
        self.creatures.get(usize::from(index))?.as_ref()
    }

    /// The creature a dwelling (30 to 43) or a horde grows (the hover's "Recruit %s", the popup's),
    /// none for another building.
    #[must_use]
    pub fn of_building(&self, building: u8) -> Option<&Creature> {
        let index = match building {
            DWELLING.. => building - DWELLING,
            _ => self.hordes.iter().find(|&&(b, _)| b == building)?.1,
        };
        self.at(index)
    }
}

/// The popup of `creature` with `available` to recruit, in the colours of `player`
/// (0x551780): its background (161 × 324 at its corner), the plural at (0, 20) in a 161 × 20
/// box, its town's background and the creature standing (group 2, frame 0, the flags 0x12) at
/// (30, 44) in 100 × 130, "Available: n" at (30, 182), "Cost Per Troop" at (32, 218); the gold's
/// picture and cost at x 64 alone or 40 beside the creature's first other resource (wood to gems
/// in order, the first not 0), whose picture and cost stand at x 90 (y 238 and 273), else both
/// hidden. Its texts in colour 1, centred (5), the costs' (1) on their line.
#[must_use]
pub fn popup(
    art: &DwellingArt,
    creature: &Creature,
    available: i32,
    player: u8,
    texts: &Catalogue,
) -> (Dialog, Shown) {
    let other = creature.cost[..GOLD].iter().position(|&n| n != 0);
    let gold_x = if other.is_some() { 40 } else { 64 };
    let label = |id: u16, at: [i32; 2], size: [i32; 2], align: u32| {
        Item::Label(Label {
            id,
            at,
            size,
            font: art.font.clone(),
            font_palette: art.font_palette.clone(),
            colour: 1,
            align,
            hint: None,
            repeat: None,
        })
    };
    let def = |id: u16, def: &str, at: [i32; 2], size: [i32; 2], frame: u32| {
        Item::Def(Def {
            id,
            def: Some(String::from(def)),
            at,
            size,
            frame,
            mirrored: false,
            group: 0,
            creature: false,
            frames_of: None,
            repeat: None,
        })
    };
    let picture = |id: u16, picture: &str, at: [i32; 2], size: [i32; 2]| {
        Item::Picture(Picture {
            id,
            picture: String::from(picture),
            at,
            size: Some(size),
            hint: None,
        })
    };
    let town = creature.town.map_or(0, |t| usize::from(t) + 1);
    let background = art.towns.get(town).map_or("", String::as_str);
    let resource_frame = other.and_then(|r| u32::try_from(r).ok()).unwrap_or(6);
    let items = alloc::vec![
        picture(id::BACKGROUND, &art.picture, [0, 0], [161, 324]),
        label(id::NAME, [0, 20], [161, 20], 5),
        picture(id::TOWN, background, [30, 44], [100, 130]),
        Item::Def(Def {
            id: id::CREATURE,
            def: Some(creature.def.clone()),
            at: [30, 44],
            size: [100, 130],
            frame: 0,
            mirrored: false,
            group: 2,
            creature: true,
            frames_of: None,
            repeat: None,
        }),
        label(id::AVAILABLE, [30, 182], [100, 17], 5),
        label(id::COST_LABEL, [32, 218], [96, 19], 5),
        def(id::GOLD, &art.resources, [gold_x, 238], [32, 32], 6),
        def(
            id::RESOURCE,
            &art.resources,
            [90, 238],
            [32, 32],
            resource_frame
        ),
        label(id::GOLD_COST, [gold_x, 273], [32, 17], 1),
        label(id::RESOURCE_COST, [90, 273], [32, 17], 1),
    ];
    let mut shown = Shown::default();
    shown.players.insert(id::BACKGROUND, player);
    shown
        .texts
        .insert(id::NAME, crate::creature::plural(texts, creature.number));
    let word = texts.text(KEYS[1], &Args::new());
    shown.texts.insert(
        id::AVAILABLE,
        texts.text(
            KEYS[0],
            &Args::new()
                .text("word", &word)
                .number("count", i64::from(available)),
        ),
    );
    shown
        .texts
        .insert(id::COST_LABEL, texts.text(KEYS[2], &Args::new()));
    let cost = |n: u32| texts.text(KEYS[3], &Args::new().number("cost", i64::from(n)));
    shown.texts.insert(id::GOLD_COST, cost(creature.cost[GOLD]));
    match other {
        Some(r) => {
            shown
                .texts
                .insert(id::RESOURCE_COST, cost(creature.cost[r]));
        }
        None => {
            let hidden = State {
                hidden: true,
                ..State::default()
            };
            shown.states.insert(id::RESOURCE, hidden);
            shown.states.insert(id::RESOURCE_COST, hidden);
        }
    }
    let dialog = Dialog {
        place: PLACE,
        shadow: Some(SIZE),
        items,
    };
    (dialog, shown)
}

#[cfg(test)]
mod tests;
