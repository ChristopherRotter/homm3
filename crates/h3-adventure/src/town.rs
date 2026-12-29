//! The town on the adventure map (E09 T8a2; the town epic's design note §9 and §11; survey
//! `E09-towns.md` §7, §8): the step onto a town's entrance by its owner's team and the town's
//! garrison (TWN-VIS-001), the visitor, the hero standing on the entrance (TWN-VIS-002), and the
//! capture of an undefended town with its reveal (TWN-CAP-001). The siege's end (E09 T8b1): its
//! garrison's survivors and the capture after an attacker's win (TWN-CAP-003). The siege's start
//! (E09 T8b2a): a town its garrison alone defends is visited from the tile before, the siege
//! against the garrison (TWN-SIE-001). Since E09 T8b2b a town a visitor of another team defends,
//! the step onto the town or onto that visitor the same siege, against the visitor (TWN-SIE-001,
//! TWN-VIS-002), with the garrison merged into its army first (TWN-SIE-002, [`merge`]). Since
//! E09 T38a1 a hired hero's placement on its town's entrance (TWN-TAV-003, `hire`); since E09 T59a
//! a boat built at its Shipyard on its spot (TWN-SHY-001, `boat`); since E09 T59b2 a stack of the
//! town's armies transformed at its Skeleton Transformer (TWN-TRF-001, `transform`); since E09
//! T67a the town's Stables and its once-per-hero mark at the visit of its buildings (TWN-STB-001,
//! TWN-ONC-001, `visit`). Since E09 T67b a hero of another team on the entrance of a town a player
//! owns is not its visitor (T-29, `TWN-QUIRK-25`; [`AdventureState::visits_town`]). Since E09 T68c the
//! towns' sea points the game sets, read with the map's Lighthouses (TWN-LHT-001, `sea`). Since E09
//! T79a the Castle Gate's move of the visitor to another town's entrance (TWN-CGT-001, `gate`).
//! Since E09 T80b the Grail's place, drawn at the new game, and its presence (TWN-GRL-001,
//! `grail`). Since E09 T82 the dig, its Hole and the Grail's find (TWN-DIG-001, `dig`). Since E09
//! T87 the siege's merged visitor army read ([`AdventureState::merged_visitor`], TWN-SIE-002).

use alloc::vec::Vec;

mod boat;
mod cover;
mod dig;
mod gate;
mod grail;
mod hire;
mod list;
mod merchants;
mod reveal;
mod rows;
mod sea;
mod transform;
mod visit;

#[cfg(test)]
mod tests;

pub use hire::TavernVisit;
pub(crate) use merchants::Merchants;
pub(crate) use rows::TownHeroes;
pub use rows::{TownHeroError, TownHeroMove};
pub(crate) use sea::TownSea;

use h3_content::{Formation, Ruleset};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};

use crate::army::{ArmyRef, ArmySlot};
use crate::command::{
    AdventureEvent, AdventureEventKind, AdventureOutcome, BattleStart, Defender, Sink, Viewers,
};
use crate::fog;
use crate::persistent::BitGrid;
use crate::ruleset::{AdventureRuleset, Visit};
use crate::setup::{Holds, Pos};
use crate::state::{AdventureState, HeroOnMap, Room, StaticMap, join_at, room};

/// What a town reveals to its owner (TWN-CAP-001; the town epic's design note §11): at the start
/// of the game for each owned town ([`AdventureState::start_game`]) and at its capture
/// ([`AdventureState::capture_town`]); the town context's `h3_towns::reveal`, which the game
/// passes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TownReveal {
    /// The tiles within this radius of its entrance on its level (ADV-FOG-002's disc).
    Radius(u8),
    /// Every tile of every level of the map (a Tower with its Grail, the original's
    /// `town_change_owner` 0x4C61E0; survey `E09-towns.md` §8.3 step 8).
    All,
}

impl TownReveal {
    /// Explores in `grid` what this reveal shows around `entrance`, a tile of `map`.
    pub(crate) fn reveal(self, grid: &mut BitGrid, map: &StaticMap, entrance: Pos) {
        match self {
            Self::Radius(radius) => fog::reveal(grid, entrance, radius),
            Self::All => {
                for level in 0..map.levels() {
                    for y in 0..map.height() {
                        grid.set_run(Pos::new(0, y, level), map.width(), true);
                    }
                }
            }
        }
    }
}

impl StaticMap {
    /// The town whose entrance is `pos` (E09 T8a2, the original's `town_at_entrance` 0x4BB870: the
    /// town whose gate is the tile), if one's is: the first tile it is visited from
    /// ([`crate::MapObject::entrance`]).
    pub fn town_at(&self, pos: Pos) -> Option<TownId> {
        self.visited_from(pos).iter().find_map(|&index| {
            self.town_id(index)
                .filter(|_| self.objects()[index].entrance(self) == Some(pos))
        })
    }

    /// The formation the map gives `town` ([`Holds::Town`]: its byte, kept for the map's writer
    /// and the static map's hash); none for a `TownId` the map does not have. No rule reads it: a
    /// garrison without a hero stands loose (TWN-SIE-001, the original's 0x463671), a hero in the
    /// town in its own formation.
    pub fn town_formation(&self, town: TownId) -> Option<Formation> {
        self.town_object(town)
            .and_then(|index| holds_formation(&self.objects()[index].holds))
    }
}

/// The formation `holds` names: a town's ([`Holds::Town`], which every town holds: the setup
/// refuses another); none for every other holding.
pub(crate) const fn holds_formation(holds: &Holds) -> Option<Formation> {
    match holds {
        Holds::Town { formation } => Some(*formation),
        _ => None,
    }
}

impl AdventureState {
    /// The armies in the upper bars of `player`'s towns (TWN-ROW-005, GAM-RES-005; E09 T28b1, the
    /// town epic's design note §53; survey `E08-economy.md` §8.1 point 3, `player_daily_income`
    /// 0x4B8C32): of each town it owns, in `TownId` order, its garrison hero's army if one stands
    /// there, else the town's garrison (empty while a garrison hero stands, TWN-ROW-002). The
    /// week's resources read them beside its heroes' armies ([`Self::income`]); since E09 T39b1
    /// public, the Thieves' Guild's army row and best creature read them too (TWN-TAV-008, -009).
    pub fn upper_bars(&self, player: PlayerId) -> impl Iterator<Item = &[ArmyStack]> {
        (0..=u16::MAX)
            .map(TownId::new)
            .zip(self.map().towns())
            .filter(move |&(_, &index)| self.owner(index) == Some(player))
            .map(move |(town, &index)| match self.town_hero(town) {
                Some(hero) => &hero.army[..],
                None => self.town_garrison(index).unwrap_or_default(),
            })
    }

    /// The army in `town`'s upper bar (TWN-ROW-001; E09 T28b2, the town epic's design note §54;
    /// survey `E09-towns.md` §12.3, the original's `town_garrison_army` 0x5C1460): its garrison
    /// hero's army if one stands there, else the town's garrison; what a viewer sees as the town's
    /// garrison (TWN-VEW-002, -003). Empty for a `TownId` the map does not have.
    pub fn upper_bar(&self, town: TownId) -> &[ArmyStack] {
        match self.town_hero(town) {
            Some(hero) => &hero.army,
            None => (self.map().town_object(town))
                .and_then(|index| self.town_garrison(index))
                .unwrap_or_default(),
        }
    }

    /// The town's visitor (TWN-VIS-002; the town epic's design note §9, survey `E09-towns.md` §7.3:
    /// the original's town +0x10, which `hero_show` and `hero_hide` keep): the hero standing on
    /// its entrance, if one does and it visits the town (`Self::visits_town`: since E09 T67b not a
    /// hero of another team than its owner's); never stored (ADR-0016's amendment point 2). None
    /// for a `TownId` the map does not have.
    // rule: TWN-VIS-002
    pub fn town_visitor(&self, town: TownId) -> Option<HeroId> {
        let map = self.map();
        let (index, entrance) = map.town_object(town).zip(map.town_entrance(town))?;
        self.heroes()
            .iter()
            .find(|hero| hero.pos == entrance)
            .filter(|hero| self.visits_town(index, hero.owner))
            .map(|hero| hero.id)
    }

    /// Whether a hero of `owner` standing on the entrance of the town at object index `index` is
    /// that town's visitor (TWN-VIS-002 amended by E09 T67b, the town epic's design note §132,
    /// decision 240): unless a player of another team owns the town. Such a hero, which only a
    /// state the import refuses gives (TWN-SET-010: a map's placement; a crafted save), is no
    /// visitor: no service, gain, learning or siege; a step onto it meets it as a hero, a field
    /// battle (GAM-BAT-004; [`Self::besieges`]). T-29, `TWN-QUIRK-25` (exploit-fix): the original
    /// makes it the visitor of any town, which its owner then cannot attack and serves from the
    /// town screen (survey `E09-hero-buildings.md` §10); VCMI's fix. A neutral town's or one of
    /// the hero's team's is visited as before.
    // rule: TWN-VIS-002
    pub(crate) fn visits_town(&self, index: usize, owner: PlayerId) -> bool {
        self.owner(index)
            .is_none_or(|town| self.allied(town, owner))
    }

    /// Whether a step of `player`'s hero onto `other`, another hero, is the siege of the town it
    /// visits (TWN-VIS-002; survey `E09-towns.md` §7.1, the original's `visit_hero` 0x4A2800
    /// sending such a hero to the town's visit): `other` is of another team and stands on a
    /// town's entrance, the town the tile's object ([`Self::tile_index`], the object
    /// [`Self::visit_at`] reads, so that the step and the reachable tiles meet the same one),
    /// whose visitor it is ([`Self::visits_town`], E09 T67b: not on the entrance of a town a player of
    /// another team than its owner's owns, `TWN-QUIRK-25`). The step then visits the town instead
    /// of the hero (E09 T8b2b: from the tile before, the siege against that visitor,
    /// [`Self::town_visit`]), never a field battle; a hero that is no visitor is met as a hero.
    // rule: TWN-VIS-002
    #[inline(never)]
    pub(crate) fn besieges(&self, player: PlayerId, other: &HeroOnMap) -> bool {
        let map = self.map();
        !self.allied(other.owner, player)
            && self.tile_index(other.pos).is_some_and(|index| {
                map.town_id(index).is_some()
                    && map.objects()[index].entrance(map) == Some(other.pos)
                    && self.visits_town(index, other.owner)
            })
    }

    /// How `player`'s hero visits the town at object index `index` (TWN-VIS-001; survey
    /// `E09-towns.md` §7.1, the original's step 0x480E3B with `town_defended` 0x5BDFE0): entered
    /// ([`Visit::Enter`], the type's) when the town is of its team or undefended; from the tile
    /// before ([`Visit::Neighbour`], ADV-OBJ-003's neighbour mode: the step paid, ADV-MOV-006's
    /// drop, the hero stays; E09 T8b2a) when its owner is of another team or none and a creature
    /// stands in its garrison, the siege against the garrison ([`Self::visit_town`],
    /// TWN-SIE-001); from the tile before too, whoever owns it, when a visitor of another team
    /// stands on its entrance (TWN-VIS-002, E09 T8b2b), the siege against that visitor (the
    /// survey's §7.2 step 3: a visiting hero defends; since E09 T67b never at a town of the
    /// player's team, whose entrance holds no visitor of another team, [`Self::visits_town`]). The
    /// step meets such a visitor first ([`Self::besieges`]) and visits the town here; the walking
    /// search, which leaves its tile unmarked, meets it here too. Since E09 T28b2 a town of
    /// another team whose garrison hero holds a stack is defended as one with a garrison (survey
    /// §9.1's third row); one whose garrison hero's army is empty is not (`TWN-QUIRK-11`, T-5,
    /// faithful: the original's `town_visit` 0x4AB0EE, survey §8.1 step 1): the step enters it
    /// and captures it, its garrison hero back to the pool ([`Self::release_town_hero`]).
    // rule: TWN-VIS-001, TWN-VIS-002
    #[inline(never)]
    pub(crate) fn town_visit(&self, index: usize, player: PlayerId) -> Visit {
        let map = self.map();
        let visitor = map.objects()[index].entrance(map).is_some_and(|entrance| {
            self.heroes().iter().any(|hero| {
                hero.pos == entrance
                    && !self.allied(hero.owner, player)
                    && self.visits_town(index, hero.owner)
            })
        });
        let own = self
            .owner(index)
            .is_some_and(|owner| self.allied(owner, player));
        let holds = |army: &[ArmyStack]| !army.is_empty();
        // `TWN-QUIRK-11` (T-5, faithful): a garrison hero without a stack does not defend.
        let defended = visitor
            || !own
                && (self.town_garrison(index).is_some_and(holds)
                    || (map.town_id(index))
                        .and_then(|town| self.town_hero(town))
                        .is_some_and(|held| holds(&held.army)));
        if defended {
            Visit::Neighbour
        } else {
            Visit::Enter
        }
    }

    /// The visit of the town at object index `index` by `player`'s hero `hero` (TWN-VIS-001; the
    /// town epic's design note §9; survey `E09-towns.md` §7.2, the original's `town_visit`
    /// 0x4AAFD0), as [`Self::town_visit`] said the step makes it (`mode`): a town of the hero's
    /// team gives nothing (no service, no decision, no event beyond the step's, *agent's call*);
    /// another player's or a neutral one, which the step entered undefended, the capture
    /// ([`AdventureOutcome::capture`]), which the game applies at once ([`Self::capture_town`]);
    /// one its garrison or a visitor of another team defends, visited from the tile before, the
    /// siege (E09 T8b2a, T8b2b; the town epic's design note §10, survey §9.1's second and last
    /// rows: [`Self::siege_start`]).
    // rule: TWN-VIS-001, TWN-SIE-001
    pub(crate) fn visit_town(
        &self,
        part: &AdventureRuleset,
        (player, hero): (PlayerId, HeroId),
        (index, mode): (usize, Visit),
    ) -> AdventureOutcome {
        if mode == Visit::Neighbour {
            return AdventureOutcome {
                battle: self.siege_start(part, hero, index),
                ..AdventureOutcome::default()
            };
        }
        let own = self
            .owner(index)
            .is_some_and(|owner| self.allied(owner, player));
        let town = self.map().town_id(index);
        // rule: TWN-GLD-005
        // E09 T48b: the visit's end teaches the town's heroes (the game's `town::guild::learn`).
        AdventureOutcome {
            capture: town.filter(|_| !own),
            town_entered: town,
            ..AdventureOutcome::default()
        }
    }

    /// The battle the hero `hero` starts against the town at object index `index` (TWN-SIE-001;
    /// E09 T8b2a, T8b2b, T28b2; the town epic's design note §10, §54; survey `E09-towns.md` §9.1,
    /// `town_visit` 0x4AB25A to 0x4AB338), by who holds it:
    ///
    /// - its visitor, the hero on its entrance (of another team: the step meets one of its own
    ///   team as a hero), defends as itself ([`Defender::Hero`], its owner's side, its army as it
    ///   stands; in a siege an ally's of the town's owner on the town owner's side, which the game
    ///   sets: E10 T3c1, `h3_game`'s `town::defending_side`, the original's `town_visit` passing
    ///   the town's owner, 0x4AB319); with no garrison hero the siege of the town, the game
    ///   merging the garrison into the visitor's army before it ([`Self::merge_garrison`],
    ///   TWN-SIE-002); **beside a garrison hero no siege** (since E09 T28b2, the first row: the
    ///   original's town argument 0, the gate tile's battle as any hero's, no merge, no town's
    ///   facts), after which the town is not taken and the next visit meets the garrison hero;
    /// - else its garrison hero (since E09 T28b2, the third row) defends the siege as itself with
    ///   its own army ([`Defender::Hero`], off the map: the game ends its battle in the town,
    ///   [`Self::end_town_hero_battle`]); the step gives no battle for one whose army is empty
    ///   ([`Self::town_visit`], `TWN-QUIRK-11`);
    /// - else the garrison as an army without a hero, its stacks by slot as they stand, unsplit:
    ///   its owner's side for an owned town ([`Defender::Garrison`], played by its owner outside
    ///   its turn, as a mine's guards, ADV-MIN-002), the neutral seat's for a neutral one
    ///   ([`Defender::Guards`], *agent's call*: no new variant).
    ///
    /// Fought at the town's entrance ([`Self::battle_at`]; with a visitor in a boat never: an
    /// entrance is on land), a siege as the battle of its town ([`BattleStart::town`]), which the
    /// game builds from the town (TWN-SIE-003 to -005). None when `hero` is not on the map or
    /// `index` is not a town's: never, the step checked both (a none would leave the step paid and
    /// no battle).
    // rule: TWN-SIE-001
    fn siege_start(
        &self,
        part: &AdventureRuleset,
        hero: HeroId,
        index: usize,
    ) -> Option<BattleStart> {
        let map = self.map();
        let entrance = map.objects()[index].entrance(map);
        let town = map.town_id(index);
        let visitor =
            entrance.and_then(|entrance| self.heroes().iter().find(|h| h.pos == entrance));
        let held = town.and_then(|town| self.town_hero(town));
        let army = self.town_garrison(index).unwrap_or_default().to_vec();
        let defender = match (visitor.or(held), self.owner(index)) {
            (Some(defending), _) => Defender::Hero(defending.combatant()),
            (None, Some(owner)) => Defender::Garrison { owner, army },
            (None, None) => Defender::Guards { army },
        };
        // The first row: beside a garrison hero the visitor's battle is no siege.
        let siege = !(visitor.is_some() && held.is_some());
        town.zip(entrance)
            .zip(self.hero(hero))
            .map(|((town, entrance), attacker)| BattleStart {
                town: siege.then_some(town),
                ..self.battle_at(part, attacker, defender, entrance)
            })
    }

    /// Merges the garrison of `town` into its visitor's army before the siege the visitor defends
    /// (TWN-SIE-002; E09 T8b2b; the town epic's design note §10; survey `E09-towns.md` §9.2, the
    /// original's `garrison_merge` 0x44B820, TD-7 confirmed by batch TWN-1's row 3): [`merge`]
    /// with the part's army slots and a stack's most creatures (ADV-ARM-007), both armies
    /// written. Returns the slots it changed, the visitor's ([`ArmyRef::Hero`]) then the
    /// garrison's ([`ArmyRef::Garrison`]), each in slot order, which the game tells each army's
    /// owner; none without a visitor or a change. The game calls it as it starts the siege the
    /// step gave ([`Self::siege_start`]'s [`Defender::Hero`]); what stays in the garrison does not
    /// fight, and is lost if the town falls (its capture empties it, TWN-CAP-001). Computed by
    /// the step [`Self::merged_visitor`] reads (E09 T87), so the read and the siege cannot drift.
    // rule: TWN-SIE-002
    pub fn merge_garrison(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        town: TownId,
    ) -> Vec<ArmySlot> {
        let merged = self.merged(core, part, town);
        let Some((merged, hero)) = merged.and_then(|merged| {
            let id = merged.hero;
            Some(merged).zip(self.hero_mut(id))
        }) else {
            return Vec::new();
        };
        let slots = part.params().army_slots();
        let mut changed = Vec::new();
        changed_slots(
            &mut changed,
            ArmyRef::Hero(merged.hero),
            slots,
            (&merged.was, &merged.army),
        );
        hero.army = merged.army;
        let start = changed.len();
        changed_slots(
            &mut changed,
            ArmyRef::Garrison(town),
            slots,
            (&merged.before, &merged.garrison),
        );
        if changed.len() > start {
            // A change in the garrison is written; an unchanged one keeps its block as it was.
            self.set_army_left(merged.index.unwrap_or_default(), merged.garrison);
        }
        changed
    }

    /// The army of `town`'s visitor after the garrison's merge a siege it defends makes
    /// (TWN-SIE-002, [`Self::merge_garrison`]'s, computed on copies; E09 T87, the town epic's
    /// design note §168.5, `AI-STUB-40`): none without a visitor on the map, beside a garrison
    /// hero (that battle is no siege: no merge) or for a `TownId` the map does not have. A pure
    /// read: the state does not change. The stacks' values are the engine's (128 bits), where the
    /// original's 32-bit products wrap past the bounds (`TWN-QUIRK-41`, fixed in every profile).
    // rule: TWN-SIE-002
    #[must_use]
    pub fn merged_visitor(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        town: TownId,
    ) -> Option<Vec<ArmyStack>> {
        if self.town_hero(town).is_some() {
            return None;
        }
        self.merged(core, part, town).map(|merged| merged.army)
    }

    /// The merge's step on copies (TWN-SIE-002): `town`'s visitor, its army and the garrison
    /// after [`merge`], the garrison before; none without a visitor.
    fn merged(&self, core: &Ruleset, part: &AdventureRuleset, town: TownId) -> Option<Merged> {
        let params = part.params();
        let rules = (params.army_slots(), params.max_stack_count());
        let index = self.map().town_object(town);
        let before = index
            .and_then(|index| self.town_garrison(index))
            .unwrap_or_default()
            .to_vec();
        // One early return, which a town without a visitor takes (its hero is on the map).
        let (hero, was) = self
            .town_visitor(town)
            .and_then(|id| Some(id).zip(self.hero(id).map(|hero| hero.army.clone())))?;
        let mut army = was.clone();
        let mut garrison = before.clone();
        merge(core, rules, &mut army, &mut garrison);
        Some(Merged {
            hero,
            index,
            was,
            army,
            garrison,
            before,
        })
    }

    /// Writes `stacks`, by slot in slot order, as the garrison of `town` (TWN-GRO-006; E09 T26b,
    /// the town epic's design note §44: a neutral town's garrison week, which the game draws with
    /// `h3_towns::garrison_week` within the army's slots and a stack's most). A `TownId` the map
    /// does not have changes nothing.
    // rule: TWN-GRO-006
    pub fn set_town_garrison(&mut self, town: TownId, stacks: Vec<ArmyStack>) {
        if let Some(index) = self.map().town_object(town) {
            self.set_army_left(index, stacks);
        }
    }

    /// Captures `town` for `player`, a player of the game (TWN-CAP-001; the town epic's design
    /// note §11; survey `E09-towns.md` §8.1, §8.3, the original's `town_change_owner` 0x4C61E0):
    /// its owner written (as a mine's flag writes it, ADV-OWN-001) with its place at the end of the
    /// new owner's list of towns (TWN-LST-001, `Self::relist_town`), its garrison written empty,
    /// told to the players that see the town and to its new owner
    /// ([`AdventureEventKind::TownCaptured`]), then what `reveal` shows around its entrance (its
    /// anchor for a town visited from no tile of the map) explored for the new owner, told to it
    /// alone with the number it had not explored ([`AdventureEventKind::TilesRevealed`]).
    /// Returns the players it told of the capture, `TownCaptured`'s viewers, whom the game tells
    /// of the town's change too (TWN-CAP-002). Infallible: the step checked it; a `TownId` the map
    /// does not have changes nothing (`None`). The game composes it: `h3_towns::reveal`, then
    /// this, then the Capitol's limit (TWN-CAP-002).
    // rule: TWN-CAP-001
    pub fn capture_town<S: Sink>(
        &mut self,
        core: &Ruleset,
        town: TownId,
        player: PlayerId,
        reveal: TownReveal,
        sink: &mut S,
    ) -> Option<Viewers> {
        let map = self.map();
        let (index, object_type) = map.town_object(town).and_then(|index| {
            map.objects()[index]
                .object_type
                .map(|object_type| (index, object_type))
        })?;
        // rule: TWN-LST-001
        self.relist_town(town, player);
        self.set_owner(index, player);
        self.set_army_left(index, Vec::new());
        let object = self.object_at(index);
        let anchor = object.anchor;
        let entrance = object.entrance(self.map()).unwrap_or(anchor);
        let seen_by = self.object_viewers(core, object).with(player);
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::TownCaptured {
                town,
                anchor,
                owner: player,
            },
            seen_by,
        });
        self.reveal_around(player, object_type, entrance, reveal, sink);
        Some(seen_by)
    }

    /// The end of a siege of the town at object index `index` that its garrison fought without a
    /// hero, against the visitor's hero `hero` at `tile`, the town's entrance (E09 T8b1; the town
    /// epic's design note §11; survey `E09-towns.md` §8.2, §9.3): after the visitor's side `won`
    /// the garrison is beaten, written empty, and the capture comes after the winner's levels
    /// ([`AdventureOutcome::reward_after`], then [`Self::give_won`]: [`Self::town_won`]); else its
    /// `survivors`, by slot, stay as its garrison, as a mine's guards' (none after a battle without
    /// a winner, and the town keeps its owner).
    // rule: TWN-CAP-003
    pub(crate) fn end_town_battle(
        &mut self,
        index: usize,
        (hero, tile): (HeroId, Pos),
        (survivors, won): (&[ArmyStack], bool),
    ) -> AdventureOutcome {
        let left = if won { Vec::new() } else { survivors.to_vec() };
        self.set_army_left(index, left);
        AdventureOutcome {
            reward_after: won.then_some((hero, tile)),
            ..AdventureOutcome::default()
        }
    }

    /// What a siege of `town` won by the hero `hero` gives after the winner's levels
    /// (TWN-CAP-003; the town epic's design note §11; survey `E09-towns.md` §8.2, the original's
    /// `town_visit` 0x4AB33D to 0x4AB3BA): the town's capture for the hero's owner
    /// ([`AdventureOutcome::capture`], which the game applies with its reveal and the Capitol's
    /// limit, as an undefended town's), unless the town is of the owner's team by then. The hero
    /// stays on the tile it attacked from (no town screen): a later step enters the town, which it
    /// finds its own. Nothing when the hero left the map (a win with only creatures the battle
    /// made, BAT-END-001), as a mine's flag (ADV-MIN-002).
    // rule: TWN-CAP-003
    pub(crate) fn town_won(&self, hero: HeroId, town: TownId) -> AdventureOutcome {
        let capture = self
            .hero(hero)
            .zip(self.map().town_object(town))
            .filter(|&(hero, index)| {
                !self
                    .owner(index)
                    .is_some_and(|o| self.allied(o, hero.owner))
            })
            .map(|_| town);
        AdventureOutcome {
            capture,
            ..AdventureOutcome::default()
        }
    }
}

/// Adds to `slots` each slot of `army`, below `count`, whose stack differs between `before` and
/// `after`, in slot order.
fn changed_slots(
    slots: &mut Vec<ArmySlot>,
    army: ArmyRef,
    count: u8,
    (before, after): (&[ArmyStack], &[ArmyStack]),
) {
    let at = |stacks: &[ArmyStack], slot| stacks.iter().copied().find(|s| s.slot == slot);
    slots.extend(
        (0..count)
            .filter(|&slot| at(before, slot) != at(after, slot))
            .map(|slot| ArmySlot { army, slot }),
    );
}

/// The garrison's merge into its visitor's army (TWN-SIE-002; the town epic's design note §10;
/// survey `E09-towns.md` §9.2, the original's `garrison_merge` 0x44B820, read whole; TD-7 by the
/// reading, confirmed by batch TWN-1's row 3), each stack's value its creature's AI value
/// (`CRTRAITS.TXT`'s, the record's +0x40) times its count, round after round:
///
/// 1. the visitor's weakest stack: the least value, of equal ones the last slot;
/// 2. each garrison stack's gain: its value when `army` has room for it (a stack of its creature
///    or a free slot, as the original's `army_add_stack` 0x44ACE0 finds it with a stack's most
///    creatures, ADV-ARM-007: [`room`]), else its value less the weakest's; the stack of the
///    greatest positive gain, of equal ones the first slot;
/// 3. it joins `army` where it has room ([`join_at`]) and leaves the garrison; without room it
///    changes places with the weakest stack (their creatures and counts swapped, each keeping its
///    slot), which stays in the garrison.
///
/// Until no stack gains: every round empties a garrison slot or raises the army's value by a
/// swap of the same stacks, so it ends. `rules`: the army slots and a stack's most creatures. A
/// creature the ruleset does not have is worth 0 (it gains nothing). VCMI's merge (the stack of
/// most power first, one round per garrison stack) is refuted by the batch (survey §15).
/// The merge's step on copies ([`AdventureState::merged_visitor`], `merge_garrison`).
struct Merged {
    /// The town's visitor.
    hero: HeroId,
    /// The town's object index.
    index: Option<usize>,
    /// The visitor's army before the merge.
    was: Vec<ArmyStack>,
    /// The visitor's army after the merge.
    army: Vec<ArmyStack>,
    /// The garrison after the merge.
    garrison: Vec<ArmyStack>,
    /// The garrison before it.
    before: Vec<ArmyStack>,
}

// rule: TWN-SIE-002
pub(crate) fn merge(
    core: &Ruleset,
    rules: (u8, u32),
    army: &mut Vec<ArmyStack>,
    garrison: &mut Vec<ArmyStack>,
) {
    let value = |stack: &ArmyStack| {
        let ai = core.creature(stack.creature).map_or(0, |c| c.ai_value);
        i128::from(ai) * i128::from(stack.count)
    };
    loop {
        // The visitor's weakest stack: the least value, of equal ones the last slot. A hero's
        // army is never empty (the setup and the army commands keep a stack).
        let Some(weakest) = army
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| value(a).cmp(&value(b)).then(b.slot.cmp(&a.slot)))
            .map(|(index, stack)| (index, *stack))
        else {
            return;
        };
        let worth = value(&weakest.1);
        let mut best: Option<(i128, u8, usize, Option<Room>)> = None;
        for (index, stack) in garrison.iter().enumerate() {
            let found = room(army, rules, stack.creature, stack.count);
            let gain = value(stack) - if found.is_some() { 0 } else { worth };
            let better = best
                .is_none_or(|(most, slot, ..)| gain > most || gain == most && stack.slot < slot);
            if gain > 0 && better {
                best = Some((gain, stack.slot, index, found));
            }
        }
        let Some((_, _, index, found)) = best else {
            return;
        };
        let joining = garrison[index];
        match found {
            Some(found) => {
                join_at(army, found, joining.creature, joining.count);
                garrison.remove(index);
            }
            None => {
                let (at, out) = weakest;
                army[at] = ArmyStack {
                    slot: out.slot,
                    ..joining
                };
                garrison[index] = ArmyStack {
                    slot: joining.slot,
                    ..out
                };
            }
        }
    }
}
