//! The Scholar's box before a meeting (E24 M6 T8, R3-4, `docs/epics/E24-design-m6.md` §6.54;
//! `meeting_scholar` 0x4A2940, whole: called by `visit_hero` 0x4A289A before the exchange screen):
//! what two heroes taught each other as they met (HER-SPL-007: the engine's `LearnSpell`s before
//! its `MeetingOpened`, [`of`]) as the original tells it to a human whose turn it is ([`told`]),
//! the meeting's window after it.
//!
//! The original's rules:
//! - **Who tells**: the hero of the greater Scholar level, on a tie the visitor (0x4A29AC): "%s,
//!   who has studied magic extensively, " (GENRLTXT 140) with its name.
//! - **What**: the spells it learned, "learns " (141), then " from %s" (143) with the other's
//!   name; the spells the other learned, "teaches " (148), then " to %s" (149); between both ","
//!   (0x660DB4) and " and " (142); "." (0x6603EC) at the end. A list by the spells' levels, the
//!   highest first, then their names' bytes (the sort's test, 0x4AFCEB), ", " (0x66032C) between two and " and "
//!   before the last. Nothing taught, no box.
//! - **The pictures** (`message_box_pictures` 0x4F7690, centred): the teller's Scholar (type 20, the
//!   subtype 56 plus its level), then the first spells it learned (type 9), at most the greater of
//!   4 and 7 less those taught, then the first taught, at most the greater of 3 and 7 less those
//!   learned: eight at most, the box's slots.
//!
//! An ally's hero's lessons are its owner's `LearnSpell`s; the visitor's player is told them by name
//! alone (`MeetingTaught`, GAM-TEM-003; E24 M6 T9), so its box tells both halves, as the original's.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_content::SpellId;
use h3_game::GameRuleset;
use h3_protocol::wire::game::{GameEvent, GameObservation, HeroChange};
use h3_ui::text::{Args, Catalogue};

use crate::finds::{SECONDARY, SPELL, Told};
use crate::spells;

/// The catalogue's keys the box is told with, beside the map's list's `map.hint.comma` and
/// `map.hint.and`.
pub const KEYS: [&str; 7] = [STUDIED, LEARNS, FROM, TEACHES, TO, COMMA, STOP];

const STUDIED: &str = "map.meeting.scholar.studied";
const LEARNS: &str = "map.meeting.scholar.learns";
const FROM: &str = "map.meeting.scholar.from";
const TEACHES: &str = "map.meeting.scholar.teaches";
const TO: &str = "map.meeting.scholar.to";
const COMMA: &str = "map.meeting.scholar.comma";
const STOP: &str = "map.meeting.scholar.stop";
/// The map's list's ", " and " and ".
const LIST: &str = "map.hint.comma";
const AND: &str = "map.hint.and";

/// The subtype of a type 20 picture of Scholar before its level (0x4A2BE0: the skill 18, three
/// frames a skill from the third on).
const SCHOLAR: i32 = 56;

/// A hero as the box names it: the name the map gave it, else its type's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// The map's own name.
    pub name: Option<String>,
    /// The hero type.
    pub hero_type: u16,
}

impl Named {
    fn text(&self, texts: &Catalogue) -> String {
        self.name.clone().unwrap_or_else(|| {
            texts
                .known(&format!("hero.{}", self.hero_type), &Args::new())
                .unwrap_or_default()
        })
    }
}

/// What Scholar taught at a meeting, as its box tells it (the module's documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scholar {
    /// The hero that tells and the other.
    pub heroes: [Named; 2],
    /// The teller's Scholar level (1 to 3).
    pub level: u8,
    /// The spells it learned (the original's numbers), each with its level, by the engine's order.
    pub learns: Vec<(u8, u16)>,
    /// The spells the other learned.
    pub teaches: Vec<(u8, u16)>,
}

/// What Scholar taught by the `events` of a visit that opened a meeting and `view` after them (the
/// heroes' details: both the viewer's, or an ally's while the meeting is open); none for a visit
/// that opened none, or where neither learned a spell.
#[must_use]
pub fn of(view: &GameObservation, events: &[GameEvent], rules: &GameRuleset) -> Option<Scholar> {
    let core = rules.core();
    let (at, heroes) = (events.iter().enumerate()).find_map(|(at, event)| match event {
        GameEvent::MeetingOpened { heroes, .. } => Some((at, *heroes)),
        _ => None,
    })?;
    let skill = core.skill_by_key("base:scholar").map(|s| s.raw());
    let named = |hero: u16| {
        let info = view.heroes.iter().find(|h| h.id == hero)?;
        let details = info.details.as_ref()?;
        let held = details.skills.iter().find(|s| Some(s.skill) == skill);
        let named = Named {
            name: view.hero_looks.of(hero, info.hero_type).name,
            hero_type: info.hero_type,
        };
        Some((named, held.map_or(0, |s| s.level)))
    };
    // The spells by the original's numbers, as the box names and pictures them.
    let learned = |hero: u16| -> Vec<(u8, u16)> {
        let spells = events[..at].iter().filter_map(|event| match event {
            GameEvent::HeroChanged {
                hero: of,
                change: HeroChange::LearnSpell { spell },
                ..
            } if *of == hero => Some(*spell),
            // An ally's hero's.
            GameEvent::MeetingTaught {
                hero: of, spell, ..
            } if *of == hero => Some(*spell),
            _ => None,
        });
        spells
            .filter_map(|spell| {
                let level = core.spell(SpellId::from_raw(spell))?.level;
                Some((level, spells::number(core, spell)))
            })
            .collect()
    };
    let [visitor, visited] = heroes;
    let ((visitor_named, level), (visited_named, other)) = named(visitor).zip(named(visited))?;
    // 0x4A29AC: the visitor tells unless the other's level is the greater.
    let scholar = if level >= other {
        Scholar {
            heroes: [visitor_named, visited_named],
            level,
            learns: learned(visitor),
            teaches: learned(visited),
        }
    } else {
        Scholar {
            heroes: [visited_named, visitor_named],
            level: other,
            learns: learned(visited),
            teaches: learned(visitor),
        }
    };
    let told = !scholar.learns.is_empty() || !scholar.teaches.is_empty();
    told.then_some(scholar)
}

/// The box's text and pictures of `scholar` in the language of `texts` (the module's
/// documentation).
#[must_use]
pub fn told(scholar: &Scholar, texts: &Catalogue) -> Told {
    let plain = |key: &str| texts.text(key, &Args::new());
    let [teller, other] = scholar.heroes.each_ref().map(|h| h.text(texts));
    let by_name = |key: &str, hero: &str| texts.text(key, &Args::new().text("hero", hero));
    let (learns, teaches) = (
        sorted(&scholar.learns, texts),
        sorted(&scholar.teaches, texts),
    );
    let list = |spells: &[Listed], (verb, whom): (&str, &str)| {
        let mut text = plain(verb);
        for (i, (_, name, _)) in spells.iter().enumerate() {
            if i > 0 {
                let last = i + 1 == spells.len();
                text.push_str(&plain(if last { AND } else { LIST }));
            }
            text.push_str(name);
        }
        text + &by_name(whom, &other)
    };
    let mut text = by_name(STUDIED, &teller);
    if !learns.is_empty() {
        text.push_str(&list(&learns, (LEARNS, FROM)));
    }
    if !learns.is_empty() && !teaches.is_empty() {
        text.push_str(&plain(COMMA));
        text.push_str(&plain(AND));
    }
    if !teaches.is_empty() {
        text.push_str(&list(&teaches, (TEACHES, TO)));
    }
    text.push_str(&plain(STOP));
    // Either list's pictures (0x4A2C29 to 0x4A2C7A): the most of each by the other's length.
    let shown = |spells: &[Listed], least: usize, others: usize| -> Vec<(u32, i32)> {
        let most = least.max(7_usize.saturating_sub(others));
        let spells = spells.iter().take(most);
        spells.map(|&(_, _, s)| (SPELL, i32::from(s))).collect()
    };
    let mut pictures = Vec::from([(SECONDARY, SCHOLAR + i32::from(scholar.level))]);
    pictures.extend(shown(&learns, 4, teaches.len()));
    pictures.extend(shown(&teaches, 3, learns.len()));
    Told { text, pictures }
}

/// A spell as a list names it: its level, its name and its number.
type Listed = (u8, String, u16);

/// `spells` by their levels, the highest first, then their names' bytes (0x4AFCEB; the higher level
/// first by 0x4AFD4F's `setg`, recorded: E24 M6 T9, design-m6 §6.59).
fn sorted(spells: &[(u8, u16)], texts: &Catalogue) -> Vec<Listed> {
    let name = |spell: u16| {
        texts
            .known(&format!("spell.{spell}"), &Args::new())
            .unwrap_or_default()
    };
    let mut spells: Vec<Listed> = (spells.iter())
        .map(|&(level, spell)| (level, name(spell), spell))
        .collect();
    spells.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| (&a.1, a.2).cmp(&(&b.1, b.2))));
    spells
}
