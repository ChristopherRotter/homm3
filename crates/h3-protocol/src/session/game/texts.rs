//! The map's own texts a whole game's session tells (E24 M8 T3b; MCL-Q62 (a), MCL-Q84 (a);
//! `docs/epics/E24-design-m8.md` §8.12, *provisional*): what the map's file writes that a client
//! shows with an event or a question, which the engine's state keeps none of. The host gives them
//! with the game's pictures ([`super::MapPictures::texts`], from `h3_map::texts`); the session
//! tells each to the viewer of the event or the offer that shows it, never before, as the engine
//! names it:
//!
//! - **Pandora's Box's** with its question (`OfferKind::OpenBox`), **a guarded object's message**
//!   with its guards' question (`OfferKind::Fight`; with a text the question names no guards: the
//!   original shows the text alone), by the offer's object type and anchor;
//! - **a sign's or an ocean bottle's** with `AdventureEvent::MessageRead`, by type and anchor;
//! - **a quest's** (a Seer's Hut's or a Quest Guard's; E24 L9b), by type and anchor: its proposal and
//!   its progress text with the `AdventureEvent::QuestShown` that tells it, its completion text with
//!   its question (`OfferKind::Quest`);
//! - **an event's** with `AdventureEvent::EventFired`, by its tile;
//! - **a timed event's** with `GameEvent::TimedEventFired`, by its index in the map's list, and
//!   **a town's event's** with `GameEvent::TownEventFired`, by the town and its index in the town's;
//! - **a rumour of the map's own** with the tavern's rumour (`GameAnswer::Rumour`; E24 M6 T9), by its
//!   index in the map's list, to a player who may ask it, while it is the game's.
//!
//! Where several objects of one type share an anchor, the last in the map's order (the engine's
//! `object_named`: the one a step visits). The texts are bounded as the frames are (ADR-0018 point
//! 9; a host's map is untrusted input): each told text at most [`TEXT_BYTES`] (cut at a
//! character's boundary; the shipped maps' longest string is 1 314 bytes, `docs/formats/h3m.md`),
//! a message's texts at most [`MESSAGE_TEXT_BYTES`] in all, the rest told as none. A host keeps no
//! more of a text than is ever told ([`cut_text`]), and the session reads the host's own copy (E24
//! M8 T9).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::pictures::MapPictures;
use crate::wire::game::{AdventureEvent, Decision, GameEvent, OfferKind, Pos, QuestText, Rumour};

/// A game's map's texts as its host gives them to the session (`h3_map::texts` in the protocol's
/// terms).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapTexts {
    /// The static layer's objects' own texts (the objects' indices as
    /// [`super::MapPictures::objects`]'), in that order, each object at most once a kind, in the
    /// kinds' order.
    pub objects: Vec<ObjectText>,
    /// The map's timed events' messages in the map's order; an empty one empty.
    pub timed: Vec<String>,
    /// The towns' events' messages, by town in the map's order (the engine's town ids), each
    /// town's in its list's order; an empty one empty.
    pub towns: Vec<Vec<String>>,
    /// The map's own rumours' texts in its list's order; an empty one empty.
    pub rumours: Vec<String>,
}

/// An object's own text (`h3_map::texts::ObjectText`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectText {
    /// The object's index in the static layer.
    pub index: u32,
    /// What shows it.
    pub kind: TextKind,
    /// The text.
    pub text: String,
}

/// Which question or event shows an object's own text (`h3_map::texts::TextKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TextKind {
    /// Pandora's Box's question.
    Pandora,
    /// A guarded pile's, scroll's or artifact's question.
    Guards,
    /// A sign's or an ocean bottle's message.
    Sign,
    /// An event's message.
    Event,
    /// A quest's proposal, its first visit's text (E24 L9b).
    QuestFirst,
    /// A quest's progress text, a later visit's.
    QuestNext,
    /// A quest's completion text, its question's.
    QuestDone,
}

/// The most bytes of one text told: a longer one is cut at a character's boundary.
pub const TEXT_BYTES: usize = 4 << 10;

/// The most bytes of the texts one message tells in all: past them, a text is told as none.
pub const MESSAGE_TEXT_BYTES: usize = 64 << 10;

/// `text` as far as it is ever told: whole, or cut at a character's boundary to [`TEXT_BYTES`].
pub fn cut_text(text: &str) -> &str {
    let mut end = text.len().min(TEXT_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// The session's reading of a game's texts: each object's by what names it.
#[derive(Debug, Clone)]
pub(super) struct Teller {
    /// The host's pictures, whose texts are told ([`MapPictures::texts`]).
    pictures: Arc<MapPictures>,
    /// An object's text by its kind, object type and anchor (level, row, column): its index in
    /// [`MapTexts::objects`].
    named: BTreeMap<(TextKind, u16, u8, u16, u16), usize>,
    /// An event's text by its tile (level, row, column).
    events: BTreeMap<(u8, u16, u16), usize>,
}

impl Teller {
    /// The reading of the texts of `pictures`, no object's named yet ([`Teller::name`]).
    pub(super) const fn new(pictures: Arc<MapPictures>) -> Self {
        Self {
            pictures,
            named: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    /// Names the objects' texts for a map whose static objects stand at `anchors` with `types`
    /// (none for scenery), by index.
    ///
    /// # Errors
    /// The index of the first text whose object is not in the static layer, or is named out of the
    /// objects' and the kinds' order (twice for one kind too).
    pub(super) fn name(&mut self, anchors: &[Pos], types: &[Option<u16>]) -> Result<(), usize> {
        let mut last = None;
        for (i, o) in self.pictures.texts.objects.iter().enumerate() {
            let index = usize::try_from(o.index).unwrap_or(usize::MAX);
            let a = anchors.get(index).ok_or(i)?;
            if last >= Some((index, o.kind)) {
                return Err(i);
            }
            last = Some((index, o.kind));
            match (o.kind, types.get(index).copied().flatten()) {
                (TextKind::Event, _) => {
                    self.events.insert((a.level, a.y, a.x), i);
                }
                (kind, Some(t)) => {
                    self.named.insert((kind, t, a.level, a.y, a.x), i);
                }
                // An untyped object's text is never asked for.
                (_, None) => {}
            }
        }
        Ok(())
    }

    /// The text of kind `kind` of the object of type `object_type` at `anchor`, if any.
    fn named(&self, kind: TextKind, object_type: u16, anchor: Pos) -> Option<&str> {
        let key = (kind, object_type, anchor.level, anchor.y, anchor.x);
        let &i = self.named.get(&key)?;
        Some(self.pictures.texts.objects[i].text.as_str())
    }

    /// Tells a decision's texts: an offer's object's own (one message's budget).
    pub(super) fn decision(&self, decision: &mut Option<Decision>) {
        let Some(Decision::Offer { offer }) = decision else {
            return;
        };
        let mut budget = Budget::new();
        match &mut offer.kind {
            OfferKind::OpenBox { text } => {
                *text = budget.take(self.named(TextKind::Pandora, offer.object_type, offer.anchor));
            }
            OfferKind::Fight { text, guards } => {
                *text = budget.take(self.named(TextKind::Guards, offer.object_type, offer.anchor));
                // With a text of its own the original's question names no guards.
                if text.is_some() {
                    *guards = None;
                }
            }
            OfferKind::Quest { text, .. } => {
                *text =
                    budget.take(self.named(TextKind::QuestDone, offer.object_type, offer.anchor));
            }
            _ => {}
        }
    }

    /// Tells a rumour's text: the map's own one's (one message's budget).
    pub(super) fn rumour(&self, rumour: &mut Rumour) {
        if let Rumour::Map { index, text } = rumour {
            let found = self.pictures.texts.rumours.get(usize::from(*index));
            *text = Budget::new().take(found.map(String::as_str));
        }
    }

    /// Tells the texts of one message's events.
    pub(super) fn events(&self, events: &mut [GameEvent]) {
        let mut budget = Budget::new();
        let texts = &self.pictures.texts;
        for event in events {
            let told = match event {
                GameEvent::TimedEventFired {
                    event: index, text, ..
                } => {
                    let found = texts.timed.get(usize::from(*index));
                    Some((text, found.map(String::as_str)))
                }
                GameEvent::TownEventFired {
                    town,
                    event: index,
                    text,
                    ..
                } => {
                    let found = (texts.towns.get(usize::from(*town)))
                        .and_then(|events| events.get(usize::from(*index)));
                    Some((text, found.map(String::as_str)))
                }
                GameEvent::Adventure {
                    event:
                        AdventureEvent::MessageRead {
                            object_type,
                            anchor,
                            text,
                            ..
                        },
                } => {
                    let found = self.named(TextKind::Sign, *object_type, *anchor);
                    Some((text, found))
                }
                GameEvent::Adventure {
                    event:
                        AdventureEvent::QuestShown {
                            object_type,
                            anchor,
                            shown,
                            text,
                            ..
                        },
                } => {
                    let kind = match shown {
                        QuestText::Proposal => Some(TextKind::QuestFirst),
                        QuestText::Progress { .. } => Some(TextKind::QuestNext),
                        // The original's own alone, and the client's.
                        QuestText::Empty
                        | QuestText::Expired { .. }
                        | QuestText::Refused { .. } => None,
                    };
                    let found = kind.and_then(|kind| self.named(kind, *object_type, *anchor));
                    Some((text, found))
                }
                GameEvent::Adventure {
                    event: AdventureEvent::EventFired { tile, text, .. },
                } => {
                    let found = (self.events.get(&(tile.level, tile.y, tile.x)))
                        .map(|&i| texts.objects[i].text.as_str());
                    Some((text, found))
                }
                _ => None,
            };
            if let Some((text, found)) = told {
                *text = budget.take(found);
            }
        }
    }
}

/// What is left of a message's texts' bytes.
struct Budget {
    /// The bytes left.
    left: usize,
}

impl Budget {
    /// A message's whole budget.
    const fn new() -> Self {
        Self {
            left: MESSAGE_TEXT_BYTES,
        }
    }

    /// `text` as told: none for none or an empty one, cut to [`TEXT_BYTES`], none past the
    /// budget.
    fn take(&mut self, text: Option<&str>) -> Option<String> {
        let cut = cut_text(text.filter(|t| !t.is_empty())?);
        self.left = self.left.checked_sub(cut.len())?;
        Some(String::from(cut))
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use alloc::vec;

    use super::*;
    use crate::wire::game::{GuardsSeen, Offer, QuestRefusal};

    const fn at(x: u16) -> Pos {
        Pos { x, y: 2, level: 1 }
    }

    fn text(index: u32, kind: TextKind, text: &str) -> ObjectText {
        ObjectText {
            index,
            kind,
            text: text.to_string(),
        }
    }

    /// Objects 0 to 5: a box (type 6) at 1, two alike signs (type 91) at 2, scenery at 3, an
    /// event (type 26) at 4, a guarded pile (type 79) at 5; the timed events and one town's.
    fn teller() -> Teller {
        let texts = MapTexts {
            objects: vec![
                text(0, TextKind::Pandora, "Open me"),
                text(1, TextKind::Sign, "First"),
                text(2, TextKind::Sign, "Second"),
                text(3, TextKind::Sign, "Never asked"),
                text(4, TextKind::Event, "It fires"),
                text(5, TextKind::Guards, "Fight?"),
            ],
            timed: vec!["A week".to_string(), String::new()],
            towns: vec![vec![String::new(), "Town".to_string()]],
            rumours: vec!["Gold in the hills".to_string(), String::new()],
        };
        let anchors = [at(1), at(2), at(2), at(3), at(4), at(5)];
        let types = [Some(6), Some(91), Some(91), None, Some(26), Some(79)];
        reading(texts, &anchors, &types).unwrap()
    }

    /// The reading of `texts`, whose objects stand at `anchors` with `types`.
    fn reading(texts: MapTexts, anchors: &[Pos], types: &[Option<u16>]) -> Result<Teller, usize> {
        let mut teller = Teller::new(Arc::new(MapPictures {
            tiles: Vec::new(),
            templates: Vec::new(),
            cells: Vec::new(),
            objects: Vec::new(),
            texts,
            summary: None,
        }));
        teller.name(anchors, types).map(|()| teller)
    }

    fn offer(object_type: u16, anchor: Pos, kind: OfferKind) -> Option<Decision> {
        Some(Decision::Offer {
            offer: Offer {
                hero: 0,
                object_type,
                anchor,
                kind,
            },
        })
    }

    #[test]
    fn an_offer_tells_its_object_s_text_and_names_guards_only_without_one() {
        let t = teller();
        let guards = Some(GuardsSeen {
            creature: 3,
            count_word: 1,
        });
        let mut d = offer(6, at(1), OfferKind::OpenBox { text: None });
        t.decision(&mut d);
        assert_eq!(
            d,
            offer(
                6,
                at(1),
                OfferKind::OpenBox {
                    text: Some("Open me".to_string())
                }
            )
        );
        let mut d = offer(79, at(5), OfferKind::Fight { text: None, guards });
        t.decision(&mut d);
        let told = OfferKind::Fight {
            text: Some("Fight?".to_string()),
            guards: None,
        };
        assert_eq!(d, offer(79, at(5), told));
        // Another object (an artifact without a text): its guards stay; another kind, none.
        let mut d = offer(5, at(5), OfferKind::Fight { text: None, guards });
        t.decision(&mut d);
        assert_eq!(d, offer(5, at(5), OfferKind::Fight { text: None, guards }));
        let mut d = offer(6, at(1), OfferKind::Search {});
        t.decision(&mut d);
        assert_eq!(d, offer(6, at(1), OfferKind::Search {}));
        let mut none = None;
        t.decision(&mut none);
        assert_eq!(none, None);
        let mut walk = Some(Decision::Walk { hero: 1 });
        t.decision(&mut walk);
        assert_eq!(walk, Some(Decision::Walk { hero: 1 }));
    }

    fn sign(anchor: Pos) -> GameEvent {
        GameEvent::Adventure {
            event: AdventureEvent::MessageRead {
                hero: 0,
                object_type: 91,
                anchor,
                text: None,
            },
        }
    }

    fn fired(tile: Pos) -> GameEvent {
        GameEvent::Adventure {
            event: AdventureEvent::EventFired {
                hero: 0,
                tile,
                text: None,
            },
        }
    }

    fn timed(event: u16) -> GameEvent {
        GameEvent::TimedEventFired {
            player: 0,
            event,
            text: None,
        }
    }

    fn town(town: u16, event: u16) -> GameEvent {
        GameEvent::TownEventFired {
            player: 0,
            town,
            event,
            text: None,
        }
    }

    #[test]
    fn a_quest_s_texts_are_told_by_what_shows_each() {
        // E24 L9b: a Seer's Hut (type 83) with all three texts of its own, another at the same tile's
        // neighbour with its completion's alone.
        let texts = MapTexts {
            objects: vec![
                text(0, TextKind::QuestFirst, "Bring it"),
                text(0, TextKind::QuestNext, "Not yet"),
                text(0, TextKind::QuestDone, "Give it?"),
                text(1, TextKind::QuestDone, "Yes?"),
            ],
            ..MapTexts::default()
        };
        let t = reading(texts, &[at(1), at(2)], &[Some(83), Some(83)]).unwrap();
        let shown = |anchor, shown| {
            let mut events = [GameEvent::Adventure {
                event: AdventureEvent::QuestShown {
                    hero: 0,
                    object_type: 83,
                    anchor,
                    shown,
                    text: None,
                },
            }];
            t.events(&mut events);
            texts_of(&events)[0].map(ToString::to_string)
        };
        let told = |text: &str| Some(text.to_string());
        assert_eq!(shown(at(1), QuestText::Proposal), told("Bring it"));
        let progress = QuestText::Progress { missing: 1 };
        assert_eq!(shown(at(1), progress), told("Not yet"));
        let refused = QuestText::Refused {
            why: QuestRefusal::Reward,
        };
        for own in [QuestText::Empty, QuestText::Expired { variant: 1 }, refused] {
            assert_eq!(shown(at(1), own), None);
        }
        assert_eq!(shown(at(2), QuestText::Proposal), None);
        let question = |text: Option<&str>| OfferKind::Quest {
            text: text.map(ToString::to_string),
            experience: 0,
            reward: None,
            price: Vec::new(),
        };
        for (anchor, text) in [(at(1), "Give it?"), (at(2), "Yes?")] {
            let mut d = offer(83, anchor, question(None));
            t.decision(&mut d);
            assert_eq!(d, offer(83, anchor, question(Some(text))));
        }
        // Out of the kinds' order, or one twice.
        let refused = |kinds: [TextKind; 2]| {
            let texts = MapTexts {
                objects: kinds.map(|kind| text(0, kind, "x")).to_vec(),
                ..MapTexts::default()
            };
            reading(texts, &[at(1)], &[Some(83)]).err()
        };
        assert_eq!(refused([TextKind::QuestDone; 2]), Some(1));
        assert_eq!(
            refused([TextKind::QuestNext, TextKind::QuestFirst]),
            Some(1)
        );
        assert_eq!(refused([TextKind::QuestFirst, TextKind::QuestNext]), None);
    }

    /// The texts `events` carry.
    fn texts_of(events: &[GameEvent]) -> Vec<Option<&str>> {
        (events.iter())
            .map(|e| match e {
                GameEvent::TimedEventFired { text, .. }
                | GameEvent::TownEventFired { text, .. }
                | GameEvent::Adventure {
                    event:
                        AdventureEvent::MessageRead { text, .. }
                        | AdventureEvent::EventFired { text, .. }
                        | AdventureEvent::QuestShown { text, .. },
                } => text.as_deref(),
                _ => Some("not a text's"),
            })
            .collect()
    }

    #[test]
    fn the_events_tell_their_texts_by_what_names_them() {
        let t = teller();
        let mut events = vec![
            sign(at(2)),
            sign(at(1)),
            fired(at(4)),
            fired(at(5)),
            timed(0),
            timed(1),
            timed(2),
            town(0, 1),
            town(0, 0),
            town(1, 0),
            GameEvent::TurnStarted { player: 0 },
        ];
        t.events(&mut events);
        // Two alike signs on one anchor: the last in the map's order (the one a step visits).
        assert_eq!(
            texts_of(&events),
            [
                Some("Second"),
                None,
                Some("It fires"),
                None,
                Some("A week"),
                None,
                None,
                Some("Town"),
                None,
                None,
                Some("not a text's"),
            ]
        );
    }

    #[test]
    fn a_rumour_of_the_map_s_tells_its_own_text() {
        let t = teller();
        let told = |mut rumour: Rumour| {
            t.rumour(&mut rumour);
            rumour
        };
        let map = |index, text: Option<&str>| Rumour::Map {
            index,
            text: text.map(ToString::to_string),
        };
        assert_eq!(told(map(0, None)), map(0, Some("Gold in the hills")));
        // An empty one, and one the map does not have: none.
        assert_eq!(told(map(1, None)), map(1, None));
        assert_eq!(told(map(2, None)), map(2, None));
        let other = Rumour::Text { row: 0 };
        assert_eq!(told(other.clone()), other);
    }

    #[test]
    fn a_text_is_cut_at_its_bound_and_a_message_s_texts_at_theirs() {
        let long = alloc::format!("a{}", "\u{e9}".repeat(TEXT_BYTES));
        let texts = MapTexts {
            timed: vec![long.clone()],
            ..MapTexts::default()
        };
        let t = reading(texts, &[], &[]).unwrap();
        let many = MESSAGE_TEXT_BYTES / TEXT_BYTES;
        let mut events = vec![timed(0); many + 1];
        t.events(&mut events);
        let told = texts_of(&events);
        // Each cut before the two-byte character across the bound.
        let cut = &long[..TEXT_BYTES - 1];
        assert!(told[..many].iter().all(|&text| text == Some(cut)));
        assert_eq!(told[many], None);
        // A message's budget: the next message's starts afresh.
        let mut next = vec![timed(0)];
        t.events(&mut next);
        assert_eq!(texts_of(&next), [Some(cut)]);
    }

    #[test]
    fn texts_not_of_the_static_layer_s_objects_are_refused() {
        let texts = |indices: &[u32]| MapTexts {
            objects: (indices.iter())
                .map(|&i| text(i, TextKind::Sign, "A sign"))
                .collect(),
            ..MapTexts::default()
        };
        let anchors = [at(1), at(2)];
        let types = [Some(91), Some(91)];
        let read = |indices: &[u32]| reading(texts(indices), &anchors, &types).map(|_| ());
        assert_eq!(read(&[0, 1]), Ok(()));
        assert_eq!(read(&[2]), Err(0));
        assert_eq!(read(&[1, 1]), Err(1));
        assert_eq!(read(&[1, 0]), Err(1));
        assert_eq!(read(&[u32::MAX]), Err(0));
    }
}
