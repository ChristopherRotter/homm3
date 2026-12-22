//! A town still's kept live part (E24 M7 T2a, T2b; `docs/epics/E24-design-m7.md` §7.12, §7.15):
//! `clients/map/town/kept/<id>.toml` as `h3map.py town` writes it (numbers and labels only), with
//! what the view and the panel read of it: the town's record, the screen's pieces and list, and
//! the town dialog's items by id ([id, state, frame, label]). [`Still::panel`] gives the panel's
//! facts from it and from its situation's town (its name, its build of the day, the screen
//! player's towns); [`Still::differences`] compares the panel drawn with the original's items.
//! *Provisional* (the agent's): the stills' facts are the original's numbers until T3 takes them
//! from the engine's view (the growths, the income, the Portal's creature, the other towns'
//! pictures among them).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::ui::{Dialog, Item, Shown};
use serde::Deserialize;

use h3_game::GameRuleset;

use super::Buildings;
use super::dwelling::TownCreatures;
use super::growth::{self, Growth};
use super::panel::{CELLS, Facts, LIST_SLOTS, Level, List, id};
use super::quick::QuickView;
use super::shown::TownShown;
use crate::garrison::{self, Picture};
use crate::live::{Date, KingdomTown, Stack, TownName, TownStatus};
use crate::situation::TownSpec;
use crate::tables::ViewArt;

/// The screen player of every still: Red (the set's towns are Red's).
const RED: u8 = 0;
/// The Dungeon, whose Portal of Summoning fills a cell.
const DUNGEON: u8 = 5;
/// The Portal of Summoning.
const PORTAL: u8 = 22;
/// The Fort: ever built, a town's picture is a fort's (a Citadel and a Castle keep its bit).
const FORT: u8 = 7;
/// The first level's dwelling; the others follow.
const DWELLING: u8 = 30;
/// The creature levels.
const LEVELS: u8 = 7;
/// The Resource Silo.
const SILO: u8 = 15;

/// A kept item: its id, its state (+0x16), a DEF item's frame (−1 another's) and its text's label.
pub type KeptItem = (u16, u16, i32, String);

/// A town still's kept live part (the fields the view and the panel read).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Still {
    /// The still's moment, ms after the opening's click.
    pub at: u32,
    /// The town's index in the game (the map's order), none in a part kept without it (E24 M7
    /// T6e4: a Castle Gate's jump leaves the list's place).
    #[serde(default)]
    pub town: Option<usize>,
    /// The town's owner (−1 none).
    pub owner: i32,
    /// The town's faction.
    pub faction: u8,
    /// The buildings standing (+0x150) once the screen was open.
    pub standing: Vec<u8>,
    /// The buildings ever built (+0x158).
    pub every_built: Vec<u8>,
    /// The garrison's slots, [creature, count].
    pub garrison: Vec<[i32; 2]>,
    /// The garrison hero (−1 none).
    pub garrison_hero: i32,
    /// Its army's slots.
    pub garrison_hero_army: Vec<[i32; 2]>,
    /// The visitor (−1 none).
    pub visitor: i32,
    /// Its army's slots.
    pub visitor_army: Vec<[i32; 2]>,
    /// The Portal of Summoning's creature (+0x3C, −1 none) and its count.
    pub portal: [i32; 2],
    /// The pieces before the still's step: [building, shown, frames, counter, x, y].
    pub pieces: Vec<[i64; 6]>,
    /// Their counters after it.
    pub stepped: Vec<u32>,
    /// The town list's top (the dialog's +0x4C).
    pub top: usize,
    /// The shown town's place in it (−1 none).
    pub place: i32,
    /// The cells' creatures (−1 none).
    pub cells: Vec<i32>,
    /// The owner's dwellings by creature index (+0x118: what each index grows more; E24 M7
    /// T2c2a's growth box), none in a part kept before it.
    #[serde(default)]
    pub dwellings: Vec<i32>,
    /// The creatures available by index (+0x16: a dwelling's popup's count; E24 M7 T2c2b), none
    /// in a part kept before it.
    #[serde(default)]
    pub recruits: Vec<i32>,
    /// The Mystic Pond's draw of the week ([amount, resource], +0x34 and +0x38: its description
    /// box's last line; E24 M7 T2c2b), nothing in a part kept before it.
    #[serde(default)]
    pub pond: [i32; 2],
    /// The town dialog's items from 0x64 by id.
    pub items: Vec<KeptItem>,
    /// The mouse's point (the cursor's, the map's arrow at every still: the sequences' timelines
    /// read its type 1, frame 0 there).
    pub pointer: [i32; 2],
}

/// A state's bit: shown.
const SHOWN: u16 = 0x4;
/// A state's bit: disabled.
const DISABLED: u16 = 0x8;

/// The panel's facts a still gives, owned ([`PanelFacts::facts`] lends them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelFacts {
    pub(crate) name: String,
    /// The screen player (E24 M7 T3a: play's; every still's Red).
    pub(crate) viewer: u8,
    pub(crate) status: String,
    pub(crate) picture: u32,
    pub(crate) hall: u32,
    pub(crate) fort: u32,
    pub(crate) income: i32,
    pub(crate) levels: Vec<Option<Level>>,
    pub(crate) portal: Option<u32>,
    pub(crate) frames: Vec<u32>,
    pub(crate) top: usize,
    pub(crate) place: Option<usize>,
    pub(crate) garrison: (Picture, Option<Vec<[i32; 2]>>),
    pub(crate) visitor: (Picture, Option<Vec<[i32; 2]>>),
}

impl PanelFacts {
    /// The facts lent.
    #[must_use]
    pub fn facts(&self) -> Facts<'_> {
        Facts {
            name: &self.name,
            status: &self.status,
            viewer: self.viewer,
            picture: self.picture,
            hall: self.hall,
            fort: self.fort,
            income: self.income,
            levels: &self.levels,
            portal: self.portal,
            list: List {
                frames: &self.frames,
                top: self.top,
                place: self.place,
            },
            garrison: garrison::Facts {
                picture: &self.garrison.0,
                army: self.garrison.1.as_deref(),
            },
            visitor: garrison::Facts {
                picture: &self.visitor.0,
                army: self.visitor.1.as_deref(),
            },
        }
    }
}

impl Still {
    /// Each cell's growth box (E24 M7 T2c2a, [`growth`]), in the panel's cells' order (a level
    /// with its dwelling ever built in the next free cell, then the Portal of Summoning's creature
    /// with "+0"), none for a hidden cell: the creature and the week's total the kept cell's and
    /// growth text's, the parts from the engine's `rules` with the town's buildings, an owned town's
    /// dwellings the kept `dwellings` at the creature's index. Its order and the levels' as
    /// [`Still::panel`]'s.
    #[must_use]
    pub fn growths(&self, rules: &GameRuleset) -> Vec<Option<Growth>> {
        let town = self.buildings();
        let mut cells = Vec::new();
        let mut kept_cells = self.cells.iter();
        for level in 0..LEVELS {
            if !self.every_built.contains(&(DWELLING + level)) {
                continue;
            }
            let cell = u16::try_from(cells.len()).unwrap_or(u16::MAX);
            let creature = kept_cells.next().and_then(|&c| u32::try_from(c).ok());
            let total = self.number(id::GROWTHS + cell);
            let upgraded = self.every_built.contains(&(DWELLING + LEVELS + level));
            let index = usize::from(level + if upgraded { LEVELS } else { 0 });
            let external = self.dwellings.get(index).copied().unwrap_or(0);
            cells.push(creature.zip(total).and_then(|(creature, total)| {
                growth::of(
                    rules,
                    (self.faction, level, upgraded),
                    town,
                    (creature, total, if self.owner >= 0 { external } else { 0 }),
                )
            }));
        }
        let portal = (self.faction == DUNGEON && self.standing.contains(&PORTAL))
            .then(|| u32::try_from(self.portal[0]).ok())
            .flatten();
        if let Some(creature) = portal {
            cells.push(Some(Growth {
                creature,
                level: LEVELS,
                total: 0,
                base: 0,
                castle: None,
                statue: 0,
                legion: 0,
                horde: None,
                external: 0,
                grail: false,
            }));
        }
        cells.resize(usize::from(CELLS), None);
        cells
    }

    /// The town as the screen shows it (E24 M7 T3a, [`TownShown`]): its `panel` ([`Self::panel`]),
    /// its `growths` ([`Self::growths`]) and `quick` view ([`Self::quick_view`]), the faction's
    /// `creatures`, the garrison hero's and the visitor's `names`; the upper bar the garrison
    /// hero's army, else the garrison.
    #[must_use]
    pub fn shown(
        &self,
        panel: PanelFacts,
        (growths, quick): (Vec<Option<Growth>>, QuickView),
        creatures: TownCreatures,
        [garrison_hero, visitor]: [Option<String>; 2],
    ) -> TownShown {
        let upper = if self.garrison_hero >= 0 {
            self.garrison_hero_army.clone()
        } else {
            self.garrison.clone()
        };
        TownShown {
            faction: self.faction,
            standing: self.standing.clone(),
            every_built: self.every_built.clone(),
            place: usize::try_from(self.place).ok(),
            top: self.top,
            pond: self.pond,
            recruits: self.recruits.clone(),
            cells: self.cells.iter().map(|&c| u32::try_from(c).ok()).collect(),
            upper,
            lower: (self.visitor >= 0).then(|| self.visitor_army.clone()),
            garrison_hero,
            visitor,
            growths,
            creatures,
            quick,
            panel,
            ally: false,
            visitor_ally: false,
        }
    }

    /// The kept part in `text`.
    ///
    /// # Errors
    /// The text is no kept part.
    pub fn parse(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| format!("{e}"))
    }

    /// The town's buildings.
    #[must_use]
    pub fn buildings(&self) -> Buildings<'_> {
        Buildings {
            standing: &self.standing,
            every_built: &self.every_built,
        }
    }

    /// The kept item `id`.
    #[must_use]
    pub fn item(&self, id: u16) -> Option<&KeptItem> {
        self.items.iter().find(|i| i.0 == id)
    }

    /// The number item `id`'s label shows (a sign and digits), if it shows one.
    #[must_use]
    pub fn number(&self, id: u16) -> Option<i32> {
        self.item(id).and_then(|i| i.3.parse().ok())
    }

    /// The resource bar's amounts (its items 1001 to 1007), if each shows a number.
    #[must_use]
    pub fn resources(&self) -> Option<[i32; 7]> {
        let mut amounts = [0; 7];
        for (amount, id) in amounts.iter_mut().zip(1001..) {
            *amount = self.number(id)?;
        }
        Some(amounts)
    }

    /// The resource bar's date (its item 1008: "<month's word>: m, <week's>: w, <day's>: d").
    #[must_use]
    pub fn date(&self) -> Option<Date> {
        let label = &self.item(1008)?.3;
        let numbers: Vec<u16> = label
            .split(", ")
            .map(|part| part.rsplit(": ").next().and_then(|n| n.parse().ok()))
            .collect::<Option<_>>()?;
        match numbers[..] {
            [month, week, day] => Some(Date { month, week, day }),
            _ => None,
        }
    }

    /// The panel's facts: the name and the build of the day from `town` (the still's town in its
    /// situation), `towns` the screen player's towns in its situation, the pictures, frames and
    /// portraits from `art`; the growths, the income and the status bar's text the kept items',
    /// the other towns' pictures the kept list's slots' where the list shows them, else their
    /// situation's (E24 M7 T2c2a: a list scrolled; `town_list_frame` with 1 by their faction, a
    /// fort among their buildings and their build of the day).
    ///
    /// # Errors
    /// The situation's town is unnamed, a level's growth or the income is not a kept number, a
    /// hero's portrait is past the tables', a cell's creature is below 0.
    pub fn panel(
        &self,
        town: &TownSpec,
        towns: &[&TownSpec],
        art: &ViewArt,
    ) -> Result<PanelFacts, String> {
        let name = town
            .name
            .clone()
            .ok_or("the still's town has no name of its own")?;
        let has = |set: &[u8], b: u8| set.contains(&b);
        let picture = art
            .lists
            .towns
            .frame(KingdomTown {
                faction: self.faction,
                fort: has(&self.every_built, FORT),
                built: town.built,
            })
            .saturating_sub(art.status.town_list);
        let mask = self
            .standing
            .iter()
            .filter(|&&b| b < 64)
            .fold(0u64, |m, &b| m | 1 << b);
        let mut kept_cells = self.cells.iter();
        let mut levels = Vec::new();
        let mut cell = 0;
        for level in 0..LEVELS {
            if !has(&self.every_built, DWELLING + level) {
                levels.push(None);
                continue;
            }
            let creature = kept_cells.next().copied().unwrap_or(-1);
            let creature =
                u32::try_from(creature).map_err(|_| format!("cell {cell}: no creature"))?;
            let growth = self
                .number(id::GROWTHS + cell)
                .ok_or_else(|| format!("cell {cell}: no growth kept"))?;
            levels.push(Some(Level { creature, growth }));
            cell += 1;
        }
        let portal = (self.faction == DUNGEON && has(&self.standing, PORTAL))
            .then(|| u32::try_from(self.portal[0]).ok())
            .flatten();
        let income = self.number(id::INCOME).ok_or("no income kept")?;
        let status = self
            .item(id::STATUS)
            .map(|i| i.3.clone())
            .unwrap_or_default();
        let shown: Vec<u32> = (0..LIST_SLOTS)
            .map(|n| {
                self.item(id::SLOTS + n)
                    .and_then(|i| u32::try_from(i.2).ok())
                    .unwrap_or(0)
            })
            .collect();
        let frames = towns
            .iter()
            .enumerate()
            .map(|(n, spec)| {
                n.checked_sub(self.top)
                    .and_then(|slot| shown.get(slot))
                    .copied()
                    .unwrap_or_else(|| {
                        art.lists.towns.frame(KingdomTown {
                            faction: u8::try_from(spec.faction).unwrap_or(u8::MAX),
                            fort: spec.has_fort(),
                            built: spec.built,
                        })
                    })
            })
            .collect();
        let portrait = |hero: usize| -> Result<Picture, String> {
            art.status
                .portraits
                .get(hero)
                .map(|p| Picture::Portrait(p.clone()))
                .ok_or_else(|| format!("hero {hero}'s portrait is past the tables'"))
        };
        let garrison = match usize::try_from(self.garrison_hero) {
            Ok(hero) => (portrait(hero)?, Some(self.garrison_hero_army.clone())),
            Err(_) => {
                let picture = u8::try_from(self.owner).map_or(Picture::None, Picture::Crest);
                (picture, Some(self.garrison.clone()))
            }
        };
        let visitor = match usize::try_from(self.visitor) {
            Ok(hero) => (portrait(hero)?, Some(self.visitor_army.clone())),
            Err(_) => (Picture::None, None),
        };
        Ok(PanelFacts {
            name,
            viewer: RED,
            status,
            picture,
            hall: art.status.hall(mask),
            fort: art.status.fort(mask),
            income,
            levels,
            portal,
            frames,
            top: self.top,
            place: usize::try_from(self.place).ok(),
            garrison,
            visitor,
        })
    }

    /// The quick view of the still's town (E24 M7 T2c2b, [`super::quick`]) with its panel's
    /// `facts` (its name, picture and income): its buildings standing, its garrison hero's mark and
    /// the army the bars' upper one shows (the garrison hero's, else the town's own), the silo's
    /// resources `silo` when a Resource Silo was ever built (`town_quick_view_create`'s test of
    /// +0x158), the background in the owner's colours (a neutral town's the screen player's).
    #[must_use]
    pub fn quick_view(&self, facts: &PanelFacts, silo: Vec<u8>) -> QuickView {
        let buildings = self
            .standing
            .iter()
            .filter(|&&b| b < 64)
            .fold(0u64, |m, &b| m | 1 << b);
        let slots = if self.garrison_hero >= 0 {
            &self.garrison_hero_army
        } else {
            &self.garrison
        };
        let mut army = [None; 7];
        for (place, &[creature, count]) in army.iter_mut().zip(slots) {
            *place = u16::try_from(creature)
                .ok()
                .map(|creature| Stack { creature, count });
        }
        QuickView {
            status: TownStatus {
                name: TownName::Own(facts.name.clone()),
                buildings,
                garrison: self.garrison_hero >= 0,
                army,
                silo: if self.every_built.contains(&SILO) {
                    silo
                } else {
                    Vec::new()
                },
                income: facts.income,
            },
            picture: facts.picture,
            owner: u8::try_from(self.owner).unwrap_or(RED),
        }
    }

    /// Where the panel drawn (`dialog` as `shown`) differs from the original's items: each kept
    /// item of the dialog's ids shown or not (state 0x4) and disabled or not (0x8) as ours, a DEF
    /// item's frame as ours, a text's as ours where the label is the text itself (not one of a
    /// text table's or the map's, `[…]`). Empty when they agree.
    #[must_use]
    pub fn differences(&self, dialog: &Dialog, shown: &Shown) -> Vec<String> {
        let mut out = Vec::new();
        for item in &dialog.items {
            let id = item.id();
            let Some((_, state, frame, label)) = self.item(id) else {
                continue;
            };
            let ours = shown.state(id);
            if (state & SHOWN != 0) == ours.hidden {
                out.push(format!("{id}: shown {} (kept state {state})", !ours.hidden));
            }
            if (state & DISABLED != 0) != ours.disabled {
                out.push(format!(
                    "{id}: disabled {} (kept state {state})",
                    ours.disabled
                ));
            }
            if let Item::Def(def) = item {
                let ours = shown.frames.get(&id).copied().unwrap_or(def.frame);
                if i64::from(ours) != i64::from(*frame) {
                    out.push(format!("{id}: frame {ours} (kept {frame})"));
                }
            }
            let text = matches!(item, Item::Label(_) | Item::Text(_));
            if text && !label.starts_with('[') && !ours.hidden {
                let ours = shown.texts.get(&id).map_or("", String::as_str);
                if ours != label {
                    out.push(format!("{id}: text {ours:?} (kept {label:?})"));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
