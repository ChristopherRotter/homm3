//! The visits of increment 7's pickups, teachers and finds (E08 T62a; increment 7's design note §11
//! and §13 in `E08-log.md`, survey `docs/rules/surveys/E08-rewards.md` §2 to §6, §8): what
//! each kind gives its visitor, asks, refuses or turns into something else, in the original's
//! order, as the outcome's hero changes, gains, offers and choices the game applies (ADR-0017
//! point 10). What a visit leaves on the objects goes into the state's visits' block ([`Visits`]):
//! a hero's once-per-hero marks, set only when the gift is given; the visitor's owner's knowledge
//! (ADV-VIS-006), set where the original sets the team's mark; the finds emptied. The hero's
//! side (what it may receive, learn or be taught) is `h3_heroes`'s, read here against the details
//! of the game's store.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::{ArtifactTypeId, Ruleset};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{
    ArtifactInstance, HeroChange, HeroDetails, can_learn_spell, can_receive_artifact, hut_teaches,
    learning_experience, library_admits, next_level_experience, scholar_reward,
};

use super::{AdventureState, MapObject, Resolved, Visits};
use crate::command::{
    AdventureEvent, AdventureEventKind, AdventureOutcome, Choice, ChoiceKind, HeroGains,
    NothingWhy, Offer, OfferKind, Pick, Sink, UniversityPlace, UniversityVisit, Viewers,
};
use crate::movement::details_of;
use crate::ruleset::{
    AdventureRuleset, Chest, Find, Gift, Gives, ObjectKind, ObjectTypeId, Resources, Turn,
};
use crate::setup::{Holds, Pos};

/// The rules a visit reads: the core, the ruleset part and the game's store of hero details.
type Rules<'a> = (&'a Ruleset, &'a AdventureRuleset, &'a [Arc<HeroDetails>]);

/// The artifact an artifact or a Spell Scroll on the map carries (ADV-PIK-006, ADV-PIK-008): the
/// map's placed one or scroll, else a random artifact's draw (ADV-OBJ-006); none for a random
/// artifact whose draw found none, and for every object that is neither (a resource pile).
pub(crate) fn carried(object: &MapObject) -> Option<ArtifactInstance> {
    match (&object.holds, &object.resolved) {
        (Holds::Artifact(item), _) => Some(*item),
        (_, Resolved::Artifact(artifact)) => Some(ArtifactInstance::from(*artifact)),
        _ => None,
    }
}

/// Whether the hero of these details receives `item` (`h3_heroes::can_receive_artifact`, under
/// `ADV-QUIRK-22`'s flag); a hero without details receives nothing.
fn receives(core: &Ruleset, details: Option<&HeroDetails>, item: ArtifactInstance) -> bool {
    details.is_some_and(|details| can_receive_artifact(details, core, item))
}

/// An outcome giving `hero` these changes, none when there are none.
pub(super) fn changes(hero: HeroId, changes: Vec<HeroChange>) -> AdventureOutcome {
    AdventureOutcome {
        hero: (!changes.is_empty()).then(|| HeroGains::changes(hero, changes)),
        ..AdventureOutcome::default()
    }
}

impl AdventureState {
    /// The visits' block to write: built on its first write (none before, so a fork costs nothing
    /// more until then), copied when a fork shares it (since E09 T67a also the town's once-per-hero
    /// mark, `town::visit`).
    pub(crate) fn visits_mut(&mut self) -> &mut Visits {
        let (objects, players) = (self.map.objects().len(), self.players);
        let block = self
            .visits
            .get_or_insert_with(|| Arc::new(Visits::new(objects, players)));
        Arc::make_mut(block)
    }

    /// Whether `hero` holds the once-per-hero mark of the object at `index` (ADV-TCH-001 to -003).
    pub fn is_marked(&self, hero: HeroId, index: usize) -> bool {
        self.visits
            .as_ref()
            .is_some_and(|visits| visits.is_marked(hero, index))
    }

    /// Whether `player` knows what a visit left on the object at `index` (ADV-VIS-006).
    pub fn knows(&self, player: PlayerId, index: usize) -> bool {
        self.visits
            .as_ref()
            .is_some_and(|visits| visits.knows(player, index))
    }

    /// Whether a visit emptied the object at `index` (a find searched, ADV-PIK-009 to -012).
    pub fn is_emptied(&self, index: usize) -> bool {
        self.visits
            .as_ref()
            .is_some_and(|visits| visits.is_emptied(index))
    }

    /// Whether `player` knows the find or the Pyramid at `index` emptied: as its team's own last
    /// visit left it (ADV-VIS-006; R-l5-3), so not one another team emptied since.
    pub fn saw_emptied(&self, player: PlayerId, index: usize) -> bool {
        (self.visits.as_ref()).is_some_and(|visits| visits.saw_emptied(player, index))
    }

    /// `player` learns what a visit left on the object at `index` (ADV-VIS-006), emptied or not:
    /// the block is written only when the player did not know it so yet.
    pub(super) fn learn(&mut self, player: PlayerId, index: usize) {
        if !self.knows(player, index) {
            self.visits_mut().learn(player, index);
        }
        if self.is_emptied(index) && !self.saw_emptied(player, index) {
            self.visits_mut().see_emptied(player, index);
        }
    }

    /// `player`'s team learns what a visit left on the object at `index` of type `object_type`
    /// (ADV-VIS-006, E10 T3b2; E10's increment 1's design note §6: the original's tile bits,
    /// `tile_mark_visited_by_team` 0x4FBF90, set for every player of the visitor's team, as a
    /// bank's marks, [`Self::mark_bank`]): `player` learns it ([`Self::learn`]), then each of its
    /// allies that did not know it, or not that it is emptied, each told it as it stands now, part
    /// by part
    /// ([`AdventureEventKind::ObjectKnown`]; the visitor's owner is told after its command,
    /// `taught.rs`). A game without allies does the visitor's part alone.
    // rule: ADV-VIS-006
    pub(super) fn teach<S: Sink>(
        &mut self,
        part: &AdventureRuleset,
        player: PlayerId,
        (index, object_type): (usize, ObjectTypeId),
        sink: &mut S,
    ) {
        self.learn(player, index);
        if !self.has_allies() {
            return;
        }
        let told = (0..self.players)
            .map(PlayerId::new)
            .filter(|&p| self.allied(p, player))
            .filter(|&p| {
                let emptied = self.is_emptied(index) && !self.saw_emptied(p, index);
                !self.knows(p, index) || emptied
            })
            .fold(Viewers::NONE, Viewers::with);
        let Some(ty) = part
            .object_type(object_type)
            .filter(|_| told != Viewers::NONE)
        else {
            return;
        };
        for p in (0..self.players).map(PlayerId::new) {
            if told.contains(p) {
                self.learn(p, index);
            }
        }
        self.tell_known((index, object_type, &ty.kind), (player, told), sink);
    }

    /// The object of the type and anchor an offer or a choice names, if it is still on the map:
    /// the last in map order with them ([`Self::tile_object`]'s order), an object added in play
    /// among them (E08 T85a's audit, increment 9's design note §19: a creature month's monster
    /// makes its offers to join and to flee as a placed one).
    pub(super) fn object_named(&self, object_type: ObjectTypeId, anchor: Pos) -> Option<usize> {
        let objects = self.map.objects().len() + self.added_objects().len();
        (0..objects).rev().find(|&index| {
            let object = self.object_at(index);
            object.object_type == Some(object_type)
                && object.anchor == anchor
                && !self.is_removed(index)
        })
    }

    /// A treasure chest's visit (ADV-PIK-005; the original's `visit_treasure_chest`, 0x4A6520,
    /// survey §2.2): an artifact the hero receives (`ADV-QUIRK-22`: under its flag a full
    /// backpack refuses even with a body position free) is given; else the choice between the
    /// gold and its experience (the gold less the type's offset, times the hero's Learning,
    /// `h3_heroes::learning_experience`): the chest's gold, or for an artifact the hero cannot
    /// receive the type's full-backpack gold (1 000), as for a chest whose artifact draw found
    /// none (every artifact banned). Never refused; the chest leaves the map with the visit,
    /// whatever the answer.
    // rule: ADV-PIK-005
    pub(super) fn visit_chest<S: Sink>(
        &mut self,
        (core, _, heroes): Rules<'_>,
        hero: HeroId,
        (index, object_type): (usize, ObjectTypeId),
        chest: &Chest,
        sink: &mut S,
    ) -> AdventureOutcome {
        let object = self.object_at(index);
        let details = details_of(heroes, hero);
        let artifact = object.resolved.artifact().map(ArtifactInstance::from);
        let outcome = match (artifact, object.contents.first()) {
            (Some(item), _) if receives(core, details, item) => {
                changes(hero, Vec::from([HeroChange::AddArtifact(item)]))
            }
            (artifact, gold) => {
                let gold = gold
                    .filter(|_| artifact.is_none())
                    .copied()
                    .unwrap_or((chest.resource, chest.full_backpack));
                let amount = gold.1.saturating_sub(chest.experience_offset);
                let experience =
                    details.map_or(0, |details| learning_experience(details, core, amount));
                AdventureOutcome {
                    choice: Some(Choice {
                        hero,
                        object_type,
                        anchor: object.anchor,
                        kind: ChoiceKind::Chest { gold, experience },
                    }),
                    ..AdventureOutcome::default()
                }
            }
        };
        self.take_object(core, (index, object_type), sink);
        outcome
    }

    /// An artifact's or a Spell Scroll's visit (ADV-PIK-006 to -008; the original's
    /// `visit_artifact` 0x49F7E0 and `visit_spell_scroll` 0x4A5EA0, survey §3.2, §4): a hero who
    /// cannot receive the artifact (a full backpack under `ADV-QUIRK-22`'s flag, or no room) is
    /// refused, nothing changes and the object stays; else its guards ask or fight as a guarded
    /// pile's ([`Self::visit_pile`]: an artifact's always ask, D-29; a scroll's only with a
    /// text), and without guards standing it is picked up ([`Self::pick_up`]). A random artifact
    /// whose draw found none (every artifact banned) holds nothing: it leaves the map, giving
    /// nothing.
    // rule: ADV-PIK-006, ADV-PIK-007, ADV-PIK-008
    pub(super) fn visit_artifact<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        hero: HeroId,
        object: (usize, ObjectTypeId),
        sink: &mut S,
    ) -> AdventureOutcome {
        match carried(self.object_at(object.0)) {
            None => {
                self.take_object(core, object, sink);
                AdventureOutcome::default()
            }
            Some(item) if !receives(core, details_of(heroes, hero), item) => {
                AdventureOutcome::default()
            }
            Some(_) => self.visit_pile(core, part, hero, object, sink),
        }
    }

    /// The pickup of the guarded object or pile at `index` once no guards stand (ADV-PIK-001,
    /// ADV-PIK-003, ADV-PIK-006, ADV-PIK-008): an artifact or a scroll goes to the hero `hero`
    /// (`HeroChange::AddArtifact`; the visit checked that it can receive it, and neither the
    /// question's wait nor a battle against guards adds to its artifacts), a pile's contents to
    /// the player; it leaves the map ([`Self::take_object`], ADV-OBJ-005).
    // rule: ADV-OBJ-005
    pub(super) fn pick_up<S: Sink>(
        &mut self,
        core: &Ruleset,
        hero: HeroId,
        (index, object_type): (usize, ObjectTypeId),
        sink: &mut S,
    ) -> AdventureOutcome {
        let object = self.object_at(index);
        let outcome = match carried(object) {
            Some(item) => changes(hero, Vec::from([HeroChange::AddArtifact(item)])),
            None => AdventureOutcome {
                gains: object.contents.clone(),
                ..AdventureOutcome::default()
            },
        };
        self.take_object(core, (index, object_type), sink);
        outcome
    }

    /// A wandering monster's treasure artifact `artifact` for the hero that beat it or that it
    /// joined (ADV-MON-011; the original's `monster_treasure` 0x4A6B30, survey §5): given before
    /// the treasure's resources when the hero can receive it, else lost (a full backpack under
    /// `ADV-QUIRK-22`'s flag, or no room); since E24 L4 the loss is told to the hero's owner
    /// ([`AdventureEventKind::NothingGained`] of the monster of `object_type` at `anchor`, for a
    /// full backpack), which the original's box tells (ADVEVENT 2, 0x4A6BAC).
    // rule: ADV-MON-011
    pub(super) fn treasure_artifact<S: Sink>(
        &self,
        (core, heroes): (&Ruleset, &[Arc<HeroDetails>]),
        hero: HeroId,
        (artifact, object_type, anchor): (Option<ArtifactTypeId>, ObjectTypeId, Pos),
        sink: &mut S,
    ) -> Option<HeroGains> {
        let item = artifact.map(ArtifactInstance::from)?;
        if receives(core, details_of(heroes, hero), item) {
            let change = HeroChange::AddArtifact(item);
            return Some(HeroGains::changes(hero, Vec::from([change])));
        }
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::NothingGained {
                hero,
                object_type,
                anchor,
                why: NothingWhy::Full,
            },
            seen_by: (self.hero(hero)).map_or(Viewers::NONE, |h| Viewers::NONE.with(h.owner)),
        });
        None
    }

    /// A once-per-hero gift's visit (ADV-TCH-001 to -003; survey §6.2 to §6.4): a hero holding the
    /// gift's mark is refused (the original's "already visited"), as one the Library does not
    /// admit (`h3_heroes::library_admits`, no mark), its owner told which since E24 L5
    /// ([`AdventureEventKind::NothingGained`]). A gift whose type draws its price (the Tree of
    /// Knowledge) tells the visitor's team the drawn price (ADV-VIS-006, before its price's
    /// test; its allies since E10 T3b2, [`Self::teach`]). Then a choice of two primary skills opens as the player's choice, for the gift's
    /// price (the Arena, the Schools: [`Self::choose`] gives it); another gift with a price opens
    /// its offer to pay ([`OfferKind::Gift`]: the game opens it when the treasury can pay, else
    /// tells the refusal); a free one is given at once ([`Self::give_gift`]), which marks the
    /// hero. Since E08 T115b the team's kind mark of a type the part marks (ADV-BON-009; survey
    /// §5's team marks: the Schools set it before the gold test, the Tree before its price, the
    /// free gifts with their gain) once the hero is admitted and unmarked.
    // rule: ADV-TCH-001, ADV-TCH-002, ADV-TCH-003, ADV-VIS-006, ADV-BON-009
    pub(super) fn visit_gift<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        (player, hero): (PlayerId, HeroId),
        (index, object_type): (usize, ObjectTypeId),
        gift: &Gift,
        sink: &mut S,
    ) -> AdventureOutcome {
        let details = details_of(heroes, hero);
        let admitted = gift
            .admits
            .is_none_or(|level| details.is_some_and(|d| library_admits(d, core, level)));
        // The original's order: the mark first, then the Library's level (`visit_library_of_
        // enlightenment` 0x4A3280), each its own box (E24 L5, MCL-Q42 (a)).
        let refused = if self.is_marked(hero, index) {
            Some(NothingWhy::Visited)
        } else {
            (!admitted).then_some(NothingWhy::Refused)
        };
        if let Some(why) = refused {
            let anchor = self.object_at(index).anchor;
            Self::nothing((player, hero), (index, object_type, anchor), why, sink);
            return AdventureOutcome::default();
        }
        self.mark_kind(part, player, object_type, sink);
        if gift.prices.len() > 1 {
            self.teach(part, player, (index, object_type), sink);
        }
        let price = self.gift_price(index, gift).to_vec();
        let anchor = self.object_at(index).anchor;
        match gift.gives {
            Gives::Choice { skills, amount } => AdventureOutcome {
                choice: Some(Choice {
                    hero,
                    object_type,
                    anchor,
                    kind: ChoiceKind::Primary {
                        skills,
                        amount,
                        price,
                        leave: gift.leave,
                    },
                }),
                ..AdventureOutcome::default()
            },
            _ if !price.is_empty() => AdventureOutcome {
                offer: Some(Offer {
                    hero,
                    object_type,
                    anchor,
                    kind: OfferKind::Gift { price },
                }),
                ..AdventureOutcome::default()
            },
            gives => self.give_gift(core, details, hero, index, gives),
        }
    }

    /// The price of the gift at `index`: none for a free type, the type's one price, or the one
    /// the build drew among its prices (ADV-TCH-003: the Tree of Knowledge's, `Resolved::Price`).
    pub(crate) fn gift_price<'g>(&self, index: usize, gift: &'g Gift) -> &'g Resources {
        const FREE: &Resources = &Vec::new();
        let drawn = match self.object_at(index).resolved {
            Resolved::Price(drawn) => usize::from(drawn),
            _ => 0,
        };
        gift.prices.get(drawn).unwrap_or(FREE)
    }

    /// Gives the gift `gives` of the object at `index` to `hero` and marks it (ADV-TCH-001,
    /// ADV-TCH-003): primary skills (`HeroChange::GainPrimary`, at most `primary_max`: A-9's
    /// class), an experience amount times the hero's Learning (the Learning Stone's,
    /// `h3_heroes::learning_experience`) or the experience to the hero's next level without
    /// Learning (the Tree's, `h3_heroes::next_level_experience`), which the game gives last with
    /// its level-up. A hero without details gets the mark and no experience.
    // rule: ADV-TCH-001, ADV-TCH-003
    fn give_gift(
        &mut self,
        core: &Ruleset,
        details: Option<&HeroDetails>,
        hero: HeroId,
        index: usize,
        gives: Gives,
    ) -> AdventureOutcome {
        self.visits_mut().mark(hero, index);
        let gains = match gives {
            Gives::Primary(gains) => {
                HeroGains::changes(hero, Vec::from([HeroChange::GainPrimary(gains)]))
            }
            Gives::Experience(amount) => HeroGains::experience(
                hero,
                details.map_or(0, |details| learning_experience(details, core, amount)),
            ),
            // A choice never comes here: [`Self::choose`] gives it.
            Gives::Level | Gives::Choice { .. } => HeroGains::experience(
                hero,
                details.map_or(0, |details| next_level_experience(details, core)),
            ),
        };
        AdventureOutcome {
            hero: Some(gains),
            ..AdventureOutcome::default()
        }
    }

    /// An accepted offer to pay a gift's price (ADV-TCH-003, [`OfferKind::Gift`]; the game paid
    /// it): the gift given and the hero marked ([`Self::give_gift`]); nothing when the object is
    /// gone or is no gift.
    pub(super) fn accept_gift(
        &mut self,
        (core, part, heroes): Rules<'_>,
        offer: &Offer,
    ) -> AdventureOutcome {
        let gift = part
            .object_type(offer.object_type)
            .and_then(|ty| match &ty.kind {
                ObjectKind::Gift(gift) => Some(gift.gives),
                _ => None,
            });
        match (self.object_named(offer.object_type, offer.anchor), gift) {
            (Some(index), Some(gives)) => self.give_gift(
                core,
                details_of(heroes, offer.hero),
                offer.hero,
                index,
                gives,
            ),
            _ => AdventureOutcome::default(),
        }
    }

    /// The answer `pick` to `choice`, made by a visit of `player`'s (E08 T62a; the game checked
    /// that the choice is its first open decision and paid a School's price for a pick that is
    /// not leaving): a chest's first pick is its gold, the outcome's gain, its second the
    /// experience to the hero (ADV-PIK-005); a gift's pick adds its amount to that primary skill
    /// (`HeroChange::GainPrimary`) and marks the hero, while the object is on the map
    /// (ADV-TCH-001, ADV-TCH-002). Leaving, or a pick the choice does not allow
    /// ([`Choice::allows`]), gives nothing. Infallible.
    // rule: ADV-PIK-005, ADV-TCH-001, ADV-TCH-002
    pub fn choose(&mut self, choice: &Choice, pick: Pick) -> AdventureOutcome {
        let hero = choice.hero;
        match (&choice.kind, pick) {
            (_, Pick::Leave) => AdventureOutcome::default(),
            (ChoiceKind::Chest { gold, .. }, Pick::First) => AdventureOutcome {
                gains: Vec::from([*gold]),
                ..AdventureOutcome::default()
            },
            (ChoiceKind::Chest { experience, .. }, Pick::Second) => AdventureOutcome {
                hero: Some(HeroGains::experience(hero, *experience)),
                ..AdventureOutcome::default()
            },
            (ChoiceKind::Primary { skills, amount, .. }, pick) => {
                let Some(index) = self.object_named(choice.object_type, choice.anchor) else {
                    return AdventureOutcome::default();
                };
                self.visits_mut().mark(hero, index);
                let mut gains = [0; 4];
                gains[skills[usize::from(pick == Pick::Second)].index()] = *amount;
                changes(hero, Vec::from([HeroChange::GainPrimary(gains)]))
            }
        }
    }

    /// A Shrine's visit (ADV-TCH-004; the original's `visit_shrine` 0x4A5610, survey §6.5): its
    /// team learns the spell first (ADV-VIS-006; its allies since E10 T3b2, [`Self::teach`]),
    /// then a hero who cannot learn it (no Spell Book, a level above its Wisdom's, a known spell:
    /// `h3_heroes::can_learn_spell`) is refused, as by a Shrine without a spell to give (A-18
    /// fixed); else it learns it. No mark: every visit. Since E08 T115b the team's kind mark first, with the knowledge (ADV-BON-009).
    // rule: ADV-TCH-004, ADV-VIS-006, ADV-BON-009
    pub(super) fn visit_shrine<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        (player, hero): (PlayerId, HeroId),
        (index, object_type): (usize, ObjectTypeId),
        sink: &mut S,
    ) -> AdventureOutcome {
        self.teach(part, player, (index, object_type), sink);
        self.mark_kind(part, player, object_type, sink);
        let details = details_of(heroes, hero);
        match self.object_at(index).resolved {
            Resolved::Spell(spell)
                if details.is_some_and(|d| can_learn_spell(d, core, spell, true)) =>
            {
                changes(hero, Vec::from([HeroChange::LearnSpell(spell)]))
            }
            _ => AdventureOutcome::default(),
        }
    }

    /// A Witch Hut's visit (ADV-TCH-005; the original's `visit_witch_hut` 0x4A8080, survey
    /// §6.6): its team learns the skill first (ADV-VIS-006; its allies since E10 T3b2), then a
    /// hero it does not teach (a known skill, eight skills: `h3_heroes::hut_teaches`; no class
    /// test) is refused, as by a hut without a skill (every skill of its mask banned); else the
    /// skill at Basic. No mark: every visit. Since E08 T115b the team's kind mark first, with the knowledge (ADV-BON-009).
    // rule: ADV-TCH-005, ADV-VIS-006, ADV-BON-009
    pub(super) fn visit_witch_hut<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        (player, hero): (PlayerId, HeroId),
        (index, object_type): (usize, ObjectTypeId),
        sink: &mut S,
    ) -> AdventureOutcome {
        self.teach(part, player, (index, object_type), sink);
        self.mark_kind(part, player, object_type, sink);
        let details = details_of(heroes, hero);
        match self.object_at(index).resolved {
            Resolved::Skill(skill) if details.is_some_and(|d| hut_teaches(d, core, skill)) => {
                changes(
                    hero,
                    Vec::from([HeroChange::RaiseSkill { skill, level: 1 }]),
                )
            }
            _ => AdventureOutcome::default(),
        }
    }

    /// A Scholar's visit (ADV-TCH-006; the original's `visit_scholar` 0x4A4DC0, survey §6.7): its
    /// gift, or +1 to the drawn primary skill instead of a skill or spell the hero cannot take
    /// (`h3_heroes::scholar_reward`); then it leaves the map. A hero without details gets
    /// nothing.
    // rule: ADV-TCH-006
    pub(super) fn visit_scholar<S: Sink>(
        &mut self,
        (core, _, heroes): Rules<'_>,
        hero: HeroId,
        object: (usize, ObjectTypeId),
        sink: &mut S,
    ) -> AdventureOutcome {
        let taught = match (&self.object_at(object.0).resolved, details_of(heroes, hero)) {
            (&Resolved::Scholar(gift, fallback), Some(details)) => {
                Vec::from([scholar_reward(details, core, gift, fallback)])
            }
            _ => Vec::new(),
        };
        self.take_object(core, object, sink);
        changes(hero, taught)
    }

    /// A University's visit (ADV-TCH-007, survey §6.8): its owner learns its skills
    /// (ADV-VIS-006: the dialog shows them; its owner's alone, E10 T3b2: the original sets no
    /// object's bit, only the kind mark after the dialog, `visit_object` 0x4AA5BC), and it opens
    /// over them at the type's price ([`AdventureOutcome::university`]); every visit. Since E08 T115b the team's kind mark
    /// (ADV-BON-009; the original's after its dialog, *agent's call:* at the visit that opens it).
    // rule: ADV-TCH-007, ADV-VIS-006, ADV-BON-009
    pub(super) fn visit_university<S: Sink>(
        &mut self,
        part: &AdventureRuleset,
        (player, hero): (PlayerId, HeroId),
        (index, object_type): (usize, ObjectTypeId),
        (price, sink): (&Resources, &mut S),
    ) -> AdventureOutcome {
        self.learn(player, index);
        self.mark_kind(part, player, object_type, sink);
        let object = self.object_at(index);
        AdventureOutcome {
            university: Some(UniversityVisit {
                hero,
                place: UniversityPlace::Object {
                    object_type,
                    anchor: object.anchor,
                },
                skills: object.resolved.skills().to_vec(),
                price: price.clone(),
            }),
            ..AdventureOutcome::default()
        }
    }

    /// A find's visit (ADV-PIK-009 to -012; survey §6.9): one that asks (the Warrior's Tomb)
    /// opens its question ([`OfferKind::Search`], every visit); else it is searched at once
    /// ([`Self::search`]).
    // rule: ADV-PIK-011
    pub(super) fn visit_find<S: Sink>(
        &mut self,
        rules: Rules<'_>,
        (player, hero): (PlayerId, HeroId),
        (index, object_type): (usize, ObjectTypeId),
        find: &Find,
        sink: &mut S,
    ) -> AdventureOutcome {
        if !find.question {
            return self.search(rules, (player, hero), (index, object_type), find, sink);
        }
        AdventureOutcome {
            offer: Some(Offer {
                hero,
                object_type,
                anchor: self.object_at(index).anchor,
                kind: OfferKind::Search,
            }),
            ..AdventureOutcome::default()
        }
    }

    /// An accepted find's question ([`OfferKind::Search`]): the find searched ([`Self::search`]);
    /// nothing when the object is gone or is no find.
    pub(super) fn accept_search<S: Sink>(
        &mut self,
        rules: Rules<'_>,
        player: PlayerId,
        offer: &Offer,
        sink: &mut S,
    ) -> AdventureOutcome {
        let find = rules
            .1
            .object_type(offer.object_type)
            .and_then(|ty| match &ty.kind {
                ObjectKind::Find(find) => Some(find),
                _ => None,
            });
        match (self.object_named(offer.object_type, offer.anchor), find) {
            (Some(index), Some(find)) => {
                let object = (index, offer.object_type);
                self.search(rules, (player, offer.hero), object, find, sink)
            }
            _ => AdventureOutcome::default(),
        }
    }

    /// A find searched by `player`'s hero `hero` (ADV-PIK-009 to -012; the original's
    /// `visit_corpse` 0x4A5480, `visit_wagon` 0x4A69B0, `visit_warriors_tomb` 0x4A7C30 after its
    /// question, `visit_lean_to` 0x4A31A0): its owner learns whether it is emptied (ADV-VIS-006;
    /// since E10 T3b2 a `team` find's team, as the search left it: [`Self::teach`]).
    /// Not emptied yet: an artifact the hero receives (`ADV-QUIRK-22`) is given, with the
    /// resources of a fixed entry beside it (E08 T72); one it cannot receive turns as the type
    /// says (the Corpse's 1 000 gold instead of the whole entry, the Wagon's drawn resources, it
    /// stays in the Tomb, which is then not emptied, or since E08 T72 it is lost and the find
    /// emptied); without an artifact the find's resources, or nothing. Then the type's bonus (the
    /// Tomb's −3 morale, once until the next battle by its mark: HER-ADV-008), whether or not the
    /// find held anything or was emptied. Since E08 T74a a find that leaves (the sea's: Flotsam,
    /// the Sea Chest, the Shipwreck Survivor, ADV-PIK-014 to -016; the original's 0x4A2230,
    /// 0x4A5030, 0x4A52A0, survey `E08-sea.md` §8) gives the same and is then taken off the map
    /// ([`Self::take_object`]): nothing of it stays to learn or to empty.
    // rule: ADV-PIK-009, ADV-PIK-010, ADV-PIK-011, ADV-PIK-012, ADV-VIS-006
    // rule: ADV-PIK-014, ADV-PIK-015, ADV-PIK-016
    fn search<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        (player, hero): (PlayerId, HeroId),
        (index, object_type): (usize, ObjectTypeId),
        find: &Find,
        sink: &mut S,
    ) -> AdventureOutcome {
        let mut taken = Vec::new();
        let mut outcome = AdventureOutcome::default();
        if !self.is_emptied(index) {
            let object = self.object_at(index);
            let artifact = object.resolved.artifact().map(ArtifactInstance::from);
            let empties = match (artifact, &find.full_backpack) {
                (Some(item), turn) if receives(core, details_of(heroes, hero), item) => {
                    taken.push(HeroChange::AddArtifact(item));
                    // A fixed entry's resources come with its artifact (E08 T72); the Wagon's
                    // are its turn's, given instead of it.
                    if *turn != Some(Turn::Drawn) {
                        outcome.gains.clone_from(&object.contents);
                    }
                    true
                }
                (Some(_), Some(Turn::Give(resources))) => {
                    outcome.gains.clone_from(resources);
                    true
                }
                (Some(_), Some(Turn::Lost)) => true,
                (Some(_), Some(Turn::Stays) | None) => false,
                (Some(_), Some(Turn::Drawn)) | (None, _) => {
                    outcome.gains.clone_from(&object.contents);
                    true
                }
            };
            if empties && !find.leaves {
                self.visits_mut().empty(index);
            }
        }
        // rule: HER-ADV-008
        if let Some(bonus) = find.bonus {
            self.give_once(hero, bonus.visit());
        }
        if find.leaves {
            self.take_object(core, (index, object_type), sink);
        } else if find.team {
            // E10 T3b2: told as the search left it.
            self.teach(part, player, (index, object_type), sink);
        } else {
            self.learn(player, index);
        }
        AdventureOutcome {
            hero: changes(hero, taken).hero,
            ..outcome
        }
    }
}
