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
//! (play's) but where the situation puts a hero into a town's garrison ([`Staged`], E24 M7's
//! leftovers, design-m7 §7.83): those heroes' armies and experience the original's game held are
//! kept facts too, and the engine's own commands put the heroes where the harness's write has
//! them.

use h3_contracts::{ArmyStack, PlayerId};
use h3_formats::lod::LodArchive;
use h3_game::{GameRuleset, GameSetup, HeroArmy, Viewer};
use h3_map_view::creature::{Sources, Upgrade};
use h3_map_view::garrison::Bar;
use h3_map_view::hero::{self, Child, Kit as HeroKit, Portraits};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::situation::{HeroSpec, Situation};
use h3_map_view::tables::ViewArt;
use h3_map_view::town::sequence::Input;
use h3_map_view::town::still::Still;
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{
    AdventureCommand, GameCommand, GameManifest, GameObservation, GarrisonHero, HeroInfo, MapHero,
    Pos, TownCommand, TownHeroChange,
};
use h3_render::Bugs;
use h3_ui::message::{MessageBox, Style};
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::ui::Draw;

use super::Engine;
use crate::creature::Begun;
use crate::hero::{Run, step_town, told_box, upgrade_box};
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

/// A town of Red's whose garrison hero a situation gives (E24 M7's leftovers, `MCL-STUB-207`
/// lifted, design-m7 §7.83), for play's facts with `--engine`: the harness writes the hero into
/// the original's town record (`garrison_hero`, from anywhere on the map) or moves it in by play
/// (`enter`), which no map's start holds. The engine's game begins with that hero on the town's
/// entrance and its visitor on the tile below ([`Staged::place`]), then Red's own commands bring
/// them in ([`Staged::commands`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Staged {
    /// The town's anchor.
    pub town: [u8; 2],
    /// The garrison hero's tile in the map.
    garrison: [u8; 2],
    /// The visitor's tile in the map, none without one.
    visitor: Option<[u8; 2]>,
    /// The visitor stands on the entrance from the map's start: it has not visited the town when
    /// the original's screen opens, so its walk in is the opening's visit; one the harness walks
    /// in took its boxes then.
    pub visits: bool,
}

/// The towns of `situation` with a garrison hero, in its order.
pub(super) fn staged(situation: &Situation) -> Vec<Staged> {
    let mut out = Vec::new();
    for town in &situation.towns {
        let entrance = [town.at[0].saturating_sub(2), town.at[1]];
        let red = || situation.heroes.iter().filter(|h| h.owner == 0);
        let ends = |h: &HeroSpec| h.walk.last().copied().unwrap_or(h.at);
        let garrison = match town.garrison_hero {
            Some(at) => red().find(|h| ends(h) == at),
            None => red().find(|h| h.enter && ends(h) == entrance),
        };
        let Some(garrison) = garrison else {
            continue;
        };
        let visitor = red().find(|h| !h.enter && ends(h) == entrance);
        out.push(Staged {
            town: town.at,
            garrison: garrison.at,
            visitor: visitor.map(|h| h.at),
            visits: visitor.is_some_and(|h| h.walk.is_empty()),
        });
    }
    out
}

/// Whether another player's hero of `situation` stands on the entrance of the town at `town` (E24 M7
/// T9: its visitor's bar another player's, which no kept part tells).
pub(super) fn ally_on(situation: &Situation, [x, y]: [u8; 2]) -> bool {
    let entrance = [x.saturating_sub(2), y];
    (situation.heroes.iter())
        .any(|h| h.owner != 0 && h.walk.last().copied().unwrap_or(h.at) == entrance)
}

/// An ally's hero the harness writes into the record of a town of Red's as its garrison hero (E24
/// M7 T9, design-m7 §7.93, `ally-garrison`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Written {
    /// The hero's tile in the map, where the engine's game keeps it.
    at: [u8; 2],
    /// Its player.
    owner: u8,
}

/// The ally's heroes `situation` writes into the garrisons of Red's towns, in the towns' order.
pub(super) fn written(situation: &Situation) -> Vec<Written> {
    let hero = |at: [u8; 2]| {
        let of = situation
            .heroes
            .iter()
            .find(|h| h.at == at && h.owner != 0)?;
        Some(Written {
            at,
            owner: of.owner,
        })
    };
    (situation.towns.iter())
        .filter_map(|t| hero(t.garrison_hero?))
        .collect()
}

impl Written {
    /// The hero laid into Red's `view` whole, as its own player's view of the game `begun` holds
    /// it: its hero screen and its bar's dialogs show no more of it.
    pub(super) fn lay_in(self, view: &mut GameObservation, begun: &Begun) {
        let player = Viewer::Player(PlayerId::new(self.owner));
        let theirs = observe(&begun.state, &begun.rules, player);
        let on = |h: &MapHero| (h.pos.x, h.pos.y) == (self.at[0].into(), self.at[1].into());
        let hero = theirs.adventure.heroes.into_iter().find(on);
        let Some(hero) = hero else { return };
        view.adventure.heroes.retain(|h| h.id != hero.id);
        let known = |h: &HeroInfo| h.id == hero.id;
        if let Some(info) = theirs.heroes.into_iter().find(known) {
            view.heroes.retain(|h| !known(h));
            view.heroes.push(info);
        }
        view.adventure.heroes.push(hero);
    }
}

/// The towns of `situation` whose garrison hero went in by play (`enter`), so out of its kingdom's
/// list; one the harness wrote into the town's record alone is still listed (E24 M7 T9, recorded:
/// `garrison-hero-screen`, `hero-screen`).
pub(super) fn entered(situation: &Situation) -> Vec<Staged> {
    let mut towns = staged(situation);
    towns.retain(|staged| {
        let spec = situation.towns.iter().find(|t| t.at == staged.town);
        spec.is_some_and(|t| t.garrison_hero.is_none())
    });
    towns
}

impl Staged {
    /// Its garrison hero taken off the map of Red's `view` into the garrison of its town, `town` the
    /// town's id, where the engine's game keeps it on the map (the kept parts' replay).
    pub(super) fn go_in(self, view: &mut GameObservation, town: u16) {
        let heroes = &mut view.adventure.heroes;
        let at = self.garrison.map(u16::from);
        let on = heroes.iter().position(|h| [h.pos.x, h.pos.y] == at);
        let hero = on.map(|k| heroes.remove(k));
        if let Some((id, own)) = hero.and_then(|h| Some((h.id, h.own?))) {
            view.adventure
                .garrison_heroes
                .push(GarrisonHero { town, id, own });
        }
    }

    /// The town's entrance, two columns left of its anchor.
    fn entrance(self) -> Pos {
        Pos {
            x: u16::from(self.town[0].saturating_sub(2)),
            y: u16::from(self.town[1]),
            level: 0,
        }
    }

    /// The tile the visitor walks in from: the one below the entrance.
    fn below(self) -> Pos {
        let entrance = self.entrance();
        Pos {
            y: entrance.y + 1,
            ..entrance
        }
    }

    /// Its heroes placed in an engine game's `setup`: the garrison hero on the entrance, the
    /// visitor below it.
    pub(super) fn place(self, setup: &mut GameSetup) {
        for hero in setup.heroes.iter_mut().filter(|h| h.pos.level == 0) {
            let on = |[x, y]: [u8; 2]| (hero.pos.x, hero.pos.y) == (u16::from(x), u16::from(y));
            let to = if on(self.garrison) {
                self.entrance()
            } else if self.visitor.is_some_and(on) {
                self.below()
            } else {
                continue;
            };
            (hero.pos.x, hero.pos.y) = (to.x, to.y);
        }
    }

    /// Red's commands that bring them in, `view` the game's as placed, `town` the town's id: the
    /// hero on the entrance into the garrison (TWN-ROW-002), then the visitor's step onto it.
    pub(super) fn commands(self, view: &GameObservation, town: u16) -> Vec<GameCommand> {
        let enter = GameCommand::Town {
            command: TownCommand::Heroes {
                town,
                change: TownHeroChange::Enter {},
            },
        };
        let below = self.visitor.map(|_| self.below());
        let visitor = (view.adventure.heroes.iter()).find(|h| Some(h.pos) == below);
        let walk = visitor.map(|hero| GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: hero.id,
                path: vec![self.entrance()],
            },
        });
        core::iter::once(enter).chain(walk).collect()
    }
}

/// The hero screen over the town screen: M6's screen, the hero shown and whether a command was
/// played in it, what its run is laid out with.
pub(super) struct Screen {
    open: hero::Open,
    shown: Shown,
    parts: Parts,
}

/// The hero a screen shows, whether a command was played in it (a move: the facts after it at
/// its close) and what shows topmost (`h3adv.screen_kind`'s names, [`topmost`]).
struct Shown {
    hero: u16,
    moved: bool,
    top: &'static str,
}

/// What shows topmost over a hero screen after a step (E24 M7 T9, recorded, `ally-garrison`): the
/// screen itself without a child of it (`over` false), else what the step's lines `lines` opened,
/// a description's box where they name none, or what showed already (`before`).
fn topmost(over: bool, lines: &[String], before: &'static str) -> &'static str {
    if !over {
        return "hero";
    }
    let opened = lines.iter().rev().find_map(|l| l.strip_prefix("opened "));
    match opened.map(|l| l.split([' ', '(']).next().unwrap_or_default()) {
        Some("Creature") => "creature",
        Some("Split") => "split",
        Some("Quick") => "other",
        Some(_) => "message",
        None if before == "hero" => "message",
        None => before,
    }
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
/// upper's, the lower's): the hero of each type the view tells the numbers of (the viewer's, or
/// since E24 M7 T9 an ally's laid in: `Engine::told`), none for another or none kept.
pub(super) fn bar_heroes(view: &GameObservation, still: &Still) -> [Option<u16>; 2] {
    let of = |kept: i32| {
        let ty = u16::try_from(kept).ok()?;
        (view.heroes.iter())
            .find(|h| h.hero_type == ty && h.facts.is_some())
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
/// battle's tables naming each key's original number): the heroes the kept part `still`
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
    for placed in &mut setup.heroes {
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
        engine.begun.view = engine.told();
        let (manifest, rules) = (engine.begun.manifest.clone(), engine.begun.rules.clone());
        let sources = Sources {
            manifest: &manifest,
            rules: &rules,
            tables: fixed.battle,
            catalogue: fixed.texts,
        };
        let (sizes, question) = town_play::creature_parts(kit, &sources, (0, Bugs::Original))?;
        let parts = Parts {
            manifest,
            rules,
            sizes,
            question,
        };
        let mut shown = Shown {
            hero,
            moved: false,
            top: "hero",
        };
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
        let (open, before) = (&mut self.open, self.shown.top);
        let (closed, top) = run(&self.parts, &mut self.shown, (engine, fixed), |run| {
            let closed = step_town(open, run, input)?;
            Ok((closed, topmost(open.child().is_some(), &run.lines, before)))
        })?;
        self.shown.top = top;
        Ok(closed)
    }

    /// What shows topmost: the screen, or what is over it ([`topmost`]).
    pub(super) const fn top(&self) -> &'static str {
        self.shown.top
    }

    /// Whether the right button holds something over it (the mouse hidden).
    pub(super) fn hides_cursor(&self) -> bool {
        self.open.child().is_some_and(Child::holds)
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
    };
    let layout = fixed.layout;
    let from = (fixed.archives, &layout.message, fixed.art, fixed.texts);
    let red = (0, Bugs::Original);
    let told = |told: &hero::Told, style: Style| told_box(from, (told, style), red);
    let asks = |upgrade: &Upgrade| upgrade_box(from, upgrade, red).ok();
    let kit = HeroKit {
        sources: &sources,
        stats: &layout.stats,
        sizes: parts.sizes,
        question: &parts.question,
        upgrade: &asks,
        split: &layout.split,
        quests: &layout.quest_log,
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
    fn what_shows_topmost_over_a_hero_screen() {
        let lines = |line: &str| vec![String::from("held None"), line.to_owned()];
        let held = lines("opened Creature { slot: 0, dismiss: false, held: true }");
        assert_eq!(topmost(true, &held, "hero"), "creature");
        assert_eq!(topmost(true, &[], "creature"), "creature");
        assert_eq!(topmost(false, &[], "creature"), "hero");
        assert_eq!(topmost(true, &[], "hero"), "message");
        for (line, top) in [
            ("opened Quick(1)", "other"),
            ("opened Split(Shared { .. })", "split"),
            ("opened Told(Tight, Ok)", "message"),
        ] {
            assert_eq!(topmost(true, &lines(line), "hero"), top);
        }
    }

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

    /// The staged towns of the town set's situation `name`.
    fn staged_in(name: &str) -> Vec<Staged> {
        let path = format!(
            "{}/../../map/town/situations/{name}.toml",
            env!("CARGO_MANIFEST_DIR")
        );
        staged(&Situation::parse(&std::fs::read_to_string(path).unwrap()).unwrap())
    }

    #[test]
    fn an_ally_s_hero_on_red_s_town_is_staged_by_none() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../map/town/situations/castle-ally-garrison.toml"
        );
        let situation = Situation::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let blue = Written {
            at: [33, 5],
            owner: 1,
        };
        assert_eq!(written(&situation), [blue]);
        assert_eq!(staged(&situation), []);
        assert!(!ally_on(&situation, [20, 20]));
        let path = path.replace("-garrison", "");
        let situation = Situation::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert!(ally_on(&situation, [20, 20]) && written(&situation).is_empty());
    }

    #[test]
    fn a_situations_garrison_hero_and_its_visitor() {
        // A garrison hero written from elsewhere, the visitor on the entrance from the start.
        let town = |garrison, visitor, visits| Staged {
            town: [20, 20],
            garrison,
            visitor,
            visits,
        };
        let stables = town([5, 5], Some([18, 20]), true);
        assert_eq!(staged_in("hall-build-stables"), [stables]);
        // The visitor walked in by the harness.
        assert_eq!(
            staged_in("castle-heroes"),
            [town([5, 5], Some([18, 23]), false)]
        );
        // Both by play: the first into the garrison.
        assert_eq!(
            staged_in("castle-pair"),
            [town([18, 23], Some([18, 24]), false)]
        );
        // Only the second's garrison hero has left the kingdom's list.
        let path = |name| {
            format!(
                "{}/../../map/town/situations/{name}.toml",
                env!("CARGO_MANIFEST_DIR")
            )
        };
        let read = |name| std::fs::read_to_string(path(name)).unwrap();
        let entered = |name| entered(&Situation::parse(&read(name)).unwrap()).len();
        assert_eq!(["castle-heroes", "castle-pair"].map(entered), [0, 1]);
        // A visitor alone, no garrison hero.
        assert_eq!(staged_in("dungeon-visit"), []);
        let pos = |x, y| Pos { x, y, level: 0 };
        assert_eq!(
            (stables.entrance(), stables.below()),
            (pos(18, 20), pos(18, 21))
        );
    }
}
