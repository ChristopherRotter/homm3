//! Play's casts without a target (E24 M6 T5f1, `docs/epics/E24-design-m6.md` §6.29,
//! *provisional*): what the hosted spell book's close plays (`crate::book_play::Hosted::chosen`),
//! given to the loop as a recording's `[[cast]]` table gives it, so that the loop draws it as it
//! draws a recording (`h3_map_view::timeline::Loop::add_cast`).
//!
//! - **Fly, Water Walk, Summon Boat, Visions, Disguise and Town Portal below Advanced:** cast
//!   through the session (`Session::cast`: `GameCommand::Cast` with no target, the `Host` seam's
//!   hot seat and server alike); the engine's answer turned into the loop's cast by
//!   `h3_map_view::casts::played` (a refusal's box, a failure's, the boats, the landing, the
//!   spell points), every fact the engine's.
//! - **View Earth and View Air** (E24 M6 T6g, design-m6 §6.47): cast through the session as the
//!   others; the view of the world the engine told of it ([`Closed::world`],
//!   `AdventureEvent::WorldViewed`) opened over the map by the host (`crate::world_play`), the
//!   loop's cast given at that window's close.
//! - **Dimension Door, Scuttle Boat and Town Portal from Advanced** (E24 M6 T5f2, design-m6
//!   §6.30, *provisional*): the engine's targets asked as the book closes on them
//!   (`Session::cast_targets`, `GameQuery::CastTargets`; the book's close waits for them,
//!   `crate::book_play`); the engine's refusal before them its box (126, 339, the ground's: 748,
//!   685; Town Portal's 125, 136), else the door's or the scuttle's dialog on the targets, or Town
//!   Portal's list of them (`h3_map_view::casts::portal_list`), given to the loop with no fact
//!   (`h3_map_view::casts::targeting`); the target chosen there cast through the session
//!   ([`chosen`]: the engine's answer the loop's facts, `h3_map_view::casts::answered`); a cancel
//!   nothing sent (the dialog's 732, the list's nothing).
//! - **The book's close with no spell** (its close, Escape, Enter) and a cast the session refuses
//!   in words (the turn's time ran out, a level-up holds the game) or whose answer shows nothing:
//!   the close with no spell (`h3_map_view::casts::CLOSED`), drawn as a recording's.

use h3_content::SpellId;
use h3_game::GameRuleset;
use h3_map::model::Pos;
use h3_map_view::casts::{self, Answered, TOWN_PORTAL};
use h3_map_view::live::{Cast, TownName};
use h3_map_view::reach::TargetAsked;
use h3_map_view::status;
use h3_map_view::tables::CastArt;
use h3_protocol::wire::game::{AdventureEvent, GameEvent, GameObservation, Pos as WirePos};
use h3_ui::text::{Args, Catalogue};

use crate::audio::{Library, Player};
use crate::dialogs::Settings;
use crate::paint;
use crate::window::{Refusal, Session, Targets};
use crate::world_play;

/// Whether `spell` at `mastery` casts at a target play's dialog or list chooses (E24 M6 T5f2):
/// as the engine's `rules` have it (since E24 M6 T8, R4-8: `AdventureSpell::targets_at`; the
/// packs' Dimension Door, Scuttle Boat and, from Advanced, Town Portal); its targets asked as
/// the book closes on it (`crate::book_play`).
pub(crate) fn targeted(rules: &GameRuleset, spell: u16, mastery: u8) -> bool {
    (rules.adventure().adventure_spell(SpellId::from_raw(spell)))
        .is_some_and(|effect| effect.targets_at(mastery))
}

/// What the hosted book's close plays: the cast given to the loop, the view of the world its host
/// opens before (View Earth's and View Air's), the lines it tells play's report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Closed {
    /// The cast given to the loop at the close's millisecond.
    pub(crate) cast: Cast,
    /// The view of the world the cast opens, the loop's cast then given at its close.
    pub(crate) world: Option<world_play::Cast>,
    /// What it tells play's report.
    pub(crate) lines: Vec<String>,
}

impl Closed {
    /// The close with no spell at `at`, telling `lines`.
    fn none(at: u32, lines: Vec<String>) -> Self {
        Self {
            cast: Cast::closed(at),
            world: None,
            lines,
        }
    }
}

/// The hosted book's close at the map's millisecond `at` on `chosen` (the spell and the hero's
/// mastery of it there; none: closed with none) for the viewer's hero `hero`, played through the
/// session `s` at the host's clock `now` (the module's documentation); a spell with a target
/// with its `targets` as the book's close asked them, Town Portal's list's towns named by `towns`
/// (`h3_map_view::engine::portal_towns`).
///
/// # Errors
/// The session's; no view.
pub(crate) fn closed(
    s: &mut dyn Session,
    now: u64,
    (at, hero): (u32, u16),
    (chosen, targets): (Option<(u16, u8)>, Option<Targets>),
    towns: &[(Pos, TownName)],
) -> Result<Closed, String> {
    let Some((spell, mastery)) = chosen else {
        return Ok(Closed::none(at, Vec::new()));
    };
    let Ok(original) = u8::try_from(spell) else {
        return Ok(Closed::none(
            at,
            vec![format!("spell {spell}: none of the original's")],
        ));
    };
    let at_target = targeted(s.rules(), spell, mastery);
    match original {
        // Town Portal's targets in its list of the towns, the others' on the map.
        TOWN_PORTAL if at_target => {
            return dialog(&*s, (original, at, hero), targets, Some(towns));
        }
        _ if at_target => return dialog(&*s, (original, at, hero), targets, None),
        _ => {}
    }
    let before = s.view().ok_or("the session gives no view")?;
    let answer = s.cast(now, hero, spell, None)?;
    let after = s.view().ok_or("the session gives no view")?;
    let (answered, line) = match &answer {
        Ok(events) => (
            Answered::Taken(events),
            format!("spell {spell} cast, {} events told", events.len()),
        ),
        Err(Refusal::Cast(reject)) => (
            Answered::Refused(reject),
            format!("spell {spell} refused: {reject:?}"),
        ),
        Err(Refusal::Other(why)) => {
            return Ok(Closed::none(
                at,
                vec![format!("spell {spell} refused: {why}")],
            ));
        }
    };
    let world = match answered {
        Answered::Taken(events) => viewed(events, original),
        Answered::Refused(_) => None,
    };
    Ok(
        match casts::played((original, at, hero), answered, (&before, &after)) {
            Some(cast) => Closed {
                cast,
                world,
                lines: vec![line],
            },
            None => Closed::none(at, vec![format!("{line}; nothing shown")]),
        },
    )
}

/// The view of the world the engine's `events` of the original's `spell` told its caster's owner
/// (E24 M6 T6g), if any.
fn viewed(events: &[GameEvent], spell: u8) -> Option<world_play::Cast> {
    events.iter().find_map(|event| match event {
        GameEvent::Adventure {
            event: AdventureEvent::WorldViewed { mastery, view, .. },
        } => Some(world_play::Cast {
            spell,
            mastery: *mastery,
            view: view.clone(),
        }),
        _ => None,
    })
}

/// The hosted book's close at `at` on the original's `spell` with a target for the viewer's hero
/// `hero` (E24 M6 T5f2, design-m6 §6.30): the engine's refusal before its target its box (or the
/// close with none where the original shows none), else the cast that opens its dialog on the
/// engine's `targets` or, with `towns`, Town Portal's list of them; the close with none where no
/// targets came or a destination is none of the view's towns.
fn dialog(
    s: &dyn Session,
    (spell, at, hero): (u8, u32, u16),
    targets: Option<Targets>,
    towns: Option<&[(Pos, TownName)]>,
) -> Result<Closed, String> {
    let view = s.view().ok_or("the session gives no view")?;
    let targets = match targets {
        None => {
            return Ok(Closed::none(
                at,
                vec![format!("spell {spell}: no targets came")],
            ));
        }
        Some(Err(Refusal::Other(why))) => {
            return Ok(Closed::none(
                at,
                vec![format!("spell {spell} refused: {why}")],
            ));
        }
        Some(Err(Refusal::Cast(reject))) => {
            let line = format!("spell {spell} refused before its target: {reject:?}");
            let answered = Answered::Refused(&reject);
            return Ok(
                match casts::played((spell, at, hero), answered, (&view, &view)) {
                    Some(cast) => Closed {
                        cast,
                        world: None,
                        lines: vec![line],
                    },
                    None => Closed::none(at, vec![format!("{line}; nothing shown")]),
                },
            );
        }
        Some(Ok(targets)) => targets,
    };
    let Some(tiles) = casts::tiles(&targets) else {
        return Ok(Closed::none(
            at,
            vec![format!("spell {spell}: a target off the map")],
        ));
    };
    let mana = (view.heroes.iter())
        .find(|h| h.id == hero)
        .and_then(|h| h.details.as_ref())
        .map_or(0, |d| i32::from(d.mana));
    let count = tiles.len();
    let cast = match towns {
        None => casts::targeting((spell, at, mana), Some(tiles), None),
        Some(towns) => {
            let Some(gate) = casts::portal_list(&tiles, towns) else {
                let line = format!("spell {spell}: a destination none of the view's towns");
                return Ok(Closed::none(at, vec![line]));
            };
            casts::targeting((spell, at, mana), None, Some(gate))
        }
    };
    Ok(Closed {
        cast,
        world: None,
        lines: vec![format!("spell {spell}: its targets asked, {count} given")],
    })
}

/// The target `asked` chosen in the dialog or list of the cast `cast` (given at the book's close,
/// [`dialog`]) for the viewer's hero `hero`, cast through the session `s` at the host's clock
/// `now` (E24 M6 T5f2, design-m6 §6.30): the engine's answer as the loop's facts
/// (`h3_map_view::casts::answered`; a refusal in words closes it free), the lines it tells.
///
/// # Errors
/// The session's; no view.
pub(crate) fn chosen(
    s: &mut dyn Session,
    now: u64,
    (asked, hero): (&TargetAsked, u16),
    cast: &Cast,
) -> Result<(Cast, Vec<String>), String> {
    let before = s.view().ok_or("the session gives no view")?;
    let at = asked.target;
    let target = WirePos {
        x: u16::from(at.x),
        y: u16::from(at.y),
        level: at.z,
    };
    let spell = cast.spell;
    let answer = s.cast(now, hero, u16::from(spell), Some(target))?;
    let after = s.view().ok_or("the session gives no view")?;
    let tile = (at.x, at.y, at.z);
    let (answered, line) = match &answer {
        Ok(events) => (
            Answered::Taken(events),
            format!(
                "spell {spell} cast at {tile:?}, {} events told",
                events.len()
            ),
        ),
        Err(Refusal::Cast(reject)) => (
            Answered::Refused(reject),
            format!("spell {spell} at {tile:?} refused: {reject:?}"),
        ),
        Err(Refusal::Other(why)) => (
            Answered::Taken(&[]),
            format!("spell {spell} at {tile:?} refused: {why}"),
        ),
    };
    let cast = casts::answered(cast, hero, answered, (&before, &after));
    Ok((cast, vec![line]))
}

/// How long the sound of `cast`'s spell plays in play, ms (E24 M6 T9, design-m6 §6.58), which the
/// map waits for as the original (`h3_map_view::live::Cast::sample`): none where none is heard,
/// no device or the effects off ([`heard`]), and for a name the installation does not hold.
pub(crate) fn sample(
    audio: Option<&(Library, Player)>,
    settings: Option<Settings>,
    (art, cast): (&CastArt, &Cast),
) -> Option<u32> {
    let (library, _) = audio.filter(|(_, player)| heard(player.effects_on, settings))?;
    casts::sound(art, cast.spell)
        .and_then(|name| library.sample(name))
        .map(paint::length_of)
}

/// Whether the effects are heard: the window's own switch `on`, and the host's Sound Volume above 0
/// (`play_sample` 0x59A210 starts no sample at 0, so nothing is waited for).
fn heard(on: bool, settings: Option<Settings>) -> bool {
    on && settings.is_none_or(|s| s.effects > 0)
}

/// The viewer's hero `hero`'s name in `view` as a cast's box writes it (GENRLTXT 334, 337): its
/// own name where the view's looks give one (`h3_map_view::engine::hero_names`), else its type's
/// in `texts`; empty for a hero the view does not hold.
pub(crate) fn hero_name(view: &GameObservation, hero: u16, texts: &Catalogue) -> String {
    let Some(kind) = (view.heroes.iter())
        .find(|h| h.id == hero)
        .and_then(|h| u8::try_from(h.hero_type).ok())
    else {
        return String::new();
    };
    h3_map_view::engine::hero_names(view)
        .remove(&kind)
        .unwrap_or_else(|| texts.text(&status::hero_key(kind), &Args::new()))
}

#[cfg(test)]
mod tests {
    use super::{Settings, heard};

    /// E24 M6 T9: the effects heard with the window's switch and a Sound Volume above 0 alone.
    #[test]
    fn a_cast_waits_for_a_sound_heard_alone() {
        let at = |effects| {
            Some(Settings {
                effects,
                ..Settings::default()
            })
        };
        assert!(heard(true, None) && heard(true, at(1)));
        assert!(!heard(true, at(0)) && !heard(false, at(5)) && !heard(false, None));
    }
}
