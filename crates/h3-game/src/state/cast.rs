//! A cast on the adventure map (GAM-SPL-001, ADV-SPL-001; E08 T142a, increment 15's design note
//! §14, ADR-0017 point 1): the game's checks in the original's order, the adventure's half
//! ([`h3_adventure::AdventureState::apply_cast`], its draws from the caster's player's stream
//! since E08 T143a), then the spell points. The game holds what the
//! adventure lacks: the hero's details (its spells, masteries and points) and the battle part's
//! battlefields, whose special ground under the hero raises a mastery or limits a spell's level
//! (ADR-0015 point 2, ADR-0013 point 17).

use alloc::vec::Vec;

use h3_adventure::{AdventureSpell, Cast, CastFailure, Pos};
use h3_content::SpellId;
use h3_content_battle::{Battlefield, MAX_MASTERY, SpellEffect};
use h3_contracts::{BattleHero, HeroId, PlayerId};
use h3_heroes::{HeroChange, HeroDetails, MapSpell, SchoolRaise, can_cast_on_map, map_spells};

use super::GameState;
use crate::command::{AdventureSink, GameCommand, GameCommandError, GameEvent, MapCastError, Sink};
use crate::{GameRuleset, town};

/// A cast the game accepted (GAM-SPL-001): the adventure's cast (the spell's behaviour, the
/// mastery on the hero's ground, the target) and the spell points it costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MapCast {
    pub(crate) cast: Cast,
    pub(crate) cost: u16,
    /// The original computer's Town Portal (TWN-TPT-004, `town::travel::computer_portal`): its
    /// destination's entrance and the movement points it takes; none for every other cast.
    pub(crate) jump: Option<(Pos, u32)>,
}

impl GameState {
    /// Checks `player`'s cast of `spell` by its hero `hero` at `target` as [`Self::cast`] would
    /// make it (GAM-SPL-001; increment 15's design note §14, E08 decision 414), in order:
    ///
    /// 1. the hero one of the player's heroes on the map ([`MapCastError::NotYourHero`]);
    /// 2. the spell castable by it (`h3_heroes::can_cast_on_map`: among its available spells,
    ///    worn scrolls included, no book test, D-79);
    /// 3. a behaviour the adventure part binds to the spell
    ///    ([`h3_adventure::AdventureRuleset::adventure_spell`]; the four information spells
    ///    bound since E12 T28a, Visions and Disguise cast since E12 T28b, View Earth and View Air
    ///    since E12 T34b);
    /// 4. a target exactly for Scuttle Boat and Dimension Door and, since E09 T78, for Town
    ///    Portal from Advanced (its town's entrance; `h3_adventure::AdventureSpell::targets_at` at
    ///    the mastery on the hero's ground, TWN-TPT-002);
    /// 5. the cost (`h3_heroes::map_spell_cost` at the mastery on the hero's tile's ground: the
    ///    special ground's battlefield raises its `expert_schools` to Expert, ADR-0013 point 17)
    ///    against the spell points (the original's book tests them first, survey `E08-spells.md`
    ///    §4.1);
    /// 6. the ground: the special ground's highest spell level (Cursed Ground's 1, BAT-TER-004's
    ///    data) not below the spell's level, then no anti-magic garrison under the hero
    ///    (ADV-GAR-005: in or on one; since E12 T38 not asked of the original computer's Dimension
    ///    Door, [`Self::computer_door`]);
    /// 7. the adventure's own test ([`h3_adventure::AdventureState::check_cast`]).
    ///
    /// Since E09 T92c the original computer's Town Portal ([`town::travel::computer_portal`],
    /// TWN-TPT-004) after the tests 1 to 4 takes the cost's (5), skips the ground (6) and takes
    /// the adventure's test in that form
    /// ([`h3_adventure::AdventureState::check_computer_portal`]); its cost and points at the
    /// mastery on the destination's entrance ([`Self::check_jump`]).
    ///
    /// Batch E15 saw the ground's and the garrison's refusals free (E15-4) and Magic Plains'
    /// raise (E15-5). Nothing changes.
    // rule: GAM-SPL-001, ADV-SPL-001
    pub(crate) fn check_cast(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        (hero, spell, target): (HeroId, SpellId, Option<Pos>),
    ) -> Result<MapCast, MapCastError> {
        let (core, part) = (rules.core(), rules.adventure());
        let (pos, details, ground) = self.caster_on(rules, player, hero)?;
        let (effect, mastery, cost) = Self::spell_known(rules, details, ground, spell)?;
        if effect.targets_at(mastery) != target.is_some() {
            return Err(MapCastError::Target);
        }
        let cast = Cast {
            spell,
            effect,
            mastery,
            target,
        };
        if effect == AdventureSpell::TownPortal
            && town::travel::computer_portal(self, rules, player)
        {
            return self.check_jump(rules, (player, hero), (details, cast), cost);
        }
        let door = self.computer_door(rules, player, effect);
        self.cast_frame(rules, (pos, details.mana, ground), (spell, cost), door)?;
        self.adventure
            .check_cast((core, part), &self.heroes, (player, hero), cast)
            .map_err(MapCastError::Adventure)?;
        Ok(MapCast {
            cast,
            cost,
            jump: None,
        })
    }

    /// The test 1 of [`Self::check_cast`] (the hero `player`'s on the map), with its tile, its
    /// details and the special ground under it.
    fn caster_on<'r>(
        &self,
        rules: &'r GameRuleset,
        player: PlayerId,
        hero: HeroId,
    ) -> Result<(Pos, &HeroDetails, Option<&'r Battlefield>), MapCastError> {
        let (pos, details) = self.caster(player, hero)?;
        Ok((pos, details, self.ground_of(rules, pos)))
    }

    /// The tests 2 and 3 of [`Self::check_cast`] of `spell` by a hero of `details` on `ground`:
    /// the spell's behaviour, the hero's mastery and its cost there.
    fn spell_known(
        rules: &GameRuleset,
        details: &HeroDetails,
        ground: Option<&Battlefield>,
        spell: SpellId,
    ) -> Result<(AdventureSpell, u8, u16), MapCastError> {
        let (core, part) = (rules.core(), rules.adventure());
        if can_cast_on_map(details, core, spell) != Ok(true) {
            return Err(MapCastError::Unknown(spell));
        }
        // E08 T144a1: the mastery and the cost as the listing derives them
        // (`h3_heroes::map_spells`: `spell_masteries_on`'s and `map_spell_cost`'s answers).
        let known = map_spells(details, core, &[spell], raise_of(ground));
        let (mastery, cost) = known
            .first()
            .map_or((0, u16::MAX), |known| (known.mastery, known.cost));
        let effect = part
            .adventure_spell(spell)
            .ok_or(MapCastError::NotOnMap(spell))?;
        Ok((effect, mastery, cost))
    }

    /// [`Self::check_cast`]'s tests of a cast of `spell` with a target by `player`'s hero `hero`
    /// but the target's own (E24 M6 T5f2, design note `E24-design-m6.md` §6.30;
    /// `crate::cast_target_refusal`): the tests 1 to 6 with a target (a spell that names none at
    /// the hero's mastery [`MapCastError::Target`]), then the adventure's of the hero
    /// ([`h3_adventure::AdventureState::check_cast_ready`]: Dimension Door's points and casts of
    /// the day, Town Portal's points, towns and boat), in the original's order: what it refuses
    /// before its target dialog or its town list opens. A human's (the original computer's Town
    /// Portal, [`Self::check_jump`], names its own target), Dimension Door in the seat's form
    /// ([`Self::computer_door`], E12 T38).
    ///
    /// # Errors
    ///
    /// The [`MapCastError`] of the first such test the cast fails.
    // rule: GAM-SPL-001
    pub(crate) fn check_cast_ready(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        (hero, spell): (HeroId, SpellId),
    ) -> Result<(), MapCastError> {
        let (pos, details, ground) = self.caster_on(rules, player, hero)?;
        let (effect, mastery, cost) = Self::spell_known(rules, details, ground, spell)?;
        if !effect.targets_at(mastery) {
            return Err(MapCastError::Target);
        }
        let door = self.computer_door(rules, player, effect);
        self.cast_frame(rules, (pos, details.mana, ground), (spell, cost), door)?;
        let cast = Cast {
            spell,
            effect,
            mastery,
            target: None,
        };
        let parts = (rules.core(), rules.adventure());
        self.adventure
            .check_cast_ready(parts, (player, hero), cast)
            .map_err(MapCastError::Adventure)
    }

    /// The original computer's Town Portal as [`Self::check_cast`] checks it after its tests 1
    /// to 4 (TWN-TPT-004; E09 T92c, `TWN-QUIRK-38`), the hero's details `details`, `cast` at the
    /// mastery on its tile and `cost` there: the cost within the spell points
    /// ([`MapCastError::SpellPoints`]: the book's test kept, which the plan's own, the cost plus 20,
    /// 0x56B074..0x56B09F, always passes), **no ground test** (the walk makes none), then the
    /// adventure's ([`h3_adventure::AdventureState::check_computer_portal`]: the owner's own
    /// towns, below Advanced the nearest on the hero's level, no points minimum). Accepted, its
    /// cost and its points are those at the mastery on the **destination's** entrance (the walk
    /// reads both after `hero_relocate`: `hero_spell_cost` 0x430502, `hero_spell_mastery`
    /// 0x43051B; the part's `portal_points` there, 300, 200 at Expert), so a ground there that
    /// raises the school (Magic Plains) lowers both.
    // rule: TWN-TPT-004
    fn check_jump(
        &self,
        rules: &GameRuleset,
        (player, hero): (PlayerId, HeroId),
        (details, cast): (&HeroDetails, Cast),
        cost: u16,
    ) -> Result<MapCast, MapCastError> {
        if cost > details.mana {
            return Err(MapCastError::SpellPoints);
        }
        let (_, to) = self
            .adventure
            .check_computer_portal((player, hero), (cast.mastery, cast.target))
            .map_err(MapCastError::Adventure)?;
        let raise = raise_of(self.ground_of(rules, to));
        let there = map_spells(details, rules.core(), &[cast.spell], raise);
        // The hero may cast the spell (`check_cast`'s second test): the list holds it.
        let (mastery, cost) = there
            .first()
            .map_or((cast.mastery, cost), |known| (known.mastery, known.cost));
        let spells = rules.adventure().params().spells();
        let points = spells.map_or(0, |params| {
            params.portal_points[usize::from(mastery.min(MAX_MASTERY))]
        });
        Ok(MapCast {
            cast,
            cost,
            jump: Some((to, points)),
        })
    }

    /// The first test of [`Self::check_cast`]: `hero` one of `player`'s heroes on the map, with
    /// its tile and details.
    fn caster(&self, player: PlayerId, hero: HeroId) -> Result<(Pos, &HeroDetails), MapCastError> {
        // Every hero on the map is in the store (GAM-HER-001).
        self.adventure
            .hero(hero)
            .filter(|on| on.owner == player)
            .and_then(|on| {
                let details = self.heroes.get(usize::from(hero.raw()));
                details.map(|details| (on.pos, &**details))
            })
            .ok_or(MapCastError::NotYourHero(hero))
    }

    /// Whether a cast of `effect` by `player`'s hero is the original computer's Dimension Door
    /// (ADV-SPL-007, `ADV-QUIRK-92`; E12 T38, design note `E12-design.md` §58), in the shape of
    /// [`town::travel::computer_portal`]: the seat's mark and AI-QUIRK-1's flag, the adventure's
    /// own test ([`h3_adventure::AdventureState::computer_door`]), which there asks for no
    /// movement points and takes none, and here leaves out the anti-magic garrison's test alone:
    /// `ai_walk_dimension_door` 0x430AB0 tests Cursed Ground and no other ground.
    // rule: ADV-SPL-007
    fn computer_door(&self, rules: &GameRuleset, player: PlayerId, effect: AdventureSpell) -> bool {
        effect == AdventureSpell::DimensionDoor
            && self.adventure.computer_door(rules.core(), player)
    }

    /// The tests 5 and 6 of [`Self::check_cast`] of a cast of `spell` for `cost` by a hero on
    /// `pos` with `mana` spell points and `ground` under it: the cost against the points, then
    /// the ground's highest spell level and, but for the original computer's Dimension Door
    /// (`door`, [`Self::computer_door`]), the anti-magic garrison.
    fn cast_frame(
        &self,
        rules: &GameRuleset,
        (pos, mana, ground): (Pos, u16, Option<&Battlefield>),
        (spell, cost): (SpellId, u16),
        door: bool,
    ) -> Result<(), MapCastError> {
        if cost > mana {
            return Err(MapCastError::SpellPoints);
        }
        let level = rules.core().spell(spell).map_or(u8::MAX, |s| s.level);
        if ground.is_some_and(|field| level > field.max_spell_level) {
            return Err(MapCastError::Ground);
        }
        if !door && self.adventure.anti_magic(rules.adventure(), pos) {
            return Err(MapCastError::AntiMagic);
        }
        Ok(())
    }

    /// The casts without a target `player` may make now, as [`Self::check_cast`] accepts them
    /// (GAM-SPL-001; E08 T144a1, increment 15's design note §17, E08 decision 422): for each of
    /// its heroes on the map in its list's order (GAM-HER-003), each spell the adventure part
    /// binds without a target at the mastery on its ground that the hero may cast (Summon Boat,
    /// Fly, Water Walk, and since E09 T78 Town Portal below Advanced), in the part's order (the
    /// core's spell order). Scuttle Boat, Dimension Door and Town Portal from Advanced are given
    /// per hero by their targets ([`Self::cast_targets`], `crate::legal_cast_targets`), as the
    /// moves are.
    /// Each call runs on every step of a random game, so a hero is first tested by the ruleset's
    /// sources of the bound spells, without validating its details
    /// (`h3_heroes::SpellSources::may_have`), and only a possible caster's spells are derived,
    /// once (`h3_heroes::map_spells`).
    // rule: GAM-SPL-001
    pub(crate) fn legal_casts(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        listed: &mut Vec<GameCommand>,
    ) {
        let (core, part) = (rules.core(), rules.adventure());
        let sources = part.cast_sources();
        // The heroes of the store are those on the map (GAM-HER-001); the key of the player's
        // list (`hero_list`'s, unique by the id).
        let mut casters: Vec<(u32, HeroId)> = self
            .adventure
            .heroes()
            .iter()
            .filter(|on| on.owner == player)
            .filter(|on| {
                let details = self.heroes.get(usize::from(on.id.raw()));
                details.is_some_and(|details| sources.may_have(details))
            })
            .map(|on| (on.listed, on.id))
            .collect();
        if casters.is_empty() {
            return;
        }
        let _ = h3_kernel::order::sort_by_unique_key(&mut casters, |&(place, id)| (place, id));
        // Each a hero of the player's on the map (above).
        let casters = casters
            .into_iter()
            .filter_map(|(_, hero)| self.caster(player, hero).ok().map(|c| (hero, c)));
        for (hero, (pos, details)) in casters {
            let ground = self.ground_of(rules, pos);
            let known = map_spells(details, core, sources.spells(), raise_of(ground));
            // The sources' spells are the part's cast without a target at some mastery (E09
            // T78: Town Portal's from Advanced names one).
            let untargeted = known
                .into_iter()
                .filter_map(|known| part.adventure_spell(known.spell).map(|e| (known, e)))
                .filter(|(known, effect)| !effect.targets_at(known.mastery));
            for (
                MapSpell {
                    spell,
                    mastery,
                    cost,
                },
                effect,
            ) in untargeted
            {
                let frame = (pos, details.mana, ground);
                let cast = Cast {
                    spell,
                    effect,
                    mastery,
                    target: None,
                };
                let parts = (core, part);
                // TWN-TPT-004: the original computer's Town Portal checked whole in its form.
                let accepted = if effect == AdventureSpell::TownPortal
                    && town::travel::computer_portal(self, rules, player)
                {
                    self.check_cast(rules, player, (hero, spell, None)).is_ok()
                } else {
                    self.cast_frame(rules, frame, (spell, cost), false).is_ok()
                        && self
                            .adventure
                            .check_cast(parts, &self.heroes, (player, hero), cast)
                            .is_ok()
                };
                if accepted {
                    listed.push(GameCommand::Cast {
                        hero,
                        spell,
                        target: None,
                    });
                }
            }
        }
    }

    /// The spells in the book of `player`'s hero `hero`, on the map or in a garrison of the
    /// player's towns, each with its mastery and its cost on the ground under the hero, as the
    /// original's book shows them on the adventure map (GAM-SPL-002; E24 M6 T5b, the user's
    /// choice: asked as the book opens, `h3-protocol`'s `GameQuery::Book`): its available spells
    /// (HER-SPL-002: learned, a worn scroll's, an artifact's grant), combat and adventure spells
    /// alike, in spell order, each at its mastery on that ground (HER-SPL-003: a special ground's
    /// `expert_schools` at Expert) and its map cost there (HER-SPL-008), as a cast takes them
    /// ([`h3_heroes::map_spells`]); since E24 M6 T5c1 a damage spell with the damage its
    /// description names ([`BookSpell::damage`]). The original's book reads the hero's
    /// `hero_spell_mastery` 0x4E5080 and `hero_spell_cost` 0x4E5240 with the field under it
    /// (`adventure_cast_open` 0x41C2F0 passes it to `spell_book_dialog` 0x59BDF0). Since E24 M7 T9
    /// an ally's garrison hero's too while a hero of the player's visits its town (TWN-VEW-009: the
    /// book its hero screen opens). None for any other hero not the player's there; at any time, as the book
    /// opens outside a turn too.
    // rule: GAM-SPL-002, TWN-VEW-009
    #[must_use]
    pub fn book_spells(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        hero: HeroId,
    ) -> Option<Vec<BookSpell>> {
        let adventure = &self.adventure;
        let held = adventure.town_heroes().iter().map(|(_, on)| on);
        let on = (adventure.heroes().iter().chain(held))
            .find(|on| on.id == hero && on.owner == player)
            .or_else(|| town::screen::shown_ally(self, player, hero))?;
        let core = rules.core();
        let every: Vec<SpellId> = (0..core.spells().len())
            .filter_map(SpellId::from_index)
            .collect();
        let raise = raise_of(self.ground_of(rules, on.pos));
        let caster = self.battle_hero(rules, hero);
        // Every hero on the map or in a garrison is in the store (GAM-HER-001).
        self.heroes.get(usize::from(hero.raw())).map(|details| {
            let book = map_spells(details, core, &every, raise).into_iter();
            book.map(|s| BookSpell::of(rules, caster.as_ref(), s))
                .collect()
        })
    }

    /// The targets at which `player`'s hero `hero` may cast `spell` now, Scuttle Boat or
    /// Dimension Door in the window's row order, since E09 T78 Town Portal's destinations from
    /// Advanced in town order (TWN-TPT-002): exactly those [`Self::check_cast`] accepts
    /// (GAM-SPL-001; E08 T144a1, decision 422; a charged failure too: under `strict-fixed` the
    /// door's and the scuttle's hidden tiles, under `faithful` the door's wrong kind, increment
    /// 15's design note §11), the hero's and the cast's own tests made once
    /// ([`h3_adventure::AdventureState::cast_targets`]). None for a spell without a target at the
    /// mastery on the hero's ground (Town Portal's below Advanced), one the hero may not cast
    /// there, or a hero not `player`'s on the map.
    // rule: GAM-SPL-001
    pub(crate) fn cast_targets(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        (hero, spell): (HeroId, SpellId),
    ) -> Vec<Pos> {
        let (core, part) = (rules.core(), rules.adventure());
        let mut targets = Vec::new();
        let Ok((pos, details)) = self.caster(player, hero) else {
            return targets;
        };
        let Some(effect) = part.adventure_spell(spell).filter(|e| e.targets()) else {
            return targets;
        };
        // E08 T144a2: the env asks every hero on every step, so whether the hero may cast the
        // spell comes first, by the ruleset's sources (as the listing's pre-test), then its
        // spells, and only then its ground (a search of its tile's objects): a ground raises a
        // mastery, never makes a spell castable (HER-SPL-003).
        if !part.target_sources().may_have(details) {
            return targets;
        }
        let plain = map_spells(details, core, &[spell], SchoolRaise::None);
        let Some(&first) = plain.first() else {
            return targets;
        };
        let ground = self.ground_of(rules, pos);
        let MapSpell { mastery, cost, .. } = match ground {
            None => first,
            // The same spell, raised.
            Some(_) => map_spells(details, core, &[spell], raise_of(ground))
                .first()
                .copied()
                .unwrap_or(first),
        };
        if !effect.targets_at(mastery) {
            return targets;
        }
        // TWN-TPT-004: the original computer's Town Portal in its form, its cost tested and no
        // ground ([`Self::check_jump`]).
        if effect == AdventureSpell::TownPortal
            && town::travel::computer_portal(self, rules, player)
        {
            if cost <= details.mana {
                (self.adventure).computer_portal_targets((player, hero), |t| targets.push(t));
            }
            return targets;
        }
        let door = self.computer_door(rules, player, effect);
        if self
            .cast_frame(rules, (pos, details.mana, ground), (spell, cost), door)
            .is_err()
        {
            return targets;
        }
        let cast = Cast {
            spell,
            effect,
            mastery,
            target: None,
        };
        let parts = (core, part);
        self.adventure
            .cast_targets(parts, (player, hero), cast, |t| targets.push(t));
        targets
    }

    /// `player`'s cast of `spell` by its hero `hero` at `target` (GAM-SPL-001; increment 15's
    /// design note §14), checked whole first ([`Self::check_cast`]): the game tells
    /// [`GameEvent::SpellCast`] to the owner, the adventure makes its effect
    /// ([`h3_adventure::AdventureState::apply_cast`]: since E08 T143a Summon Boat's and Scuttle
    /// Boat's chance drawn from `player`'s stream, ADR-0017 point 4, and their boats' events;
    /// since E08 T143b Dimension Door's arrival with its movement points, none in the original
    /// computer's form, [`Self::computer_door`], since E12 T38), a charged failure is
    /// told as [`GameEvent::CastFailed`], and the hero's spell points are set
    /// to the points less the cost, at least 0, in every accepted case (`HeroChange::
    /// SetSpellPoints`, its `HeroChanged`; the original's `hero_spend_mana`) but Summon Boat's
    /// [`CastFailure::NoBoat`], free after its draw (MCL-Q216: the original's GENRLTXT 336 spends
    /// nothing; its `SpellCast` still names the cost the spell would have spent); since E09 T78
    /// Town Portal's arrival in the game after that, its town's learning and goal 10's test
    /// ([`town::travel::portal_arrival`], TWN-TPT-003); since E09 T92c the original computer's in
    /// its form ([`town::travel::computer_portal`], TWN-TPT-004:
    /// [`h3_adventure::AdventureState::computer_portal`]'s jump with the points at the mastery on
    /// the destination, the cost there, no arrival). The changed day spells are told after the
    /// command (`DaySpellsChanged`).
    ///
    /// # Errors
    ///
    /// [`GameCommandError::Cast`] with the first test the cast fails; nothing changed.
    // rule: GAM-SPL-001
    pub(crate) fn cast<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        (hero, spell, target): (HeroId, SpellId, Option<Pos>),
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let cast = self
            .check_cast(rules, player, (hero, spell, target))
            .map_err(GameCommandError::Cast)?;
        let (core, part) = (rules.core(), rules.adventure());
        let MapCast { cast, cost, jump } = cast;
        sink.emit(GameEvent::SpellCast {
            player,
            hero,
            spell,
            mastery: cast.mastery,
            cost,
        });
        let (adventure, heroes, draws) = self.adventure_for(player);
        let sink_of = &mut AdventureSink(&mut *sink);
        let made = match jump {
            // TWN-TPT-004: the original computer's jump, never a failure.
            Some((to, points)) => {
                adventure.computer_portal((core, part, heroes), (hero, to, points), sink_of);
                Ok(())
            }
            None => {
                adventure.apply_cast((core, part, heroes), (player, hero), cast, draws, sink_of)
            }
        };
        if let Err(reason) = made {
            sink.emit(GameEvent::CastFailed {
                player,
                hero,
                spell,
                reason,
            });
            // Summon Boat with no boat to bring is free after its draw (MCL-Q216, the user's:
            // `summon_boat_cast` 0x41C8A0 shows GENRLTXT 336 and returns at 0x41CD24 with no
            // `hero_spend_mana`, from 0x41CC00 at None and Basic, 0x41CC27 from Advanced).
            if reason == CastFailure::NoBoat {
                return Ok(());
            }
        }
        let points = self
            .heroes
            .get(usize::from(hero.raw()))
            .map_or(0, |details| details.mana.saturating_sub(cost));
        self.change_hero(
            core,
            hero,
            Some(player),
            HeroChange::SetSpellPoints(points),
            sink,
        );
        // TWN-TPT-004: the original computer's jump makes no arrival.
        if cast.effect == AdventureSpell::TownPortal && jump.is_none() {
            town::travel::portal_arrival(self, rules, (player, hero), sink);
        }
        Ok(())
    }

    /// The battlefield of the special ground on `pos`, if one lies there and the battle part has
    /// it (ADV-GRD-001: [`h3_adventure::AdventureState::special_ground`]).
    fn ground_of<'r>(&self, rules: &'r GameRuleset, pos: Pos) -> Option<&'r Battlefield> {
        let battle = rules.battle();
        self.adventure
            .special_ground(rules.adventure(), pos)
            .and_then(|key| battle.battlefield_by_key(key.as_str()))
            .and_then(|id| battle.battlefield(id))
    }
}

/// The raise of the special ground `ground`, if any: its battlefield's `expert_schools` at Expert
/// (ADR-0013 point 17).
fn raise_of(ground: Option<&Battlefield>) -> SchoolRaise {
    ground.map_or(SchoolRaise::None, |field| {
        SchoolRaise::Schools(field.expert_schools.iter().copied().collect())
    })
}

/// A spell in the book of a player's hero on the adventure map ([`GameState::book_spells`],
/// GAM-SPL-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookSpell {
    /// The spell.
    pub spell: SpellId,
    /// The hero's mastery of it on the ground under the hero, 0 (none) to 3 (Expert):
    /// [`MapSpell::mastery`].
    pub mastery: u8,
    /// Its spell points there: [`MapSpell::cost`].
    pub cost: u16,
    /// For a spell with a damage effect, the damage its description in the book names (E24 M6
    /// T5c1, the user's choice of the engine's over the client's: the original's
    /// `spell_book_text` 0x59BAA0 appends GENRLTXT 344 with it for the hero): the hero's power
    /// held to 1-99 as the book reads it (+0x478 as a signed byte: at most 99, at least 1) × the
    /// spell's power factor + its effect at the mastery (BAT-MAG-004's value), after the hero's
    /// bonuses without a target (`h3_battle::caster_damage`: Sorcery and the best Orb among the
    /// spell's schools, 0x4E5760 given no stack). `None` for any other spell; saturates.
    pub damage: Option<u32>,
}

impl BookSpell {
    /// `spell` of the book of the hero whose battle record is `caster` (none for a hero whose
    /// details do not derive: no damage then, which no hero of a valid game meets).
    // rule: GAM-SPL-002
    fn of(rules: &GameRuleset, caster: Option<&BattleHero>, spell: MapSpell) -> Self {
        let battle = rules.battle();
        let damage = (caster.zip(battle.spell(spell.spell)))
            .filter(|(_, row)| row.magic.effects.contains(&SpellEffect::Damage))
            .and_then(|(hero, row)| {
                let power = u64::from(hero.power.clamp(1, 99));
                let effect = row.effect[usize::from(spell.mastery.min(MAX_MASTERY))];
                let value = power * u64::from(row.power) + u64::from(effect);
                h3_battle::caster_damage(battle, hero, spell.spell, value)
            })
            .map(|damage| u32::try_from(damage).unwrap_or(u32::MAX));
        Self {
            spell: spell.spell,
            mastery: spell.mastery,
            cost: spell.cost,
            damage,
        }
    }
}
