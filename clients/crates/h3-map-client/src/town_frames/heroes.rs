//! The bars' heroes over the replayed town screen (E24 M7 T6d3, `docs/epics/E24-design-m7.md`
//! §7.52): the portrait's hero screen (mode 4) laid out as M6's (`crate::hero::Run`, Dismiss
//! disabled: `hero_screen_no_dismiss`) from the engine's view at (64, 7) and driven by the
//! sequence's inputs (`crate::hero::step_town`), its moves the engine's commands, a move made in
//! it telling its close to take the facts after it; the bars' heroes as the kept live part names
//! them (a situation's garrison hero is the harness's write: the engine's map holds it on the map,
//! TRAPS); and the engine's game begun with the kept facts the harness wrote into the original's
//! ([`kept_setup`]: the heroes' armies, the experience the new game drew).
//!
//! *Provisional* (the agent's): the kept facts written into the engine's setup, as the guild's
//! spells and the book's gold are taken from kept parts (`super::windows`); with `--engine` none
//! (play's).

use h3_contracts::{ArmyStack, PlayerId};
use h3_formats::lod::LodArchive;
use h3_game::{GameRuleset, GameSetup, HeroArmy};
use h3_map_view::creature::Sources;
use h3_map_view::garrison::Bar;
use h3_map_view::hero::{self, Kit as HeroKit, Portraits};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::sequence::Input;
use h3_map_view::town::still::Still;
use h3_protocol::wire::game::{GameManifest, GameObservation};
use h3_render::Bugs;
use h3_ui::message::{MessageBox, Style};
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::ui::Draw;

use super::Engine;
use crate::hero::{Run, step_town, told_box};
use crate::town_play;
use crate::town_screen::Kit;

/// What the hero screen is laid out with beside the engine's game: the map client's layout and
/// view art, the battle's asset tables, the catalogue and the archives (its boxes' parts).
#[derive(Clone, Copy)]
pub(super) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub art: &'a ViewArt,
    pub battle: &'a h3_view::tables::Tables,
    pub texts: &'a Catalogue,
    pub archives: &'a [LodArchive<'a>],
}

/// The hero screen over the town screen: M6's screen, the hero shown and whether a command was
/// played in it, what its run is laid out with.
pub(super) struct Screen {
    open: hero::Open,
    shown: Shown,
    parts: Parts,
}

/// The hero a screen shows and whether a command was played in it (a move: the facts after it at
/// its close).
struct Shown {
    hero: u16,
    moved: bool,
}

/// What a screen's run is laid out with beside [`Fixed`]: copies of the engine's manifest and
/// rules (the run borrows the game), the creature dialog's parts, the experience shown.
struct Parts {
    manifest: GameManifest,
    rules: GameRuleset,
    sizes: [[i32; 2]; 2],
    question: MessageBox,
}

/// The ids of the heroes of the bars in `view` as the kept part `still` names them by type (the
/// upper's, the lower's): the viewer's hero of each type, none for a type not the viewer's or
/// none kept.
pub(super) fn bar_heroes(view: &GameObservation, still: &Still) -> [Option<u16>; 2] {
    let of = |kept: i32| {
        let ty = u16::try_from(kept).ok()?;
        (view.heroes.iter())
            .find(|h| h.hero_type == ty && view.hero_list.contains(&h.id))
            .map(|h| h.id)
    };
    [of(still.garrison_hero), of(still.visitor)]
}

/// The heroes' experience the kept `timeline`'s hero screens show, by hero type: at each opening
/// (`top hero`) its name's label (HOTRAITS.TXT's record, the types' from its third line:
/// `[HOTRAITS:<type + 2>]`) and its experience (item 112's).
pub(super) fn kept_experience(timeline: &str) -> Vec<(u16, u32)> {
    let lines: Vec<&str> = timeline.lines().collect();
    let item = |at: &str, id: u16| {
        let head = format!("{at} over-item {id} ");
        let line = lines.iter().find(|l| l.starts_with(&head))?;
        line.split(' ').next_back()
    };
    let mut kept = Vec::new();
    for line in &lines {
        let mut parts = line.split(' ');
        let (Some(at), Some("top"), Some("hero")) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let ty = item(at, hero::NAME)
            .and_then(|l| {
                l.strip_prefix("[HOTRAITS:")?
                    .strip_suffix(']')?
                    .parse::<u16>()
                    .ok()
            })
            .and_then(|record| record.checked_sub(2));
        let experience = item(at, hero::EXPERIENCE).and_then(|e| e.parse().ok());
        if let (Some(ty), Some(experience)) = (ty, experience) {
            kept.push((ty, experience));
        }
    }
    kept
}

/// The kept facts the harness wrote into the original's game written into an engine game's
/// `setup` (E24 M7 T6d3, design-m7 §7.52; `keys` its creature keys by handle, `battle` the
/// battle's tables naming each key's original number): the heroes of Red the kept part `still`
/// names on the bars (by type) their kept armies (a situation's `army`, written after the load:
/// the engine's start draws the type's), the heroes of `experience` (by type) theirs (the
/// original's new game draws it, the engine its own).
pub(super) fn kept_setup(
    setup: &mut GameSetup,
    keys: &[String],
    (still, battle, experience): (&Still, &h3_view::tables::Tables, &[(u16, u32)]),
) {
    let handle = |original: i32| {
        let original = u16::try_from(original).ok()?;
        let at = keys.iter().position(|k| {
            battle
                .creatures
                .get(k)
                .is_some_and(|e| e.original == original)
        })?;
        Some(h3_kernel::Handle::from_raw(u16::try_from(at).ok()?))
    };
    let army = |kept: &[[i32; 2]]| {
        let stacks = (kept.iter().zip(0..))
            .filter_map(|(&[creature, count], slot)| {
                Some(ArmyStack {
                    slot,
                    creature: handle(creature)?,
                    count: u32::try_from(count).ok().filter(|&n| n > 0)?,
                })
            })
            .collect();
        HeroArmy::Custom(stacks)
    };
    let red = PlayerId::new(0);
    for placed in setup.heroes.iter_mut().filter(|h| h.owner == red) {
        let Some(ty) = placed.hero_type.map(|t| i32::from(t.raw())) else {
            continue;
        };
        if ty == still.garrison_hero {
            placed.army = army(&still.garrison_hero_army);
        } else if ty == still.visitor {
            placed.army = army(&still.visitor_army);
        }
        let kept = experience.iter().find(|&&(t, _)| i32::from(t) == ty);
        if let Some(&(_, points)) = kept {
            placed.details.experience = Some(points);
        }
    }
}

impl Screen {
    /// The screen of the bar's hero `hero` over the town screen: the engine's view taken again
    /// (its moves since its begin), the creature dialog's parts decoded by `kit`.
    ///
    /// # Errors
    /// No hero there, a part that does not decode.
    pub(super) fn open(
        engine: &mut Engine,
        fixed: Fixed<'_>,
        hero: Option<u16>,
        kit: &mut Kit<'_>,
    ) -> Result<Self, String> {
        let hero = hero.ok_or("a hero screen of a bar without its hero")?;
        engine.begun.view = engine.view();
        let (manifest, rules) = (engine.begun.manifest.clone(), engine.begun.rules.clone());
        let sources = Sources {
            manifest: &manifest,
            rules: &rules,
            tables: fixed.battle,
            catalogue: fixed.texts,
            roe: engine.begun.roe,
        };
        let (sizes, question) = town_play::creature_parts(kit, &sources, (0, Bugs::Original))?;
        let parts = Parts {
            manifest,
            rules,
            sizes,
            question,
        };
        let mut shown = Shown { hero, moved: false };
        let open = run(&parts, &mut shown, (engine, fixed), |run| {
            run.show(hero, Memory::new(Bugs::Original))
        })?;
        Ok(Self { open, shown, parts })
    }

    /// `input` given to the screen (`crate::hero::step_town`), its commands the engine's: whether
    /// it closed.
    ///
    /// # Errors
    /// The run's.
    pub(super) fn step(
        &mut self,
        engine: &mut Engine,
        fixed: Fixed<'_>,
        input: Input,
    ) -> Result<bool, String> {
        let open = &mut self.open;
        run(&self.parts, &mut self.shown, (engine, fixed), |run| {
            step_town(open, run, input)
        })
    }

    /// Whether a command was played in it (a move: the facts after it at its close).
    pub(super) const fn moved(&self) -> bool {
        self.shown.moved
    }

    /// Its draws in the colours of `players`.
    pub(super) fn draws(&self, players: &str) -> Vec<Draw> {
        self.open.draws(players)
    }
}

/// `f` given a screen's run over the engine's game, laid out with `parts` and `fixed`, the hero
/// `shown` shows: the hero it shows and whether it played a command kept there.
fn run<T>(
    parts: &Parts,
    shown: &mut Shown,
    (engine, fixed): (&mut Engine, Fixed<'_>),
    f: impl FnOnce(&mut Run<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let sources = Sources {
        manifest: &parts.manifest,
        rules: &parts.rules,
        tables: fixed.battle,
        catalogue: fixed.texts,
        roe: engine.begun.roe,
    };
    let layout = fixed.layout;
    let told = |told: &hero::Told, style: Style| {
        told_box(
            (fixed.archives, &layout.message, fixed.art, fixed.texts),
            (told, style),
            (0, Bugs::Original),
        )
    };
    let kit = HeroKit {
        sources: &sources,
        stats: &layout.stats,
        sizes: parts.sizes,
        question: &parts.question,
        split: &layout.split,
        quick: (&layout.hero_quick_view, &fixed.art.status),
        told: &told,
        player: 0,
    };
    let portraits = Portraits {
        large: &fixed.art.status.portraits,
        small: &fixed.art.lists.portraits,
    };
    let mut run = Run::new(
        &mut engine.begun,
        (&sources, kit),
        (&layout.hero, portraits),
        (shown.hero, true),
    );
    let done = f(&mut run)?;
    shown.hero = run.hero();
    shown.moved |= run.lines.iter().any(|l| l.starts_with("command"));
    Ok(done)
}

/// The bar `bar`'s hero id of `heroes` (the upper's, the lower's).
pub(super) const fn of_bar(heroes: [Option<u16>; 2], bar: Bar) -> Option<u16> {
    match bar {
        Bar::Upper => heroes[0],
        Bar::Lower => heroes[1],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kept_hero_screens_experience_by_type() {
        // `hero-screen`'s two screens: Orrin's (the visitor, 70) and Edric's (the garrison hero,
        // 81), the original's new game's draws (seed 1).
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../map/town/timelines/hero-screen.txt"
        );
        let timeline = std::fs::read_to_string(path).unwrap();
        assert_eq!(kept_experience(&timeline), [(0, 70), (2, 81)]);
        let named =
            "600 top hero 0\n600 over-item 1 6 -1 [the map's text]\n600 over-item 112 6 -1 5";
        assert_eq!(kept_experience(named), []);
        assert_eq!(of_bar([Some(1), None], Bar::Upper), Some(1));
        assert_eq!(of_bar([Some(1), None], Bar::Lower), None);
    }
}
