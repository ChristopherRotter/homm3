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
//! - **an event's** with `AdventureEvent::EventFired`, by its tile;
//! - **a timed event's** with `GameEvent::TimedEventFired`, by its index in the map's list, and
//!   **a town's event's** with `GameEvent::TownEventFired`, by the town and its index in the town's.
//!
//! Where several objects of one type share an anchor, the last in the map's order (the engine's
//! `object_named`: the one a step visits). The texts are bounded as the frames are (ADR-0018 point
//! 9; a host's map is untrusted input): each told text at most [`TEXT_BYTES`] (cut at a
//! character's boundary; the shipped maps' longest string is 1 314 bytes, `docs/formats/h3m.md`),
//! a message's texts at most [`MESSAGE_TEXT_BYTES`] in all, the rest told as none.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::wire::game::{AdventureEvent, Decision, GameEvent, OfferKind, Pos};

/// A game's map's texts as its host gives them to the session (`h3_map::texts` in the protocol's
/// terms).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapTexts {
    /// The static layer's objects' own texts (the objects' indices as
    /// [`super::MapPictures::objects`]'), each object at most once.
    pub objects: Vec<ObjectText>,
    /// The map's timed events' messages in the map's order; an empty one empty.
    pub timed: Vec<String>,
    /// The towns' events' messages, by town in the map's order (the engine's town ids), each
    /// town's in its list's order; an empty one empty.
    pub towns: Vec<Vec<String>>,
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
}

/// The most bytes of one text told: a longer one is cut at a character's boundary.
pub const TEXT_BYTES: usize = 4 << 10;

/// The most bytes of the texts one message tells in all: past them, a text is told as none.
pub const MESSAGE_TEXT_BYTES: usize = 64 << 10;

/// The session's reading of a game's texts: each object's by what names it.
#[derive(Debug, Clone, Default)]
pub(super) struct Teller {
    /// The texts.
    texts: MapTexts,
    /// An object's text by its kind, object type and anchor (level, row, column): its index in
    /// [`MapTexts::objects`].
    named: BTreeMap<(TextKind, u16, u8, u16, u16), usize>,
    /// An event's text by its tile (level, row, column).
    events: BTreeMap<(u8, u16, u16), usize>,
}

impl Teller {
    /// The reading of `texts` for a map whose static objects stand at `anchors` with `types`
    /// (none for scenery), by index.
    ///
    /// # Errors
    /// The index of the first text whose object is not in the static layer, or names one twice.
    pub(super) fn new(
        texts: &MapTexts,
        anchors: &[Pos],
        types: &[Option<u16>],
    ) -> Result<Self, usize> {
        let mut teller = Self {
            texts: texts.clone(),
            ..Self::default()
        };
        let mut last = None;
        for (i, o) in texts.objects.iter().enumerate() {
            let index = usize::try_from(o.index).map_err(|_| i)?;
            let a = anchors.get(index).ok_or(i)?;
            if last >= Some(index) {
                return Err(i);
            }
            last = Some(index);
            match (o.kind, types.get(index).copied().flatten()) {
                (TextKind::Event, _) => {
                    teller.events.insert((a.level, a.y, a.x), i);
                }
                (kind, Some(t)) => {
                    teller.named.insert((kind, t, a.level, a.y, a.x), i);
                }
                // An untyped object's text is never asked for.
                (_, None) => {}
            }
        }
        Ok(teller)
    }

    /// The text of kind `kind` of the object of type `object_type` at `anchor`, if any.
    fn named(&self, kind: TextKind, object_type: u16, anchor: Pos) -> Option<&str> {
        let key = (kind, object_type, anchor.level, anchor.y, anchor.x);
        let &i = self.named.get(&key)?;
        Some(self.texts.objects[i].text.as_str())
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
            _ => {}
        }
    }

    /// Tells the texts of one message's events.
    pub(super) fn events(&self, events: &mut [GameEvent]) {
        let mut budget = Budget::new();
        for event in events {
            let told = match event {
                GameEvent::TimedEventFired {
                    event: index, text, ..
                } => {
                    let found = self.texts.timed.get(usize::from(*index));
                    Some((text, found.map(String::as_str)))
                }
                GameEvent::TownEventFired {
                    town,
                    event: index,
                    text,
                    ..
                } => {
                    let found = (self.texts.towns.get(usize::from(*town)))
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
                    event: AdventureEvent::EventFired { tile, text, .. },
                } => {
                    let found = (self.events.get(&(tile.level, tile.y, tile.x)))
                        .map(|&i| self.texts.objects[i].text.as_str());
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
        let text = text.filter(|t| !t.is_empty())?;
        let mut end = text.len().min(TEXT_BYTES);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let cut = &text[..end];
        self.left = self.left.checked_sub(cut.len())?;
        Some(String::from(cut))
    }
}
