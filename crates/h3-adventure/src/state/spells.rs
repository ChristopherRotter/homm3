//! The heroes' day spells and the adventure's half of a cast on the map (E08 T142a; increment
//! 15's design note §8, §10.3, §10.4, §12; ADV-SPL-002, ADV-SPL-005, ADV-SPL-006): what a cast of
//! Fly or Water Walk (since E12 T28b Visions or Disguise too, ADV-INF-004) sets, what the new day
//! and a boarding clear, and the cast's own tests. The
//! game checks the rest first (GAM-SPL-001: the spell known, the part's binding, the cost, the
//! ground) and spends the spell points; the adventure never reads or writes them (ADR-0017 point
//! 10). Summon Boat and Scuttle Boat since E08 T143a (`boat_spells`, ADV-SPL-003, ADV-SPL-004:
//! the chance drawn from the caster's player's stream, a failed draw charged, no boat to bring
//! free, [`CastFailure`], MCL-Q216);
//! Dimension Door since E08 T143b (`door`, ADV-SPL-007 to ADV-SPL-009: its movement points and
//! its casts of the day, the relocation, a wrong target charged); Town Portal since E09 T78
//! (`portal`, TWN-TPT-001 to -003: its points, the team's towns, the destination by mastery).

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

use h3_content::{Ruleset, SPELL_RECAST_REFUSED, SpellId};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::HeroDetails;
use h3_kernel::{Rng, StateHasher};

use super::AdventureState;
use crate::command::{AdventureEvent, AdventureEventKind, Sink, Viewers};
use crate::movement::{details_of, hero_movement};
use crate::ruleset::{AdventureRuleset, AdventureSpell};
use crate::setup::Pos;

/// A hero's spells of the day (ADV-SPL-002; increment 15's design note §8): the levels its Fly and
/// Water Walk set, cast at a mastery from 0 (none) to 3 (Expert), the Dimension Door casts it
/// made today, and since E12 T28b the levels its Visions and Disguise set (ADV-INF-004; E12's
/// increment 3 design note §42). The original's hero record's +0x112, +0x116, +0x10D, +0x129 and
/// +0x10E (−1 when off). Its owner's
/// alone (the own hero view, ADR-0016 point 6); every hero has none at the start of a day. Kept
/// by hero id in the state, not on [`crate::HeroOnMap`] (*agent's call*, E08 T142a: a field there
/// costs every fork, the lane's trap; a hero keeps its spells into a town's garrison the same
/// day, as the original's record does).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DaySpells {
    /// The flying level Fly set (ADV-SPL-005), none when off.
    pub fly: Option<u8>,
    /// The water-walking level Water Walk set (ADV-SPL-006), none when off.
    pub water_walk: Option<u8>,
    /// The Dimension Door casts of the day (ADV-SPL-007; from E08 T143b).
    pub doors: u8,
    /// The Visions level its cast set (ADV-INF-004; E12 T28b), none when off.
    pub visions: Option<u8>,
    /// The Disguise level its cast set (ADV-INF-004; E12 T28b), none when off.
    pub disguise: Option<u8>,
}

impl DaySpells {
    /// None of them: a new day's, or a hero's that never cast.
    pub const NONE: Self = Self {
        fly: None,
        water_walk: None,
        doors: 0,
        visions: None,
        disguise: None,
    };

    /// Hashes the spells (the adventure state hash v29; v36 E12 T28b): Fly's and Water Walk's
    /// levels (0 for none, else 1 and the level), the door's casts, then Visions' and Disguise's
    /// levels likewise.
    pub(crate) fn hash_into(self, h: &mut StateHasher) {
        let level = |h: &mut StateHasher, level: Option<u8>| match level {
            None => h.write_u8(0),
            Some(level) => {
                h.write_u8(1);
                h.write_u8(level);
            }
        };
        level(h, self.fly);
        level(h, self.water_walk);
        h.write_u8(self.doors);
        level(h, self.visions);
        level(h, self.disguise);
    }
}

/// A cast on the map as the game hands it to the adventure (increment 15's design note §10, §14;
/// E08 T143a): the game has made its own checks (GAM-SPL-001) and found the spell's behaviour, the
/// mastery on the hero's ground and the target's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cast {
    /// The core spell: its effect column by mastery is Summon Boat's and Scuttle Boat's chance
    /// (the original's spell table +0x34: 50, 50, 75, 100), read through `h3_content`.
    pub spell: SpellId,
    /// What it does on the map (the part's binding, [`AdventureRuleset::adventure_spell`]).
    pub effect: AdventureSpell,
    /// The mastery on the hero's ground, 0 (none) to 3 (Expert).
    pub mastery: u8,
    /// The target tile: Scuttle Boat's boat and Dimension Door's arrival; none for the other three
    /// (the game refuses a cast whose target does not fit its spell).
    pub target: Option<Pos>,
}

/// Why the adventure refuses a cast on the map (increment 15's design note §10; ADV-SPL-003 to
/// ADV-SPL-008). A refusal changes nothing, draws nothing and spends nothing (the game spends the
/// points only after the cast is accepted).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastError {
    /// The hero is not one of the player's heroes on the map.
    NotYourHero(HeroId),
    /// Fly in a boat (ADV-SPL-005; the original's GENRLTXT 193), or Summon Boat on water, in a
    /// boat (ADV-SPL-003; GENRLTXT 334): a hero on water is in a boat (a water walk never stops
    /// there).
    InBoat,
    /// Under `ADV-QUIRK-54` the spell is on already, or the hero's artifacts give the level (Angel
    /// Wings for Fly, Boots of Levitation for Water Walk on land): the original's silent nothing,
    /// free (survey `E08-spells.md` §7.1; batch E15's E15-11).
    AlreadyOn,
    /// With `ADV-QUIRK-54` off the cast's level would not exceed the hero's level now (the
    /// artifacts' 3 included).
    NotHigher,
    /// Summon Boat without a free water tile among the eight around the hero (ADV-SPL-003; the
    /// original's GENRLTXT 335).
    NoWater,
    /// A target outside the window around the hero (`[params.spells]`' `target_range`: at most 9
    /// columns and 8 rows away, on its level), or off the map (ADV-SPL-004; the original's dialog
    /// offers no other tile).
    OutOfWindow,
    /// Scuttle Boat's target holds no empty boat it sinks (ADV-SPL-004; the original's dialog
    /// offers no cursor there, a click does nothing): an explored tile without one (a boat with a
    /// hero aboard is the hero's tile), and with `ADV-QUIRK-52` on a hidden tile without one too;
    /// with the flag off every hidden tile of the window is a target (increment 15's design note
    /// §11.3).
    NoBoat,
    /// Dimension Door with no movement points left (ADV-SPL-007; the original's GENRLTXT 126:
    /// the points not above 0; a human's alone under AI-QUIRK-1's flag, E12 T38,
    /// [`AdventureState::computer_door`]); since E09 T78 Town Portal with fewer than
    /// `[params.spells]`' `portal_points` at the mastery (TWN-TPT-001; GENRLTXT 126 too: 300, 200
    /// at Expert).
    NoPoints,
    /// Dimension Door cast today as often as the mastery allows (ADV-SPL-007; GENRLTXT 339): the
    /// core spell's effect column at the mastery, 1 to 4 casts from None to Expert.
    NoCastsLeft,
    /// Dimension Door's target is not free (ADV-SPL-008; the original's dialog offers no cursor
    /// there): an object's blocked tile or rock, an object's entrance, a hero's tile or an empty
    /// boat's, on an explored tile, and with `ADV-QUIRK-51` on on a hidden one too; with the flag
    /// off every hidden tile of the window is a target (increment 15's design note §11.2).
    NotFree,
    /// With `ADV-QUIRK-55` off Dimension Door's explored target is of the wrong kind: land for a
    /// hero in a boat, water for one on land (ADV-SPL-009; increment 15's design note §10.5; on,
    /// the cast is accepted and fails, charged).
    WrongKind,
    /// Town Portal without a town of the hero owner's team (TWN-TPT-001; E09 T78, the original's
    /// GENRLTXT 125): its own and its allies' towns, never a neutral one.
    NoTown,
    /// Town Portal's destination has a hero on its entrance (TWN-TPT-002; E09 T78): below Advanced
    /// the nearest town of the team (GENRLTXT 124; a hero in a town of the team is its own nearest
    /// town's visitor), from Advanced the chosen one (the original's dialog does not list it).
    Occupied,
    /// From Advanced, Town Portal's target is not the entrance of a town of the hero owner's team
    /// (TWN-TPT-002; E09 T78: the original's dialog lists only those).
    NotDestination,
}

/// Why an accepted cast on the map failed (increment 15's design note §10, §14; E08 T143a): a
/// **charged failure**, its spell points spent as for an effect, but [`Self::NoBoat`] (free:
/// MCL-Q216), told as the game's `CastFailed` after its `SpellCast`. Nothing else changed but
/// the target's reveal under `ADV-QUIRK-52` off (Scuttle Boat's) or `ADV-QUIRK-51` off (the
/// door's: that tile alone), and for the door its movement points and its cast of the day, spent
/// as for an arrival.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastFailure {
    /// The chance draw, one of 1 to 100 from the caster's player's stream, came above the
    /// spell's chance at the mastery (ADV-SPL-003, ADV-SPL-004; the original's GENRLTXT 337 for
    /// Summon Boat, 338 for Scuttle Boat): drawn at a chance of 100 too.
    Chance,
    /// Summon Boat found no boat to bring and made none (ADV-SPL-003; GENRLTXT 336): at None or
    /// Basic, or with `[params.spells]`' `boats_most` boats in use. After the chance draw and
    /// free: the game spends no spell points (MCL-Q216; `summon_boat_cast` 0x41C8A0 returns at
    /// 0x41CD24 with no `hero_spend_mana`).
    NoBoat,
    /// The target, once revealed, held nothing the spell acts on (ADV-SPL-004: Scuttle Boat's
    /// hidden target without an empty boat under `ADV-QUIRK-52` off, increment 15's design note
    /// §11.3), or Dimension Door's could not take the hero (ADV-SPL-009, §10.5, §11.2; the
    /// original's GENRLTXT 71): of the wrong kind, or under `ADV-QUIRK-51` off a hidden one not
    /// free; its movement points and its cast of the day spent as for an arrival.
    Target,
}

/// The heroes' day spells by hero id ([`AdventureState`]'s block): only heroes with some, in id
/// order.
pub(crate) type DaySpellBook = Vec<(HeroId, DaySpells)>;

/// `hero`'s day spells in `book` (none without a block or an entry).
pub(crate) fn spells_in(book: Option<&DaySpellBook>, hero: HeroId) -> DaySpells {
    book.and_then(|book| {
        book.binary_search_by_key(&hero, |&(id, _)| id)
            .ok()
            .map(|at| book[at].1)
    })
    .unwrap_or_default()
}

impl fmt::Display for CastError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotYourHero(hero) => {
                write!(f, "hero {} is not the player's on the map", hero.raw())
            }
            Self::InBoat => f.write_str("the spell is not cast in a boat"),
            Self::AlreadyOn => f.write_str("the spell's level is on already"),
            Self::NotHigher => f.write_str("the cast would not raise the hero's level"),
            Self::NoWater => f.write_str("no free water lies around the hero"),
            Self::OutOfWindow => f.write_str("the target lies outside the spell's window"),
            Self::NoBoat => f.write_str("no empty boat lies on the target"),
            Self::NoPoints => f.write_str("the hero has no movement points left"),
            Self::NoCastsLeft => {
                f.write_str("the hero cast the spell today as often as its mastery allows")
            }
            Self::NotFree => f.write_str("the target is blocked or an entrance"),
            Self::WrongKind => f.write_str("the target is land from a boat or water from land"),
            Self::NoTown => f.write_str("the hero's team has no town"),
            Self::Occupied => f.write_str("a hero stands on the town's entrance"),
            Self::NotDestination => {
                f.write_str("the target is not the entrance of a town of the hero's team")
            }
        }
    }
}

impl core::error::Error for CastError {}

impl AdventureState {
    /// The day spells of the hero `hero` (ADV-SPL-002): none unless it cast today. Out of line:
    /// the reach's search asks once (E08 T142a: inlined there it moved the search's loop, +1.5 %
    /// on `reach-towns-36`).
    #[inline(never)]
    pub fn day_spells(&self, hero: HeroId) -> DaySpells {
        spells_in(self.day_spells.as_deref(), hero)
    }

    /// The day spells' block as it is (a pointer's copy: the block is shared, a write copies),
    /// for [`crate::OwnHeroes`]' comparison after a command.
    pub(crate) fn day_spell_book(&self) -> Option<Arc<DaySpellBook>> {
        self.day_spells.clone()
    }

    /// Sets `hero`'s day spells: the block keeps only heroes with some, so a block that would be
    /// empty is dropped (no block and an empty one are one state).
    pub(super) fn set_day_spells(&mut self, hero: HeroId, spells: DaySpells) {
        let book = Arc::make_mut(self.day_spells.get_or_insert_default());
        match (book.binary_search_by_key(&hero, |&(id, _)| id), spells) {
            (Ok(at), DaySpells::NONE) => {
                book.remove(at);
            }
            (Ok(at), _) => book[at].1 = spells,
            (Err(_), DaySpells::NONE) => {}
            (Err(at), _) => book.insert(at, (hero, spells)),
        }
        if book.is_empty() {
            self.day_spells = None;
        }
    }

    /// Hashes the day spells' block (the adventure state hash v29): the heroes with some, each its
    /// id and spells.
    pub(super) fn hash_day_spells(&self, h: &mut StateHasher) {
        let book = self.day_spells.as_deref().map_or(&[][..], |book| &book[..]);
        h.write_len(book.len());
        for &(hero, spells) in book {
            h.write_u16(hero.raw());
            spells.hash_into(h);
        }
    }

    /// The target of a cast by a hero on `from` when it lies in the window (ADV-SPL-004,
    /// ADV-SPL-008; `[params.spells]`' `target_range`: at most 9 columns and 8 rows away, the
    /// original's dialog's view less its extra row, `ADV-QUIRK-56` fixed), on the hero's level and
    /// on the map.
    ///
    /// # Errors
    ///
    /// [`CastError::OutOfWindow`] for none, or one outside.
    pub(super) fn in_window(
        &self,
        part: &AdventureRuleset,
        from: Pos,
        target: Option<Pos>,
    ) -> Result<Pos, CastError> {
        let [columns, rows] = part
            .params()
            .spells()
            .map_or([0, 0], |params| params.target_range);
        target
            .filter(|target| {
                target.level == from.level
                    && target.x.abs_diff(from.x) <= u16::from(columns)
                    && target.y.abs_diff(from.y) <= u16::from(rows)
                    && self.map.tile(*target).is_some()
            })
            .ok_or(CastError::OutOfWindow)
    }

    /// The tiles of the window around a hero on `from` that lie on the map, in row order (row by
    /// row, column by column, the observation's order; E08 T144a1, increment 15's design note
    /// §17): every target [`Self::in_window`] passes for Scuttle Boat and Dimension Door, at most
    /// 19 × 17 with the original's `target_range`; none for a hero off the map's levels.
    pub fn cast_window(&self, part: &AdventureRuleset, from: Pos) -> impl Iterator<Item = Pos> {
        let [columns, rows] = part
            .params()
            .spells()
            .map_or([0, 0], |params| params.target_range);
        let span = |at: u16, range: u8, size: u16| {
            let low = at.saturating_sub(u16::from(range));
            let high = at
                .saturating_add(u16::from(range))
                .min(size.saturating_sub(1));
            low..=high
        };
        let map = &self.map;
        let on = from.level < map.levels() && map.width() > 0 && map.height() > 0;
        let (xs, ys) = (
            span(from.x, columns, map.width()),
            span(from.y, rows, map.height()),
        );
        ys.filter(move |_| on)
            .flat_map(move |y| xs.clone().map(move |x| Pos::new(x, y, from.level)))
    }

    /// The targets of the window ([`Self::cast_window`], in row order) at which `player`'s hero
    /// `hero` may cast `cast`, Scuttle Boat or Dimension Door, its target unset, each given to
    /// `found`: exactly the tiles [`Self::check_cast`] accepts as its target, the hero's own tests
    /// made once and, for the door, the heroes in the window gathered once (E08 T144a1; the
    /// game's listing, GAM-SPL-001, on every step of a random game). Since E09 T78 Town Portal's
    /// destinations in town order ([`Self::portal_targets`]; the game asks from Advanced, where
    /// its cast names one). None for another spell, or a hero not `player`'s on the map.
    pub fn cast_targets(
        &self,
        rules: (&Ruleset, &AdventureRuleset),
        (player, hero): (PlayerId, HeroId),
        cast: Cast,
        mut found: impl FnMut(Pos),
    ) {
        let (core, part) = rules;
        let Some(on) = self.hero(hero).filter(|on| on.owner == player) else {
            return;
        };
        if cast.effect == AdventureSpell::TownPortal {
            self.portal_targets(part, (player, on), cast, found);
            return;
        }
        let window = self.cast_window(part, on.pos);
        match cast.effect {
            AdventureSpell::ScuttleBoat => window
                .filter(|&target| self.scuttle_target(core, player, target).is_ok())
                .for_each(found),
            AdventureSpell::DimensionDoor => {
                let doors = self.day_spells(hero).doors;
                if self.door_ready(core, on, doors, cast).is_err() {
                    return;
                }
                let [columns, rows] = part
                    .params()
                    .spells()
                    .map_or([0, 0], |params| params.target_range);
                // The caster on its own tile only with `ADV-QUIRK-86` off (E24 M6 T5f2).
                let caster = Self::door_caster(core, on);
                let near: Vec<Pos> = self
                    .heroes
                    .iter()
                    .filter(|h| Some(h.id) != caster)
                    .map(|h| h.pos)
                    .filter(|p| {
                        p.level == on.pos.level
                            && p.x.abs_diff(on.pos.x) <= u16::from(columns)
                            && p.y.abs_diff(on.pos.y) <= u16::from(rows)
                    })
                    .collect();
                let heroed = |pos: Pos| near.contains(&pos);
                let afloat = on.boat.is_some();
                for target in window {
                    let tested = self.door_target_of(rules, (player, afloat), target, heroed);
                    if tested.is_ok() {
                        found(target);
                    }
                }
            }
            _ => {}
        }
    }

    /// The tests of `player`'s hero `hero` that [`Self::check_cast`] makes for `cast` before its
    /// target (E24 M6 T5f2, design note `E24-design-m6.md` §6.30: the refusals the original shows
    /// before its target dialog or its town list opens), in the same order: Dimension Door's
    /// movement points and casts of the day ([`Self::door_ready`], GENRLTXT 126 and 339), Town
    /// Portal's points, team's towns and boat ([`Self::portal_ready`], 126, 125, 136); none of
    /// Scuttle Boat's or another spell's (their tests are the target's).
    ///
    /// # Errors
    ///
    /// The [`CastError`] of the first such test the cast fails; [`CastError::NotYourHero`] for a
    /// hero not `player`'s on the map.
    // rule: ADV-SPL-007, TWN-TPT-001
    pub fn check_cast_ready(
        &self,
        (core, part): (&Ruleset, &AdventureRuleset),
        (player, hero): (PlayerId, HeroId),
        cast: Cast,
    ) -> Result<(), CastError> {
        let on = self
            .hero(hero)
            .filter(|on| on.owner == player)
            .ok_or(CastError::NotYourHero(hero))?;
        match cast.effect {
            AdventureSpell::DimensionDoor => {
                self.door_ready(core, on, self.day_spells(hero).doors, cast)
            }
            AdventureSpell::TownPortal => self.portal_ready(part, (player, on), cast),
            _ => Ok(()),
        }
    }

    /// Checks `player`'s cast `cast` by its hero `hero` as [`Self::apply_cast`] makes it
    /// (increment 15's design note §10), its mastery the game's derivation on the hero's ground
    /// (`h3_heroes::spell_masteries_on`), its details in `heroes`, the game's store. Nothing
    /// changes and nothing is drawn.
    ///
    /// - **Summon Boat** (ADV-SPL-003): refused on water, in a boat, then without a free water
    ///   tile around the hero ([`Self::summon_tile`]).
    /// - **Scuttle Boat** (ADV-SPL-004): refused for a target outside the window or off the map,
    ///   then for one without an empty boat, under `ADV-QUIRK-52` (§11.3: on, a hidden tile too;
    ///   off, every hidden tile of the window a target).
    /// - **Fly** (ADV-SPL-005): refused in a boat; with `ADV-QUIRK-54` on while Fly is on or the
    ///   hero's artifacts give it a flying level (Angel Wings), off when the mastery would not
    ///   exceed its flying level now (the artifacts' and the spell's, the higher).
    /// - **Water Walk** (ADV-SPL-006): in a boat **accepted without either test** (A-49 accepted,
    ///   `ADV-QUIRK-57`: the original skips them there, and the level holds after landing the same
    ///   day; batch E15's E15-12); on land refused as Fly is, by its water-walking level (Boots of
    ///   Levitation).
    /// - **Dimension Door** (ADV-SPL-007, ADV-SPL-008): refused without movement points, with the
    ///   day's casts at the mastery's count, for a target outside the window, then for one not
    ///   free and (`ADV-QUIRK-55` off) one of the wrong kind ([`Self::check_door`]).
    /// - **Town Portal** (E09 T78, TWN-TPT-001, TWN-TPT-002): refused with too few movement
    ///   points, without a town of the team, in a boat, then for its destination
    ///   ([`Self::check_portal`]).
    /// - **The four information spells** (E12 T28a; increment 3's design note §42): accepted on
    ///   land and afloat, at any level (the original tests neither).
    ///
    /// # Errors
    ///
    /// The [`CastError`] of the first test the cast fails.
    // rule: ADV-SPL-003, ADV-SPL-004, ADV-SPL-005, ADV-SPL-006, ADV-SPL-007, ADV-SPL-008
    // rule: TWN-TPT-001, TWN-TPT-002
    pub fn check_cast(
        &self,
        (core, part): (&Ruleset, &AdventureRuleset),
        heroes: &[Arc<HeroDetails>],
        (player, hero): (PlayerId, HeroId),
        cast: Cast,
    ) -> Result<(), CastError> {
        let index = self
            .heroes
            .binary_search_by_key(&hero, |h| h.id)
            .ok()
            .filter(|&index| self.heroes[index].owner == player)
            .ok_or(CastError::NotYourHero(hero))?;
        let on = &self.heroes[index];
        let afloat = on.boat.is_some();
        let day = self.day_spells(hero);
        // The hero's levels are derived only for the two spells that read them (E08 T144a1: the
        // listing tests the other two's targets one by one).
        let own = || hero_movement(core, details_of(heroes, hero));
        let (level, worn) = match cast.effect {
            AdventureSpell::SummonBoat if afloat => return Err(CastError::InBoat),
            AdventureSpell::SummonBoat => {
                return self
                    .summon_tile(part, on.pos)
                    .map(|_| ())
                    .ok_or(CastError::NoWater);
            }
            AdventureSpell::ScuttleBoat => {
                return self.check_scuttle(core, part, (player, on.pos), cast.target);
            }
            AdventureSpell::Fly if afloat => return Err(CastError::InBoat),
            AdventureSpell::Fly => (day.fly, own().flying),
            AdventureSpell::WaterWalk if afloat => return Ok(()),
            AdventureSpell::WaterWalk => (day.water_walk, own().water_walking),
            AdventureSpell::DimensionDoor => {
                return self.check_door((core, part), (player, on), day.doors, cast);
            }
            AdventureSpell::TownPortal => {
                return self.check_portal(part, (player, on), cast).map(|_| ());
            }
            // Increment 3's design note §42: the original's cases test neither the boat nor a
            // level (a recast overwrites).
            AdventureSpell::Visions
            | AdventureSpell::ViewEarth
            | AdventureSpell::Disguise
            | AdventureSpell::ViewAir => return Ok(()),
        };
        if core.quirks().is_enabled(SPELL_RECAST_REFUSED) {
            if level.is_some() || worn.is_some() {
                return Err(CastError::AlreadyOn);
            }
        } else if level.max(worn).is_some_and(|level| level >= cast.mastery) {
            return Err(CastError::NotHigher);
        }
        Ok(())
    }

    /// The cast `cast` by `player`'s hero `hero` that [`Self::check_cast`] accepted (ADV-SPL-003
    /// to ADV-SPL-006; increment 15's design note §10), its draws from `draws`, the caster's
    /// player's stream (ADR-0017 point 4), its events to `sink`:
    ///
    /// - **Summon Boat** and **Scuttle Boat** ([`Self::summon_boat`], [`Self::scuttle_boat`]):
    ///   the chance draw, then a boat brought, made or sunk, told as
    ///   [`crate::AdventureEventKind::BoatSummoned`], `BoatCreated` or `BoatScuttled`.
    /// - **Dimension Door** ([`Self::dimension_door`]): the hero relocated onto the target as a
    ///   teleporter's arrival (no guard, no visit, the reveal; told as
    ///   [`crate::AdventureEventKind::HeroTeleported`]), or a wrong target charged; its movement
    ///   points less `[params.spells]`' `door_points` at the mastery and its casts of the day + 1
    ///   in both cases.
    /// - **Fly** sets the hero's flying level for the day to the mastery, **Water Walk** its
    ///   water-walking level: every reader of the hero's levels takes the higher of its
    ///   artifacts' and its spell's from then on (the paths, the prices, the drop to 0:
    ///   [`crate::movement::day_movement`]); no event of their own (the changed spells are told
    ///   after the command, [`crate::AdventureEventKind::DaySpellsChanged`]).
    /// - **Town Portal** ([`Self::town_portal`], E09 T78, TWN-TPT-003): the hero relocated onto its
    ///   destination's entrance as a teleporter's arrival, its movement points less
    ///   `[params.spells]`' `portal_points` at the mastery; never a failure.
    /// - **Visions** and **Disguise** (E12 T28b, ADV-INF-004; E12's increment 3 design note §42)
    ///   set the hero's Visions or Disguise level for the day to the mastery: a recast overwrites,
    ///   a lower one lowers (the original's cast writes the level, VCMI's `INDEPENDENT_MAX` not
    ///   followed); no event of their own (told after the command as `DaySpellsChanged`).
    /// - **View Earth** and **View Air** (E12 T34b, ADV-INF-010, ADV-INF-011; increment 3's
    ///   design note §48): no state changed; [`crate::AdventureEventKind::WorldViewed`] to the
    ///   caster's owner alone, whose teller builds the view ([`Self::world_view`]).
    ///
    /// # Errors
    ///
    /// A [`CastFailure`] for a charged failure: the cast stays accepted (the game spends its
    /// points and tells `CastFailed`), nothing changed but a target's reveal and, for Dimension
    /// Door, its points and its casts of the day.
    // rule: ADV-SPL-003, ADV-SPL-004, ADV-SPL-005, ADV-SPL-006, ADV-SPL-009, TWN-TPT-003
    // rule: ADV-INF-004, ADV-INF-010, ADV-INF-011
    pub fn apply_cast<S: Sink>(
        &mut self,
        (core, part, heroes): (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (player, hero): (PlayerId, HeroId),
        cast: Cast,
        draws: &mut Rng,
        sink: &mut S,
    ) -> Result<(), CastFailure> {
        let mut spells = self.day_spells(hero);
        match cast.effect {
            AdventureSpell::SummonBoat => {
                return self.summon_boat((core, part), (player, hero), cast, draws, sink);
            }
            AdventureSpell::ScuttleBoat => {
                return self.scuttle_boat((core, part), player, cast, draws, sink);
            }
            AdventureSpell::DimensionDoor => {
                return self.dimension_door((core, part, heroes), (player, hero), cast, sink);
            }
            AdventureSpell::TownPortal => {
                self.town_portal((core, part, heroes), (player, hero), cast, sink);
                return Ok(());
            }
            AdventureSpell::Fly => spells.fly = Some(cast.mastery),
            AdventureSpell::WaterWalk => spells.water_walk = Some(cast.mastery),
            AdventureSpell::Visions => spells.visions = Some(cast.mastery),
            AdventureSpell::Disguise => spells.disguise = Some(cast.mastery),
            // Increment 3's design note §48: View Earth and View Air change no adventure state;
            // the view is built where the event is told (E12 decision 76).
            AdventureSpell::ViewEarth | AdventureSpell::ViewAir => {
                sink.emit(AdventureEvent {
                    kind: AdventureEventKind::WorldViewed {
                        hero,
                        effect: cast.effect,
                        mastery: cast.mastery,
                    },
                    seen_by: Viewers::NONE.with(player),
                });
                return Ok(());
            }
        }
        self.set_day_spells(hero, spells);
        Ok(())
    }

    /// The new day clears every hero's day spells (ADV-SPL-002; increment 15's design note §12,
    /// the original's `new_day` 0x4C7FE0 over all its hero records, survey `E08-spells.md` §4.3):
    /// the block goes, whoever holds it (a hero on the map, in a garrison or off the map), the
    /// Visions and Disguise levels too (ADV-INF-004: +0x129 and +0x10E to −1 there).
    // rule: ADV-SPL-002, ADV-INF-004
    pub(super) fn clear_day_spells(&mut self) {
        self.day_spells = None;
    }

    /// A boarding clears the hero's Fly and Water Walk (ADV-SPL-002; the original's
    /// `hero_boards_boat` 0x4A1010 sets +0x112 and +0x116 to −1, survey `E08-spells.md` §4.3;
    /// batch E15's E15-11) and keeps the rest (its door's casts, its Visions and Disguise
    /// levels, ADV-INF-004); a landing keeps Water Walk's level a cast aboard set (A-49).
    // rule: ADV-SPL-002, ADV-INF-004
    pub(super) fn board_day_spells(&mut self, hero: HeroId) {
        let spells = self.day_spells(hero);
        if spells.fly.is_some() || spells.water_walk.is_some() {
            self.set_day_spells(
                hero,
                DaySpells {
                    fly: None,
                    water_walk: None,
                    ..spells
                },
            );
        }
    }
}
