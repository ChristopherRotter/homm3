//! Pandora's Box, the Pyramid and the reward record (E08 T62b1; increment 7's design note §11,
//! §11.1 and §11.2 in `E08-log.md`, survey `docs/rules/surveys/E08-rewards.md` §7.1, §7.2, §7.4 and
//! §7.5): the box's question, its guards' battle as a guarded pile's and its record; the
//! Pyramid's question at every visit, a looted one's luck, its battle with a second creature and
//! the spell a win gives; the record's adventure half (ADV-RWD-001), which an event gives too
//! (T62b2). The hero's half of the record is `h3_heroes::grant`'s, read against the details of the
//! game's store; the game applies the outcome.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{HeroChange, HeroDetails, can_learn_spell, grant};

use super::monsters::add_stack;
use super::rewards::changes;
use super::{AdventureState, Resolved};
use crate::command::{
    AdventureEvent, AdventureEventKind, AdventureOutcome, Defender, HeroGains, NoRoom, Offer,
    OfferKind, Sink, Viewers,
};
use crate::movement::details_of;
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId};
use crate::setup::{Holds, RewardRecord};

/// The rules a visit reads: the core, the ruleset part and the game's store of hero details.
type Rules<'a> = (&'a Ruleset, &'a AdventureRuleset, &'a [Arc<HeroDetails>]);

impl AdventureState {
    /// The question an object asks its visitor `hero` first, at every visit (Pandora's Box's,
    /// ADV-PIK-013; the Pyramid's, ADV-TCH-008): an offer of `kind` naming it by type and anchor.
    /// The original asks a human (ADVEVENT 14, 105) and the computer `ai_fight_answer` (E10);
    /// declined, nothing changes.
    // rule: ADV-PIK-013, ADV-TCH-008
    pub(super) fn ask(
        &self,
        hero: HeroId,
        (index, object_type): (usize, ObjectTypeId),
        kind: OfferKind,
    ) -> AdventureOutcome {
        AdventureOutcome {
            offer: Some(Offer {
                hero,
                object_type,
                anchor: self.object_at(index).anchor,
                kind,
            }),
            ..AdventureOutcome::default()
        }
    }

    /// An accepted Pandora's Box's question ([`OfferKind::OpenBox`], ADV-PIK-013; the original's
    /// `visit_pandora_box` 0x4A0C50, survey §7.2): while its guards stand, the battle against them
    /// at once, as a guarded pile's ([`Self::guards_battle`]: unsplit, unowned, at the box's tile;
    /// the original announces it, ADVEVENT 16, and asks nothing more); else the box's reward record
    /// ([`Self::give_box`]). Nothing when the box is gone.
    // rule: ADV-PIK-013
    pub(super) fn open_box<S: Sink>(
        &mut self,
        rules: Rules<'_>,
        offer: &Offer,
        sink: &mut S,
    ) -> AdventureOutcome {
        let Some(index) = self.offer_object(offer) else {
            return AdventureOutcome::default();
        };
        if self.guards_left(index).is_empty() {
            self.give_box(rules, offer.hero, (index, offer.object_type), sink)
        } else {
            self.guards_battle(rules.1, offer.hero, index)
        }
    }

    /// Pandora's Box at `index` gives its reward record to `hero` ([`Self::give_record`]) and
    /// leaves the map (ADV-PIK-013, ADV-OBJ-005), told to the players that see it there; after an
    /// accepted question without guards standing, or a won battle against them. The original's
    /// "the box is empty" for a record that gave nothing is its message only: no event.
    // rule: ADV-PIK-013, ADV-OBJ-005
    pub(super) fn give_box<S: Sink>(
        &mut self,
        rules: Rules<'_>,
        hero: HeroId,
        (index, object_type): (usize, ObjectTypeId),
        sink: &mut S,
    ) -> AdventureOutcome {
        let map = Arc::clone(&self.map);
        let mut outcome = AdventureOutcome::default();
        // The setup gives every box its record (`SetupError::Holds`).
        if let Holds::Record(record) = &map.objects()[index].holds {
            outcome = self.give_record(rules, hero, record, sink);
        }
        self.take_object(rules.0, (index, object_type), sink);
        outcome
    }

    /// The adventure's half of a reward record given to the hero `hero` (ADV-RWD-001; the
    /// original's `grant_rewards` 0x49FA90, survey §7.4): its hero half by `h3_heroes::grant`
    /// (HER-CHG-003: the primary skills, the skills, the spell points, the battle bonuses, the
    /// artifacts while the hero can receive them, else lost, the spells by book, Wisdom and
    /// knowledge, each against the details as the earlier parts leave them; the experience
    /// computed with the Learning before the record's skills, D-39) as the outcome's hero gains,
    /// the experience among them for the game to give last; the resources, a positive amount a
    /// gain and a negative one a loss the game takes never below 0; the creatures slot by slot onto
    /// the hero's army as the original's `army_add_stack` (ADV-ARM-007: onto its first stack of
    /// the creature that takes them within a stack's most, else into its first free slot), each
    /// told to the hero's owner (`CreaturesJoined`), the stacks that find no room kept at their
    /// slots as **one** group for the army dialog ([`AdventureOutcome::no_room`], GAM-DEC-004). A
    /// computer's (its seat no human's now) stacks join up to the first without room alone, that one
    /// and every later one the group: the original's computer settles each stack before it tries the
    /// next one's room (0x4A09A8 to 0x4A09D4), which its policy does in the dialog, slot by slot
    /// (CPU-ARM-008).
    /// The creatures join here, before the game applies the hero's changes; nothing of either
    /// reads the other. Since E08 T115a the record's morale and luck are added to the hero on the
    /// map's battle bonuses here, unmarked (HER-ADV-008; increment 12's design note §12.3: the
    /// hero model's order kept, nothing of it reading them). A hero without details gets no hero
    /// half but these; one not on the map no creature and no bonus.
    // rule: ADV-RWD-001, ADV-ARM-007, HER-ADV-008
    pub(super) fn give_record<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        hero: HeroId,
        record: &RewardRecord,
        sink: &mut S,
    ) -> AdventureOutcome {
        let details = details_of(heroes, hero);
        self.give_record_to((core, part), (hero, details), record, sink)
    }

    /// [`Self::give_record`] with the hero's details as given (E12 T15a: a Seer's Hut's reward
    /// tested against the details its quest's take leaves, ADV-QST-005).
    pub(super) fn give_record_to<S: Sink>(
        &mut self,
        (core, part): (&Ruleset, &AdventureRuleset),
        (hero, details): (HeroId, Option<&HeroDetails>),
        record: &RewardRecord,
        sink: &mut S,
    ) -> AdventureOutcome {
        let granted = details
            .map(|details| grant(details, core, &record.hero))
            .unwrap_or_default();
        let mut outcome = AdventureOutcome::default();
        // The setup gives no amount of 0 (`SetupError::Holds`).
        for &(resource, amount) in &record.resources {
            let into = if amount < 0 {
                &mut outcome.losses
            } else {
                &mut outcome.gains
            };
            into.push((resource, amount.unsigned_abs()));
        }
        let room = (part.params().army_slots(), part.params().max_stack_count());
        let mut group = Vec::new();
        // rule: HER-ADV-008
        self.give_bonus(hero, record.hero.morale, record.hero.luck);
        if let Some(visitor) = self.heroes.iter_mut().find(|h| h.id == hero) {
            let owner = visitor.owner;
            let human = self.seats[owner.index()].human;
            for stack in &record.creatures {
                let tried = human || group.is_empty();
                if tried && add_stack(&mut visitor.army, room, stack.creature, stack.count) {
                    sink.emit(AdventureEvent {
                        kind: AdventureEventKind::CreaturesJoined {
                            hero,
                            creature: stack.creature,
                            count: stack.count,
                        },
                        seen_by: Viewers::NONE.with(owner),
                    });
                } else {
                    group.push(*stack);
                }
            }
        }
        if !granted.changes.is_empty() || granted.experience > 0 {
            outcome.hero = Some(HeroGains {
                hero,
                changes: granted.changes,
                experience: granted.experience,
            });
        }
        outcome.no_room = (!group.is_empty()).then_some(NoRoom { hero, group });
        outcome
    }

    /// An accepted Pyramid's question ([`OfferKind::SearchPyramid`], ADV-TCH-008; the original's
    /// `visit_pyramid` 0x4A4230, survey §7.5) of `player`'s hero: the player's team learns whether
    /// it is looted (ADV-VIS-006: the team's mark after the question, `tile_mark_visited_by_team`
    /// 0x4FBF90 at 0x4A42BD; its allies since E10 T3b2, [`Self::teach`]); a looted one gives the hero its
    /// type's bonus (−2 luck, once until the next battle's end by its mark: HER-ADV-008); else the
    /// battle against its guards at once, its first creature split as a monster's less its
    /// second's stacks (ADV-MON-012, [`Defender::Monsters`]), fought at its tile. Nothing when the
    /// Pyramid is gone or the hero is not on the map.
    // rule: ADV-TCH-008, ADV-VIS-006, ADV-MON-012
    pub(super) fn search_pyramid<S: Sink>(
        &mut self,
        part: &AdventureRuleset,
        player: PlayerId,
        offer: &Offer,
        sink: &mut S,
    ) -> AdventureOutcome {
        let pyramid = part
            .object_type(offer.object_type)
            .and_then(|ty| match &ty.kind {
                ObjectKind::Pyramid(pyramid) => Some(pyramid),
                _ => None,
            });
        let (Some(index), Some(pyramid)) = (self.offer_object(offer), pyramid) else {
            return AdventureOutcome::default();
        };
        self.teach(part, player, (index, offer.object_type), sink);
        if self.is_emptied(index) {
            // rule: HER-ADV-008
            self.give_once(offer.hero, pyramid.looted.visit());
            return AdventureOutcome::default();
        }
        let defender = Defender::Monsters {
            split: pyramid.split,
            fixed: pyramid.fixed.clone(),
        };
        let battle = self
            .hero(offer.hero)
            .zip(self.pile_tile(index))
            .map(|(attacker, tile)| self.battle_at(part, attacker, defender, tile));
        AdventureOutcome {
            battle,
            ..AdventureOutcome::default()
        }
    }

    /// A won battle against the Pyramid at `index` by `hero` (ADV-TCH-008; the original's
    /// `visit_pyramid` after its battle, 0x4A435E): it is looted (emptied), and its spell is
    /// learned when the hero can learn it without the known test (`h3_heroes::can_learn_spell`:
    /// a Spell Book, Wisdom for the level; the change only for a spell not learned yet, since
    /// relearning changes nothing), else lost (ADVEVENT 108, 109). A Pyramid without a spell (A-20
    /// fixed) gives nothing. After the winner's levels ([`Self::give_won`], GAM-DEC-007, E08
    /// T63b), so the spell's test reads the Wisdom they gave. Its owner's team, marked at the
    /// question ([`Self::search_pyramid`]), knows it looted ([`Self::teach`]).
    // rule: ADV-TCH-008, ADV-VIS-006
    pub(super) fn loot_pyramid<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        hero: HeroId,
        object: (usize, ObjectTypeId),
        sink: &mut S,
    ) -> AdventureOutcome {
        let index = object.0;
        self.visits_mut().empty(index);
        let owner = self.hero(hero).map(|hero| hero.owner);
        owner.into_iter().for_each(|owner| {
            self.teach(part, owner, object, sink);
        });
        let spell = match self.object_at(index).resolved {
            Resolved::Spell(spell) => Some(spell),
            _ => None,
        };
        let details = details_of(heroes, hero);
        let taught = spell.filter(|&spell| {
            details.is_some_and(|d| {
                can_learn_spell(d, core, spell, false) && !d.spells.contains(&spell)
            })
        });
        changes(
            hero,
            taught.map(HeroChange::LearnSpell).into_iter().collect(),
        )
    }
}
