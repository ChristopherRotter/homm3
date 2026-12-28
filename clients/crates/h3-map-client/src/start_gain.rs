//! The combination question of a new game's artifact bonus (E24 M6 T9; `docs/epics/E24-design-m6.md`
//! §6.48, §6.69, §6.70): `new_game_heroes` 0x4C03AC gives a colour's first hero a treasure by
//! `hero_give_artifact` with its question's flag set, so a part that completes a combination asks
//! before the map shows: SoD's box over the loading screen, the first human's alone.
//!
//! - **In play** the question is asked in the game (the user, 2026-12-23, `MCL-QUIRK-100`: the
//!   original's place is a slip of its): first thing in the player's own first turn, before the day's
//!   other boxes (`crate::paint::Painter::asks_start`), and of every human whose bonus completed one:
//!   a hot seat's in turn after its cover, a network game's in its own window.
//! - **What was given** the engine tells its owner alone (`GameObservation::bonus_artifact`, v167;
//!   GAM-BON-004): the hero's details as the game began, compared with the same without it
//!   ([`h3_map_view::gained::completed`]).
//! - **Its yes** is the engine's assembly, as every gain's (`crate::gain_play`).
//!
//! `h3-map-view start` draws the question over the loading screen as the original does, its bar as
//! far as the map's read stepped it ([`h3_map_view::layout::Loading`]), for its recordings
//! (`h3map.py start`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::ExitCode;

use h3_battle_client::writes;
use h3_content::Ruleset;
use h3_contracts::PlayerId;
use h3_formats::lod::LodArchive;
use h3_game::{Actor, BonusChoice, GameRuleset, GameSetup, GameState, NoopSink, Viewer};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::FORMAT;
use h3_map_view::gained;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::scene::{Draw as SceneDraw, Scene};
use h3_map_view::tables::ViewArt;
use h3_protocol::map::game::{command_to_engine, observe};
use h3_protocol::wire::game::{ArtifactPlace, GameCommand, GameObservation, Manage};
use h3_render::Bugs;
use h3_render::blit::draw_image;
use h3_render::screen::Screen;
use h3_ui::message::{Key as BoxKey, Open, Style};
use h3_ui::text::Catalogue;
use h3_ui::ui::Draw;

use crate::army_play::decode;
use crate::files;
use crate::host::Host as GameHost;
use crate::hot_seat::{HotSeat, Seats};
use crate::play::Game;
use crate::remote::Online;

/// The recordings' engine seed: the banned treasures leave the bonus's draw one.
const SEED: u64 = 1;

/// A combination a human's hero completed by its start's bonus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Completed {
    pub(crate) hero: u16,
    pub(crate) whole: u32,
}

/// What each human of `game`, begun as `hot`, is asked in its first turn, by player: nothing for a
/// loaded one, saved in its first turn too (the original asks before that turn, so none of its saves
/// holds a question open).
pub(crate) fn of_play(
    game: &Game,
    rules: &GameRuleset,
    hot: &mut HotSeat<'_>,
) -> BTreeMap<PlayerId, Completed> {
    if game.loaded {
        return BTreeMap::new();
    }
    let humans = hot.seats().iter().filter(|seat| seat.human);
    let players: Vec<PlayerId> = humans.map(|seat| seat.player).collect();
    let asked = |player| Some((player, asks(hot, rules, player)?));
    players.into_iter().filter_map(asked).collect()
}

/// What the player of a server's game's seat `online` is asked in its first turn: nothing once the
/// seat is past its game's opening (one taken again), and nothing of a game that went on from a
/// save (`loaded`; E24 M8, design-m8 §8.63).
pub(crate) fn of_seat(
    online: &mut Online,
    rules: &GameRuleset,
    loaded: bool,
) -> BTreeMap<PlayerId, Completed> {
    let player = online.host().player();
    let opening = !loaded && online.opening(player);
    let asked = opening.then(|| asks(online, rules, player)).flatten();
    asked.into_iter().map(|asked| (player, asked)).collect()
}

/// The combination `player`'s starting bonus completed, as its seat of `hot` was told of the game's
/// beginning; asked by nothing else (its hero screens' memory).
fn asks<H: GameHost>(
    hot: &mut Seats<H>,
    rules: &GameRuleset,
    player: PlayerId,
) -> Option<Completed> {
    let asked = completed(hot.first_told(player)?, rules.core())?;
    let mut memory = hot.seat(player)?.combinations.clone();
    memory.insert(asked.whole);
    hot.remember(player, memory);
    Some(asked)
}

/// Whether the hero of `asked` still wears the combination's every part in `view` (another player's
/// turn before the first may have taken one).
pub(crate) fn still(view: &GameObservation, core: &Ruleset, asked: Completed) -> bool {
    let Some(details) = gained::details(view, asked.hero) else {
        return false;
    };
    let mut bare = details.clone();
    bare.worn.iter_mut().for_each(|worn| *worn = None);
    let done = gained::completed(core, (&bare, details), &mut BTreeSet::new());
    done.iter().any(|done| done.whole == asked.whole)
}

/// The combination the artifact of the viewer's starting bonus completes on its hero, as the game
/// begins with `view`: none for another bonus, and where it is no worn part of a combination whose
/// others are all worn.
pub(crate) fn completed(view: &GameObservation, core: &Ruleset) -> Option<Completed> {
    let given = view.bonus_artifact?;
    let details = gained::details(view, given.hero)?;
    let mut before = details.clone();
    match given.place {
        ArtifactPlace::Worn { position } => *before.worn.get_mut(usize::from(position))? = None,
        ArtifactPlace::Backpack { .. } => return None,
    }
    let done = gained::completed(core, (&before, details), &mut BTreeSet::new());
    done.into_iter().next().map(|done| Completed {
        hero: given.hero,
        whole: done.whole,
    })
}

/// The question over the loading screen: what it is drawn from.
pub(crate) struct Asked<'a> {
    layout: &'a AdventureLayout,
    batch: Batch,
    open: Open,
    bugs: Bugs,
}

impl<'a> Asked<'a> {
    /// The question of combination `whole` in player `colour`'s colours, its parts decoded from
    /// `archives`.
    ///
    /// # Errors
    /// A part is in no archive or does not decode; the box does not lay out.
    pub(crate) fn new(
        archives: &[LodArchive<'_>],
        (layout, art, texts): (&'a AdventureLayout, &ViewArt, &Catalogue),
        whole: u32,
        (colour, bugs): (u8, Bugs),
    ) -> Result<Self, String> {
        let told = h3_map_view::hero::assembly(texts, whole);
        let laid = crate::hero::told_box(
            (archives, &layout.message, art, texts),
            (&told, Style::OkCancel),
            (colour, bugs),
        )
        .ok_or("the assembly's question does not lay out")?;
        let open = Open::new(laid);
        let mut batch = Batch::default();
        let scene = Scene {
            draws: (draws(layout, &open).into_iter().map(SceneDraw::Dialog)).collect(),
            view: None,
            cycles: Vec::new(),
            flags: String::new(),
            bugs,
        };
        let full = layout.loading.pieces(layout.loading.full);
        let bar = full.iter().flat_map(h3_ui::paint::names).map(String::from);
        let own = [
            layout.loading.picture.clone(),
            layout.cursor.default_def.clone(),
        ];
        for name in batch::names(&scene).into_iter().chain(bar).chain(own) {
            if batch.sprite(&name).is_none() && batch.picture(&name).is_none() {
                decode(&mut batch, archives, &name)?;
            }
        }
        Ok(Self {
            layout,
            batch,
            open,
            bugs,
        })
    }

    /// The loading screen with its bar's first `pieces`, the question over it while `asked`.
    ///
    /// # Errors
    /// A part is not decoded.
    pub(crate) fn screen(&self, pieces: u32, asked: bool) -> Result<Screen, String> {
        let [width, height] = self.layout.frame;
        let mut screen = Screen::new(width, height, FORMAT).ok_or("no screen")?;
        let loading = &self.layout.loading;
        let picture = (self.batch.picture(&loading.picture))
            .ok_or_else(|| format!("{}: not decoded", loading.picture))?;
        draw_image(&mut screen, picture, 0, 0);
        let question = asked.then(|| draws(self.layout, &self.open));
        for draw in (loading.pieces(pieces).iter()).chain(question.iter().flatten()) {
            h3_ui::paint::draw(&mut screen, draw, &self.batch, self.bugs)?;
        }
        Ok(screen)
    }
}

/// The question's draws.
fn draws(layout: &AdventureLayout, open: &Open) -> Vec<Draw> {
    let shown = &open.message;
    shown.dialog.draws(&shown.shown, &layout.player_palette)
}

/// The recordings' command's options (`h3-map-view start`).
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    held: bool,
    answer: Option<bool>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

impl Options {
    /// Parses `<situation.toml> --out <png> [--held] [--answer <yes|no>] [--install <dir>]
    /// [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut held, mut answer) = (None, false, None);
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            if arg == "--held" {
                held = true;
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("start: `{arg}` needs a value"))?;
            match (arg.as_str(), value.as_str()) {
                ("--answer", "yes") => answer = Some(true),
                ("--answer", "no") => answer = Some(false),
                ("--install", _) => install = Some(PathBuf::from(value)),
                ("--map", _) => map = Some(PathBuf::from(value)),
                ("--packs", _) => packs = Some(PathBuf::from(value)),
                ("--out", _) => out = Some(PathBuf::from(value)),
                _ => return Err(format!("start: unexpected `{arg} {value}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("start: which situation?")?,
            held,
            answer,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("start: --out is required")?,
        })
    }
}

/// Runs the command: what it printed, or the failure.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match alone(options) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("start: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The question of the situation's game begun by the engine with Red's bonus an artifact, in the
/// original's profile: drawn into the file (its OK held with `--held`), the combination told
/// (`asks <number>`); with an answer the hero's worn artifacts after it instead (`worn <numbers>`,
/// in ascending order).
fn alone(options: &Options) -> Result<Vec<String>, String> {
    let artifact = |setup: &mut GameSetup, _: &[String]| {
        if let Some(red) = setup.players.first_mut() {
            red.bonus = Some(BonusChoice::Artifact);
        }
    };
    let folders = (options.install.as_path(), options.packs.as_path());
    let mut begun = crate::creature::begin_with(&options.file, folders, (0, SEED), &artifact)?;
    let red = PlayerId::new(0);
    let view = observe(&begun.state, &begun.rules, Viewer::Player(red));
    let asked = completed(&view, begun.rules.core()).ok_or("no combination completed")?;
    let mut lines = vec![format!("asks {}", asked.whole)];
    if let Some(yes) = options.answer {
        let details = |state: &GameState| {
            let view = observe(state, &begun.rules, Viewer::Player(red));
            gained::details(&view, asked.hero).cloned()
        };
        if yes {
            let worn = details(&begun.state).ok_or("no such hero of Red's")?;
            let at = gained::part_at(begun.rules.core(), &worn, asked.whole).ok_or("no part")?;
            let command = GameCommand::Manage {
                manage: Manage::Assemble {
                    hero: asked.hero,
                    at,
                },
            };
            let command = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
            let (rules, by) = (&begun.rules, Actor::Player(red));
            h3_game::apply(&mut begun.state, rules, by, command, &mut NoopSink)
                .map_err(|e| format!("the assembly refused: {e:?}"))?;
        }
        let after = details(&begun.state).ok_or("no such hero of Red's")?;
        let mut worn: Vec<u16> = after.worn.iter().flatten().map(|a| a.artifact).collect();
        worn.sort_unstable();
        let worn: Vec<String> = worn.iter().map(ToString::to_string).collect();
        lines.push(format!("worn {}", worn.join(",")));
        return Ok(lines);
    }
    let mut tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let bytes = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&bytes)?;
    tables.texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let look = (&layout, &tables.map, &tables.texts);
    let mut shown = Asked::new(&archives, look, asked.whole, (0, Bugs::Original))?;
    if options.held {
        shown.open.key(BoxKey::Ok, "Return");
    }
    let screen = shown.screen(layout.loading.asked, true)?;
    writes::write(&options.out, h3_render::png::encode(&screen))
        .map_err(|e| format!("{}: {e}", options.out.display()))?;
    Ok(lines)
}

#[cfg(test)]
mod tests;
