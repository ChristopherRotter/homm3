//! The guarded piles' visits (ADV-PIK-004, E08 T21a; survey `E08-battles.md` §5.1, the original's
//! `visit_guarded_resource`, 0x4A4780): a pile whose guards still stand asks its question (a
//! [`OfferKind::Fight`] offer) or fights at once; once they are beaten it is picked up as any pile.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::{ArmyStack, HeroId};
use h3_heroes::HeroDetails;

use super::AdventureState;
use crate::command::{AdventureOutcome, Defender, Offer, OfferKind, Sink};
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId};
use crate::setup::Pos;

impl AdventureState {
    /// The guards of the pile at object index `index` as they stand (ADV-PIK-004, E08 T21a): the
    /// stacks a battle they survived left ([`Self::army_left`]: none after a draw), else the map's;
    /// empty for a pile without guards (and every other object).
    pub fn guards_left(&self, index: usize) -> &[ArmyStack] {
        let guards = self.object_at(index).guards.as_ref();
        match (guards, self.army_left(index)) {
            (Some(_), Some(left)) => left,
            (Some(guards), None) => &guards.army,
            (None, _) => &[],
        }
    }

    /// The first stack of the guards standing at the artifact or Spell Scroll a guards' question
    /// `offer` names (ADV-PIK-007; E24 M8 T3b, MCL-Q84 (a)): what the original's question names
    /// when the object has no text of its own (`visit_guarded_artifact` 0x49F070: GENRLTXT 421,
    /// the stack's size word and its creature), the stack of the lowest slot of those a battle
    /// left or the map's. None for another offer or object (a pile's, a mine's and a bank's
    /// questions name no guards), and with none standing. The object is told by its kind (E31
    /// T6e4b1): an artifact or a scroll asks only while it carries one ([`Self::visit_artifact`]
    /// takes one that carries none off the map unasked), and a player's world, whose artifacts
    /// carry none (`world/contents.rs`), keeps the question's guards.
    // rule: ADV-PIK-007
    pub fn question_guards(&self, part: &AdventureRuleset, offer: &Offer) -> Option<ArmyStack> {
        if offer.kind != OfferKind::Fight {
            return None;
        }
        let index = self.offer_object(offer)?;
        let kind = (self.object_at(index).object_type)
            .and_then(|id| part.object_type(id))
            .map(|ty| &ty.kind);
        if !matches!(kind, Some(ObjectKind::Artifact { .. } | ObjectKind::Scroll)) {
            return None;
        }
        self.guards_left(index)
            .iter()
            .min_by_key(|s| s.slot)
            .copied()
    }

    /// The visit of the pile at object index `index`, of type `object_type`, by the hero `hero`
    /// (ADV-PIK-001, ADV-PIK-003, ADV-PIK-004; the original's `visit_resource_pile`, 0x4A4BE0,
    /// and `visit_guarded_resource`, 0x4A4780): while its guards stand, the question
    /// ([`OfferKind::Fight`], named by type and anchor) when its message asks one, else the
    /// battle at once ([`Self::fight_or_pick`]); without guards standing, the pickup.
    // rule: ADV-PIK-004
    pub(super) fn visit_pile<S: Sink>(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        hero: HeroId,
        (index, object_type): (usize, ObjectTypeId),
        sink: &mut S,
    ) -> AdventureOutcome {
        let object = self.object_at(index);
        let asks = object.guards.as_ref().is_some_and(|guards| guards.question);
        if asks && !self.guards_left(index).is_empty() {
            return AdventureOutcome {
                offer: Some(Offer {
                    hero,
                    object_type,
                    anchor: object.anchor,
                    kind: OfferKind::Fight,
                }),
                ..AdventureOutcome::default()
            };
        }
        self.fight_or_pick(core, part, hero, (index, object_type), sink)
    }

    /// The pile at object index `index` fought for or picked up by the hero `hero` (ADV-PIK-004):
    /// while its guards stand, the battle the game opens at once ([`Self::guards_battle`]); else
    /// the pickup ([`Self::pick_up`]: a pile's contents are the gains, an artifact or a scroll the
    /// hero's) and it leaves the map (ADV-OBJ-005). An accepted question comes here too (the
    /// guards a battle of another player's left, or none after a draw, are what it meets).
    // rule: ADV-PIK-001, ADV-PIK-003, ADV-PIK-004, ADV-OBJ-005
    pub(super) fn fight_or_pick<S: Sink>(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        hero: HeroId,
        (index, object_type): (usize, ObjectTypeId),
        sink: &mut S,
    ) -> AdventureOutcome {
        if self.guards_left(index).is_empty() {
            return self.pick_up(core, hero, (index, object_type), sink);
        }
        self.guards_battle(part, hero, index)
    }

    /// The battle against the guards of the object at index `index` as they stand (ADV-PIK-004;
    /// since E08 T62b1 Pandora's Box's too, ADV-PIK-013): the hero `hero`'s side attacking as it
    /// stands, the guards' stacks defending unsplit and unowned, fought at the object's tile
    /// ([`Self::pile_tile`], [`Self::battle_ground`]; the original passes the visited tile and
    /// the map's army to the battle, 0x4A4886); none when the hero is not on the map.
    // rule: ADV-PIK-004
    pub(super) fn guards_battle(
        &self,
        part: &AdventureRuleset,
        hero: HeroId,
        index: usize,
    ) -> AdventureOutcome {
        let army = self.guards_left(index).to_vec();
        let battle = self
            .hero(hero)
            .zip(self.pile_tile(index))
            .map(|(attacker, tile)| {
                self.battle_at(part, attacker, Defender::Guards { army }, tile)
            });
        AdventureOutcome {
            battle,
            ..AdventureOutcome::default()
        }
    }

    /// The tile the pile at object index `index` is visited from: its first visitable tile on the
    /// map, in its mask's order (a pile's template has one; Pandora's Box's and the Pyramid's
    /// too).
    pub(super) fn pile_tile(&self, index: usize) -> Option<Pos> {
        let object = self.object_at(index);
        object
            .visitable
            .offsets()
            .find_map(|(column, row)| self.map.offset_pos(object.anchor, column, row))
    }

    /// Applies the end of a battle no player's hero defended, fought by the visitor's hero `hero`
    /// at `tile` (ADR-0017 point 11), by the object visited there: a wandering monster's
    /// ([`Self::end_monster_battle`], ADV-MON-010), a mine's guards' (ADV-MIN-002, E08 T84a: a
    /// neutral one's or its owner's side, [`Self::end_mine_battle`]), a guarded object's
    /// (ADV-PIK-004, E08 T21a; an
    /// artifact's or a scroll's since T62a, ADV-PIK-007, ADV-PIK-008; Pandora's Box's since
    /// T62b1, ADV-PIK-013) or the Pyramid's (ADV-TCH-008, E08 T62b1). After the visitor's side
    /// `won` against an object's guards they are beaten for good, and what the object gives comes
    /// after the winner's levels ([`AdventureOutcome::reward_after`], GAM-DEC-007, E08 T63b:
    /// [`Self::give_won`]); else the guards' `survivors`, by slot, stay as its guards (none after
    /// a draw: the next visit picks it up, or opens the box), unseen by every player (the guards
    /// are hidden). A won Pyramid's loot and spell come after the levels too; after any other end
    /// nothing changes (its guards' losses are not kept). Else, since E08 T62b2, an event's
    /// guards' battle at its tile, where its visitor stands ([`Self::end_event_battle`],
    /// ADV-OBJ-007). A dwelling's guards' (ADV-DWL-004, E08 T95a2: [`Self::end_dwelling_battle`],
    /// the survivors kept in its week's entry). A town's garrison's (E09 T8b1, TWN-CAP-003:
    /// [`Self::end_town_battle`], a siege's without a hero). A map garrison's (ADV-GAR-002, E08
    /// T114a1: [`Self::end_garrison_battle`], the survivors kept as its army). A creature bank's
    /// (ADV-BNK-004, E08 T124b2: [`Self::end_bank_battle`], the survivors kept, the reward after
    /// the winner's levels). Infallible: nothing when none of them is at `tile`.
    // rule: ADV-PIK-004, ADV-MON-010, ADV-PIK-013, ADV-TCH-008, ADV-OBJ-007, GAM-DEC-007
    // rule: ADV-MIN-002, ADV-DWL-004, TWN-CAP-003, ADV-GAR-002, ADV-BNK-004
    pub fn end_unowned_battle<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (hero, tile): (HeroId, Pos),
        (survivors, won): (&[ArmyStack], bool),
        sink: &mut S,
    ) -> AdventureOutcome {
        let part = rules.1;
        let Some((index, object_type, ty)) = self.tile_object(part, tile) else {
            return self.end_event_battle((hero, tile), (survivors, won));
        };
        let reward = AdventureOutcome {
            reward_after: won.then_some((hero, tile)),
            ..AdventureOutcome::default()
        };
        match ty.kind {
            ObjectKind::Monster { .. } => {
                self.end_monster_battle(rules, (hero, tile), (survivors, won), sink)
            }
            ObjectKind::Mine { .. } | ObjectKind::AbandonedMine { .. } => self.end_mine_battle(
                (rules.0, part),
                (index, object_type),
                (hero, tile),
                (survivors, won),
                sink,
            ),
            ObjectKind::Pyramid(_) => reward,
            ObjectKind::Dwelling { .. } => {
                self.end_dwelling_battle(index, (hero, tile), (survivors, won))
            }
            ObjectKind::Town { .. } => self.end_town_battle(index, (hero, tile), (survivors, won)),
            ObjectKind::Garrison { .. } => {
                self.end_garrison_battle(index, (hero, tile), (survivors, won))
            }
            ObjectKind::Bank(_) => self.end_bank_battle(
                part,
                (index, object_type),
                (hero, tile),
                (survivors, won),
                sink,
            ),
            _ if self.object_at(index).guards.is_some() => {
                let left = if won { Vec::new() } else { survivors.to_vec() };
                self.army_left.set(index, Some(left));
                reward
            }
            _ => self.end_event_battle((hero, tile), (survivors, won)),
        }
    }

    /// What a won battle against the guards of the object at `tile` gives the hero `hero` after
    /// the winner's levels (GAM-DEC-007, E08 T63b; [`AdventureOutcome::reward_after`]): a mine is
    /// flagged for the hero's owner (ADV-MIN-002, E08 T84a: [`Self::flag_won`]; since E10 T10b1b
    /// told as [`AdventureOutcome::flagged_mine`]); a guarded
    /// pile, artifact or scroll is picked up ([`Self::pick_up`]: a pile's contents are the
    /// outcome's gains, an artifact or a scroll goes to the hero) or a box gives its record
    /// ([`Self::give_box`]), and it leaves the map, told to the players that see it there; a
    /// Pyramid not looted is looted and teaches its spell ([`Self::loot_pyramid`]); an event whose
    /// guards are beaten gives its record ([`Self::give_event`]); a dwelling whose guards are
    /// beaten goes on with the visit's rest, its flag and its hire question (ADV-DWL-004, E08
    /// T95a2: [`Self::dwelling_won`]); a town whose siege the hero won, at its entrance, is
    /// captured for the hero's owner (E09 T8b1, TWN-CAP-003: [`Self::town_won`],
    /// [`AdventureOutcome::capture`], which the game applies); a map garrison whose army the
    /// hero beat is flagged for the hero's owner (ADV-GAR-002, E08 T114a1: [`Self::flag_won`],
    /// the original's `garrison_set_owner` 0x4C6960 after the battle), then its exchange opens
    /// (ADV-GAR-003, E08 T114a2: [`AdventureOutcome::exchange`], the original's dialog after the
    /// flag; none for a winner no longer on the map); a creature bank gives its reward and is
    /// looted (ADV-BNK-005, E08 T124b2: [`Self::bank_won`]). Read when it is given: the levels'
    /// skills decide what the hero can receive or learn (the Pyramid's spell, E7-22; a bank's
    /// artifacts). Nothing when none of them is at `tile` any more.
    // rule: GAM-DEC-007, ADV-PIK-004, ADV-PIK-013, ADV-TCH-008, ADV-OBJ-007, ADV-MIN-002
    // rule: ADV-DWL-004, TWN-CAP-003, ADV-GAR-002, ADV-GAR-003, ADV-BNK-005
    pub fn give_won<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (hero, tile): (HeroId, Pos),
        sink: &mut S,
    ) -> AdventureOutcome {
        let (core, part, _) = rules;
        let beaten = |s: &Self, index: usize| {
            s.object_at(index).guards.is_some() && s.guards_left(index).is_empty()
        };
        if let Some(town) = self.map().town_at(tile) {
            return self.town_won(hero, town);
        }
        if let Some(mine) = self.mine_at(part, tile) {
            return AdventureOutcome {
                flagged_mine: self.flag_won((core, part), hero, mine, sink),
                ..AdventureOutcome::default()
            };
        }
        if let Some(garrison) = self.garrison_at(part, tile) {
            self.flag_won((core, part), hero, garrison, sink);
            return if self.hero(hero).is_some() {
                AdventureOutcome {
                    garrison_flagged: true,
                    ..self.exchange(hero, garrison)
                }
            } else {
                AdventureOutcome::default()
            };
        }
        match self.tile_object(part, tile) {
            Some((index, object_type, ty)) if matches!(ty.kind, ObjectKind::Pyramid(_)) => {
                if self.is_emptied(index) {
                    AdventureOutcome::default()
                } else {
                    self.loot_pyramid(rules, hero, (index, object_type), sink)
                }
            }
            Some((index, object_type, ty))
                if let ObjectKind::Dwelling { creatures, .. } = &ty.kind =>
            {
                self.dwelling_won((core, part), hero, (index, object_type), creatures, sink)
            }
            Some((index, _, ty)) if let ObjectKind::Bank(bank) = &ty.kind => {
                self.bank_won(rules, hero, (index, bank), sink)
            }
            Some((index, object_type, ty)) if beaten(self, index) => match ty.kind {
                ObjectKind::PandoraBox => self.give_box(rules, hero, (index, object_type), sink),
                _ => self.pick_up(core, hero, (index, object_type), sink),
            },
            _ => self
                .event_at(tile)
                .filter(|&index| beaten(self, index))
                .map(|index| self.give_event(rules, hero, index, sink))
                .unwrap_or_default(),
        }
    }
}
