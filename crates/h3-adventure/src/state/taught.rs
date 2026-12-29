//! What a command's visits taught their players, told to them (E24 L5; `SRV-STUB-4` lifted: a
//! server's client folds its view from the events): the once-per-hero marks its heroes took
//! ([`AdventureEventKind::HeroMarked`]) and what it learned itself of the objects it visited
//! ([`AdventureEventKind::ObjectKnown`], ADV-VIS-006; its allies are told at the visit), a known
//! find that a later visit emptied among them. Read from the visits' block as it was before the
//! command ([`crate::OwnHeroes`]), so that no visit pays for it. Its own module (the adventure
//! lane's trap: code added to a module of the reach's unit can move its codegen).

use alloc::collections::BTreeMap;
use alloc::sync::Arc;

use h3_contracts::{HeroId, PlayerId};

use super::{AdventureState, Visits};
use crate::command::{AdventureEvent, AdventureEventKind, Sink, Viewers};
use crate::observe::{Known, KnownPart, known_of};
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId};

impl AdventureState {
    /// The visits' block now (a pointer's copy: the block is shared, a write copies).
    pub(crate) fn visits_block(&self) -> Option<Arc<Visits>> {
        self.visits.clone()
    }

    /// Tells `seen_by` what a player that knows the object at `index`, of the type `object_type`
    /// and the kind `kind`, knows of it as it stands now, part by part (ADV-VIS-006,
    /// [`AdventureEventKind::ObjectKnown`]).
    // rule: ADV-VIS-006
    pub(super) fn tell_known<S: Sink>(
        &self,
        (index, object_type, kind): (usize, ObjectTypeId, &ObjectKind),
        seen_by: Viewers,
        sink: &mut S,
    ) {
        let object = self.object_at(index);
        let anchor = object.anchor;
        let mut tell = |part| {
            sink.emit(AdventureEvent {
                kind: AdventureEventKind::ObjectKnown {
                    object_type,
                    anchor,
                    part,
                },
                seen_by,
            });
        };
        match known_of(self, kind, (index, object)) {
            Known::Price(price) if !price.is_empty() => {
                for &entry in &price {
                    tell(KnownPart::Price(Some(entry)));
                }
            }
            Known::Price(_) => tell(KnownPart::Price(None)),
            Known::Spell(spell) => tell(KnownPart::Spell(spell)),
            Known::Skill(skill) => tell(KnownPart::Skill(skill)),
            Known::Emptied(emptied) => tell(KnownPart::Emptied(emptied)),
            // A University's skills are its visitor's owner's alone (its dialog's).
            Known::Skills(skills) => {
                for &skill in &skills {
                    tell(KnownPart::Offered(skill));
                }
            }
            // A seer is told by its hut's own visit ([`Self::tell_seer`]), never through here.
            Known::Visited | Known::Seer(_) => tell(KnownPart::Visited),
        }
    }

    /// Tells the players what the visits since `was`, the visits' block then, taught them (the
    /// module's): each object of the static map still on it, in the map's order, that a player of
    /// `acting` (those whose turn runs: the visitor's owner) learned, and each find or Pyramid
    /// emptied since then to every player that knew it before. Then to each hero's owner the
    /// once-per-hero marks its hero took, in hero order, then the map's; all of its marks for a
    /// hero that `stood` says was neither on the map nor in a garrison then (a hero keeps them
    /// through its leaving and its hire). It reads what the visits wrote, not the map
    /// (`bench-check`, month-start-xl-144: a walk over the objects cost a week's start 6 %).
    // rule: ADV-VIS-006, ADV-TCH-001
    pub(crate) fn tell_taught<S: Sink>(
        &self,
        was: Option<&Arc<Visits>>,
        part: &AdventureRuleset,
        (acting, stood): (Viewers, impl Fn(HeroId) -> bool),
        sink: &mut S,
    ) {
        let (Some(now), was) = (self.visits.as_deref(), was.map(|was| &**was)) else {
            return;
        };
        let players = || (0..self.players).map(PlayerId::new);
        let mut told: BTreeMap<usize, Viewers> = BTreeMap::new();
        let mut tell = |index, player| {
            let seen_by = told.entry(index).or_insert(Viewers::NONE);
            *seen_by = seen_by.with(player);
        };
        for player in players().filter(|&p| acting.contains(p)) {
            for index in now.learned_since(was, player) {
                tell(index, player);
            }
        }
        // The kind of an object that its knowledge names (a removed one's no more).
        let typed = |index: usize| {
            let object =
                (self.map.objects()[index].object_type).filter(|_| !self.is_removed(index));
            object.and_then(|ty| part.object_type(ty).map(|of| (index, ty, &of.kind)))
        };
        // A find's or a Pyramid's emptiness is what its player knows of it; a bank's looting, say,
        // is not (its `ObjectMarked` tells it).
        let shown = |&index: &usize| {
            typed(index).is_some_and(|(_, _, kind)| {
                let known = known_of(self, kind, (index, self.object_at(index)));
                matches!(known, Known::Emptied(_))
            })
        };
        for index in now.emptied_since(was).into_iter().filter(shown) {
            let knew = |&p: &PlayerId| was.is_some_and(|was| was.knows(p, index));
            players().filter(knew).for_each(|p| tell(index, p));
        }
        for (index, seen_by) in told {
            let object = typed(index).into_iter();
            object.for_each(|object| self.tell_known(object, seen_by, sink));
        }
        let garrisoned = self.town_heroes().iter().map(|(_, hero)| hero);
        for hero in self.heroes().iter().chain(garrisoned) {
            let before = was.filter(|_| stood(hero.id));
            for index in now.marked_since(before, hero.id) {
                let object = &self.map.objects()[index];
                let anchor = object.anchor;
                object.object_type.into_iter().for_each(|object_type| {
                    sink.emit(AdventureEvent {
                        kind: AdventureEventKind::HeroMarked {
                            hero: hero.id,
                            object_type,
                            anchor,
                        },
                        seen_by: Viewers::NONE.with(hero.owner),
                    });
                });
            }
        }
    }
}
