//! What a command's visits taught their players, told to them (E24 L5; `SRV-STUB-4` lifted: a
//! server's client folds its view from the events): the once-per-hero marks its heroes took
//! ([`AdventureEventKind::HeroMarked`]) and what it learned itself of the objects it visited
//! ([`AdventureEventKind::ObjectKnown`], ADV-VIS-006; its allies are told at the visit), a known
//! find that a later visit emptied among them. Read from the visits' block as it was before the
//! command ([`crate::OwnHeroes`]), so that no visit pays for it. Its own module (the adventure
//! lane's trap: code added to a module of the reach's unit can move its codegen).

use alloc::sync::Arc;
use alloc::vec::Vec;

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
            Known::Visited => tell(KnownPart::Visited),
        }
    }

    /// Tells the players what the visits since `was`, the visits' block then, taught them (the
    /// module's): each object of the static map still on it, in the map's order, that a player of
    /// `acting` (those whose turn runs: the visitor's owner) learned, and each find or Pyramid
    /// emptied since then to every player that knew it before. Then to each hero's owner the
    /// once-per-hero marks its hero took, in hero order, then the map's; all of its marks for a
    /// hero that `stood` says was neither on the map nor in a garrison then (a hero keeps them
    /// through its leaving and its hire). Nothing where the block was not written and no hero
    /// joined.
    // rule: ADV-VIS-006, ADV-TCH-001
    pub(crate) fn tell_taught<S: Sink>(
        &self,
        was: Option<&Arc<Visits>>,
        part: &AdventureRuleset,
        (acting, stood): (Viewers, impl Fn(HeroId) -> bool),
        sink: &mut S,
    ) {
        let Some(now) = self.visits_block() else {
            return;
        };
        let same = was.is_some_and(|was| Arc::ptr_eq(was, &now));
        let garrisoned = self.town_heroes().iter().map(|(_, hero)| hero);
        let heroes: Vec<(HeroId, PlayerId, bool)> = (self.heroes().iter().chain(garrisoned))
            .map(|hero| (hero.id, hero.owner, stood(hero.id)))
            .filter(|&(.., stood)| !same || !stood)
            .collect();
        if same && heroes.is_empty() {
            return;
        }
        let typed = (self.map.objects().iter().enumerate())
            .filter_map(|(index, object)| object.object_type.map(|ty| (index, ty, object.anchor)));
        let emptied = |index| now.is_emptied(index) && !was.is_some_and(|w| w.is_emptied(index));
        for (index, object_type, _) in typed.clone().filter(|_| !same) {
            let seen_by = (0..self.players)
                .map(PlayerId::new)
                .filter(|&p| now.knows(p, index) && !self.is_removed(index))
                .filter(|&p| {
                    if was.is_some_and(|was| was.knows(p, index)) {
                        emptied(index)
                    } else {
                        acting.contains(p)
                    }
                })
                .fold(Viewers::NONE, Viewers::with);
            let kind = part.object_type(object_type).map(|ty| &ty.kind);
            if let Some(kind) = kind.filter(|_| !seen_by.is_empty()) {
                self.tell_known((index, object_type, kind), seen_by, sink);
            }
        }
        for (hero, owner, stood) in heroes {
            let held = |index| stood && was.is_some_and(|was| was.is_marked(hero, index));
            for (index, object_type, anchor) in typed.clone() {
                if now.is_marked(hero, index) && !held(index) {
                    sink.emit(AdventureEvent {
                        kind: AdventureEventKind::HeroMarked {
                            hero,
                            object_type,
                            anchor,
                        },
                        seen_by: Viewers::NONE.with(owner),
                    });
                }
            }
        }
    }
}
