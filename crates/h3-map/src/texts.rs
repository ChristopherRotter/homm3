//! The map's own texts (E24 M8 T3b; MCL-Q62 (a), `docs/epics/E24-design-m8.md` §8.12,
//! *provisional*): what a map file writes that a client shows with an event or a question, beside
//! the picture layer ([`crate::pictures`]) and, like it, kept by none of the engine's state (logic
//! crates have no text concerns). The engine names each text's object or event by its place: an
//! offer and a message by the object's type and anchor, an event object by its tile, a timed
//! event by its index in the map's list, a town's event by the town and its index in the town's
//! list, the tavern's rumour by its index in the map's. A server keeps the layer beside a whole game and tells each text to the viewer of the
//! event, the question or the rumour that shows it, never before (the session's, `h3_protocol`).
//!
//! Each text is decoded as Windows-1252, as the import decodes a town's and a hero's name.

use crate::import::{in_static_layer, windows_1252};
use crate::model::{Body, Message, RawMap};
use crate::pictures::PicturesError;

/// The texts of one map.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    /// The static layer's objects' own texts (the objects' indices as [`crate::Pictures::objects`]'
    /// and the import's static objects'), in that order, a quest's three in the kinds' order; an
    /// object without one, or with an empty one, left out.
    pub objects: Vec<ObjectText>,
    /// The map's timed events' messages in the map's order (the engine's
    /// `h3_game::TimedEventSetup::message`); an empty one empty.
    pub timed: Vec<String>,
    /// The towns' events' messages: the towns (classes 77 and 98) in the map's order (the engine's
    /// town ids), each one's events in its list's order; an empty one empty.
    pub towns: Vec<Vec<String>>,
    /// The map's own rumours' texts in its list's order (the engine's `h3_game::Rumour::Map`), never
    /// their names (E24 M6 T9); an empty one empty.
    pub rumours: Vec<String>,
}

/// An object's own text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectText {
    /// The object's index in the static layer.
    pub index: u32,
    /// What shows it.
    pub kind: TextKind,
    /// The text.
    pub text: String,
}

/// Which question or event shows an object's own text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TextKind {
    /// Pandora's Box's (class 6) message: its question's text (ADV-PIK-013).
    Pandora,
    /// A guarded pile's (classes 76, 79), scroll's (93) or artifact's (5, 65 to 69) message: its
    /// guards' question's text (ADV-PIK-004, ADV-PIK-007, ADV-PIK-008).
    Guards,
    /// A sign's (91) or an ocean bottle's (59) message (ADV-PIK-017).
    Sign,
    /// An event's (26) message (ADV-OBJ-007).
    Event,
    /// A quest's (a Seer's Hut's, 83, a Quest Guard's, 215) text at a player's first visit, its
    /// proposal (ADV-QST-004; E24 L9b).
    QuestFirst,
    /// A quest's text at a later visit, its progress.
    QuestNext,
    /// A quest's completion text, its question's.
    QuestDone,
}

/// The texts of a raw map.
///
/// # Errors
/// [`PicturesError::Template`]: an object names a template the map does not have (its place in
/// the static layer is unknown), as [`crate::pictures`] refuses it.
pub fn texts(map: &RawMap) -> Result<Texts, PicturesError> {
    let mut objects = Vec::new();
    let mut towns = Vec::new();
    let mut index = 0_u32;
    for (i, object) in map.objects.iter().enumerate() {
        let template = usize::try_from(object.template)
            .ok()
            .and_then(|t| map.templates.get(t))
            .ok_or(PicturesError::Template(i))?;
        if !in_static_layer(template.class) {
            continue;
        }
        if matches!(template.class, RANDOM_TOWN | TOWN) {
            towns.push(match &object.body {
                Body::Town(town) => (town.events.iter())
                    .map(|event| windows_1252(&event.event.message))
                    .collect(),
                _ => Vec::new(),
            });
        }
        let quest = match &object.body {
            Body::SeerHut(task) => task.as_ref().map(|task| &task.quest),
            Body::QuestGuard(quest) => quest.as_ref(),
            _ => None,
        };
        let quests = quest.into_iter().flat_map(|quest| {
            [
                (TextKind::QuestFirst, windows_1252(&quest.first_visit)),
                (TextKind::QuestNext, windows_1252(&quest.next_visit)),
                (TextKind::QuestDone, windows_1252(&quest.completed)),
            ]
        });
        let text = match &object.body {
            Body::Pandora { message, .. } => message_text(message.as_ref(), TextKind::Pandora),
            Body::Resource { message, .. } | Body::Scroll { message, .. } => {
                message_text(message.as_ref(), TextKind::Guards)
            }
            Body::Artifact(message) => message_text(message.as_ref(), TextKind::Guards),
            Body::Sign(text) => Some((TextKind::Sign, windows_1252(text))),
            Body::Event(event) => message_text(event.message.as_ref(), TextKind::Event),
            _ => None,
        };
        let own = text.into_iter().chain(quests);
        objects.extend(
            (own.filter(|(_, t)| !t.is_empty())).map(|(kind, text)| ObjectText {
                index,
                kind,
                text,
            }),
        );
        index = index.saturating_add(1);
    }
    let timed = (map.events.iter())
        .map(|event| windows_1252(&event.message))
        .collect();
    let rumours = (map.rumors.iter())
        .map(|rumour| windows_1252(&rumour.text))
        .collect();
    Ok(Texts {
        objects,
        timed,
        towns,
        rumours,
    })
}

/// A message's text as `kind`'s, if it has one.
fn message_text(message: Option<&Message>, kind: TextKind) -> Option<(TextKind, String)> {
    message.map(|m| (kind, windows_1252(&m.text)))
}

/// The random town's class.
const RANDOM_TOWN: u32 = 77;
/// The town's class.
const TOWN: u32 = 98;
