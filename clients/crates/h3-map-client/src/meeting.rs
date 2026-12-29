//! `meeting`: the meeting's exchange screen drawn from the engine's view as it opens (E24 M6 T4b1,
//! `docs/epics/E24-design-m6.md` §6.16), for its recordings (`h3map.py meeting`, the runbook's
//! "The meeting"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero `--hero <k>` stepped by one tile (`--step`, the engine's
//! `MoveHero`, `crate::army::stepped`) onto another of Red's heroes, the meeting's screen laid out
//! from Red's view (`h3_map_view::meeting::of` and `layout`, in Red's colours; the map a SoD map,
//! as the situations' writer writes them), drawn alone in the original's profile: its box printed
//! (`box <x> <y> <width> <height>`) and the facts it shows, a line per side (`left` the visitor,
//! `right` the visited: `<side> hero <id> primary <four> morale <m> luck <l> mana <points>
//! experience <n> worn <p>:<frame> ... backpack <frames> ...`). The mouse moved over it first
//! (`--input hover:<x>,<y>`, a point on the screen, in order: `h3_map_view::meeting::Open::moved`),
//! the status line's text printed after the facts (`status <text>`). Since T4b2a (design §6.17)
//! the hero screen's inputs (`click:`, `rpress:` held to the end, `rclick:`, `key:<name>`;
//! `crate::hero::input`): a press's box laid out over the screen (`crate::hero::told_box`), a
//! stack's creature dialog held at the hero screen's place, each with its box printed after the
//! screen's; a portrait's press its hero's screen over the meeting (`crate::hero::Run::show`,
//! Dismiss disabled), the inputs after it the hero screen's (`crate::hero::step`) until it closes,
//! then the meeting laid out again from the engine's view; while it shows its boxes printed after
//! the meeting's, and its status line (`hero-status <text>`). Since T4b2b (design §6.18) every
//! move: Shift's click (`sclick:`), the engine's commands played in-process (a stack's move, split
//! or dismissal, an artifact's move, a combination's assembly or disassembly; each listed,
//! `command`, `refused`), the artifact held on the cursor laid out from the engine's reads
//! (`crate::held`: both heroes as the original shows them, the positions lit on either, the
//! backpacks' refusals), OK's close giving it to the visitor (`given back`); after the inputs
//! both heroes' armies and artifacts (`left army ...`, `left artifacts ...`, `left bag ...`, the
//! same for `right`; while a drop's question shows with its move applied to a copy) and the
//! cursor (`cursor artifact <n>` or `cursor default`), drawn at `--pointer <x>,<y>` while held;
//! the modal creature dialog's creature at `--shown <group>,<frame>`. Once closed nothing is
//! drawn: the lines alone. Since T4b3b (design §6.19) the visited hero may be an ally's (a
//! situation's Red steps onto Blue's of its team): its army and artifacts as Red's view gives
//! them while the meeting is open (`h3_map_view::hero::met`), after the close in its owner's.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_assets::fnt::Font;
use h3_contracts::PlayerId;
use h3_game::Viewer;
use h3_map_view::batch::Batch;
use h3_map_view::battle_chat::{BattleChat, built};
use h3_map_view::clock::said_text;
use h3_map_view::compose::compose;
use h3_map_view::creature::{self, Sources};
use h3_map_view::hero::{self, Kit, Portraits};
use h3_map_view::meeting::{self, Answer, Open};
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::timeline::sent;
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{GameCommand, GameObservation, HeldStep};
use h3_render::Bugs;
use h3_render::text::line_count;
use h3_ui::chat::{ChatKey, Sent};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{MessageBox, Style};
use h3_ui::stats::Memory;
use h3_ui::text::{Args, encode_1252};

use crate::army::{listed, step, stepped};
use crate::creature::{begin, treasury};
use crate::hero::{
    F1, Input, Run, TAB, artifacts_after, held_cursor, input, load, parts, shown_at, told_box,
    upgrade_box,
};
use crate::{files, held};
use h3_battle_client::writes;

/// The command's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The situation (`clients/map/meeting/<id>.toml`).
    pub file: PathBuf,
    /// Red's visiting hero, by its place among Red's heroes in the situation (0 the first).
    pub hero: usize,
    /// The visitor stepped by one tile that way onto the visited hero (the engine's `MoveHero`).
    pub step: [i8; 2],
    /// The installation (the archives, the text tables).
    pub install: PathBuf,
    /// The map client's data folder (the layouts and tables).
    pub map: PathBuf,
    /// The repository's packs.
    pub packs: PathBuf,
    /// The picture written.
    pub out: PathBuf,
    /// The inputs in order (`--input`: the hero screen's, `crate::hero::input`).
    pub inputs: Vec<Input>,
    /// The modal creature dialog's creature shown at this group and frame (`--shown`: the
    /// original's at its capture; T4b2b).
    pub shown: Option<[u32; 2]>,
    /// The mouse there after the inputs (`--pointer`, the harness's; T4b2b): an artifact held on
    /// the cursor drawn there.
    pub pointer: Option<[i32; 2]>,
}

/// An input's text as inputs: a `type:<text>`'s characters each, `wait:<ms>`, else the hero
/// screen's ([`input`]).
fn words(value: &str) -> Option<Vec<Input>> {
    match value.split_once(':') {
        Some(("type", text)) => Some(text.chars().map(Input::Type).collect()),
        Some(("wait", ms)) => ms.parse().ok().map(|ms| vec![Input::Wait(ms)]),
        _ => input(value).map(|input| vec![input]),
    }
}

/// `<a>,<b>` as two numbers.
fn pair<T: std::str::FromStr>(value: &str) -> Option<[T; 2]> {
    let (a, b) = value.split_once(',')?;
    Some([a.parse().ok()?, b.parse().ok()?])
}

impl Options {
    /// Parses `<situation.toml> --step <up|down|left|right> --out <png> [--hero <k>] [--input
    /// <input>]... [--shown <group>,<frame>] [--pointer <x>,<y>] [--install <dir>] [--map <dir>]
    /// [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut hero, mut step_by, mut inputs) = (None, 0, None, Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let (mut shown, mut pointer) = (None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("meeting: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("meeting: `--hero {value}` is no number"))?;
                }
                "--step" => step_by = Some(step(value)?),
                "--input" => inputs.extend(
                    words(value)
                        .ok_or_else(|| format!("meeting: `--input {value}` is no input"))?,
                ),
                "--shown" => {
                    shown = Some(pair(value).ok_or_else(|| format!("meeting: `--shown {value}`"))?);
                }
                "--pointer" => {
                    pointer =
                        Some(pair(value).ok_or_else(|| format!("meeting: `--pointer {value}`"))?);
                }
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("meeting: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("meeting: which situation?")?,
            hero,
            step: step_by.ok_or("meeting: --step is required")?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("meeting: --out is required")?,
            inputs,
            shown,
            pointer,
        })
    }
}

/// Runs the command: what it printed, or the failure.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match draw(options) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("meeting: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The facts the screen shows of `meeting`, a line per side.
fn facts(meeting: &meeting::Meeting) -> Vec<String> {
    ["left", "right"]
        .into_iter()
        .zip(&meeting.heroes)
        .map(|(side, screen)| {
            let worn: Vec<String> = screen
                .worn
                .iter()
                .enumerate()
                .filter_map(|(p, f)| f.map(|f| format!("{p}:{f}")))
                .collect();
            let backpack: Vec<String> = screen.backpack.iter().map(u32::to_string).collect();
            let p = screen.primary;
            format!(
                "{side} hero {} primary {} {} {} {} morale {} luck {} mana {} experience {} worn \
                 {} backpack {}",
                screen.hero,
                p[0],
                p[1],
                p[2],
                p[3],
                screen.morale,
                screen.luck,
                screen.mana[0],
                screen.experience,
                worn.join(" "),
                backpack.join(" "),
            )
        })
        .collect()
}

/// The meeting's screen in the engine's view now, laid out (Red's colours, the viewer's: the
/// situations' human; the situations' maps are SoD's) as the original's, whose recordings it is
/// compared with; with the artifact `held` off hero `.0` on
/// the cursor (T4b2b) both heroes as the original shows them (without it), the positions lit on
/// either, each backpack's refusal (`held::read`) and each drop's question (`hero::dropped`).
fn laid(
    run: &Run<'_>,
    layout: &meeting::MeetingLayout,
    hero: (&hero::HeroLayout, Portraits<'_>),
    held: Option<&Holding>,
) -> Result<(meeting::Meeting, MessageBox), String> {
    let view = view(run, held)?;
    let mut shown = meeting::of(run.sources, &view, hero)
        .ok_or_else(|| format!("no meeting: {:?}", view.decision.as_ref()))?;
    if let Some((off, h, steps)) = held {
        for screen in &mut shown.heroes {
            let onto = screen.hero;
            let read = run.read((*off, onto), (h, steps))?;
            // Its own position lit on the hero it is off (a drop there puts it back).
            let own = hero::Held {
                at: h.at.filter(|_| onto == *off),
                ..*h
            };
            screen.lit = held::lit(&read.takes, &own, &screen.positions);
            held::lift(screen, &read.lifts);
            screen.refusal = read.refusal;
            screen.dropped = hero::dropped(run.sources, &screen.artifacts, h.artifact);
        }
    }
    let shape = (0, true, Bugs::Original);
    let window = meeting::layout(layout, &shown, shape, run.sources.catalogue);
    Ok((shown, window))
}

/// An artifact on the meeting's cursor: the hero it is off, for the engine, itself and what was done
/// since the first was picked up there (`meeting::Open::steps`).
type Holding = (u16, hero::Held, Vec<HeldStep>);

/// The artifact held on `open`'s cursor.
fn held_of(open: &Open) -> Option<Holding> {
    let holding = |(side, held): (usize, &hero::Held)| {
        let off = open.meeting.heroes[side].hero;
        (off, *held, open.steps().to_vec())
    };
    open.held().map(holding)
}

/// The view both heroes are shown of with the artifact `held` on the cursor (`held::read`), else
/// the engine's now.
fn view(run: &Run<'_>, held: Option<&Holding>) -> Result<GameObservation, String> {
    let Some((off, held, steps)) = held else {
        return run.view(0, None);
    };
    run.read((*off, *off), (held, steps)).map(|read| read.view)
}

/// Both heroes' after-state as printed (T4b2b): each side's army (`<side> army
/// <slot>:<number>:<count> ...`) and artifacts (`<side> artifacts <p>:<number> ...`, `<side> bag
/// <number> ...`) in the engine's view (its copy without the artifact held; while a drop's
/// question shows with the drop's move applied: the original's hero wears it then), then the
/// cursor; once `closed` the engine's view (the held artifact given to the visitor).
fn after(
    run: &Run<'_>,
    tables: &h3_view::tables::Tables,
    (open, closed): (&Open, bool),
    positions: &[[u16; hero::POSITIONS]; 2],
) -> Result<Vec<String>, String> {
    let held = held_of(open).filter(|_| !closed);
    let pending = if closed { Vec::new() } else { open.pending() };
    let view = if pending.is_empty() {
        view(run, held.as_ref())?
    } else {
        // (No steps then: a drop whose question shows waits with them, or is the last.)
        let off = held.as_ref().map_or(0, |(off, ..)| *off);
        run.view_after(pending, off, held.as_ref().map(|(_, held, _)| held))?
    };
    let mut lines = Vec::new();
    for (side, name) in ["left", "right"].into_iter().enumerate() {
        let id = open.meeting.heroes[side].hero;
        lines.push(format!("{name} army {}", listed(run.begun, tables, id)));
        // An ally's hero's details are its owner's alone once the meeting closed (GAM-TEM-003,
        // T4b3b): read in its owner's view.
        let owners = owner_view(run, &view, id);
        let artifacts =
            artifacts_after(owners.as_ref().unwrap_or(&view), id, &positions[side], None);
        lines.extend(artifacts.into_iter().take(2).map(|l| format!("{name} {l}")));
    }
    lines.push(open.cursor().filter(|_| !closed).map_or_else(
        || "cursor default".into(),
        |n| format!("cursor artifact {n}"),
    ));
    Ok(lines)
}

/// The view of hero `hero`'s owner when `view` lacks its details (an ally's hero once the
/// meeting closed: T4b3b), none when `view` has them.
fn owner_view(run: &Run<'_>, view: &GameObservation, hero: u16) -> Option<GameObservation> {
    if view
        .heroes
        .iter()
        .any(|h| h.id == hero && h.details.is_some())
    {
        return None;
    }
    let owner = view.adventure.heroes.iter().find(|h| h.id == hero)?.owner;
    let begun = &*run.begun;
    Some(observe(
        &begun.state,
        &begun.rules,
        Viewer::Player(PlayerId::new(owner)),
    ))
}

/// The meeting's host: the hero screen's run (the boxes' kit, the engine's game), the hero screen
/// a portrait opened while it shows and whether the right button opened it, the meeting's layouts,
/// the pointer's last place and whether OK closed the screen.
struct Host<'a, 'b> {
    run: Run<'a>,
    hero: Option<hero::Open>,
    layout: &'b meeting::MeetingLayout,
    shown: (&'b hero::HeroLayout, Portraits<'b>),
    bugs: Bugs,
    point: [i32; 2],
    right: bool,
    closed: bool,
    chat: BattleChat,
    ping: String,
    font: &'b Font,
    /// The frozen clock's time since the screen opened, ms.
    now: i64,
}

impl Host<'_, '_> {
    /// The chat's key `code` stands for (E24 M6 T9: Tab with nothing over the screen; the edit's
    /// while it is open), none for another.
    fn chat_key(&self, open: &Open, code: u8) -> Option<ChatKey> {
        if open.child().is_some() {
            return None;
        }
        match (open.chatting().is_some(), code) {
            (_, TAB) => Some(ChatKey::Open),
            (true, RETURN) => Some(ChatKey::Send),
            (true, ESCAPE) => Some(ChatKey::Cancel),
            (true, F1..) => Some(ChatKey::Whisper(code - F1)),
            _ => None,
        }
    }

    /// The chat's lines drawn where they changed (`swap_manager_proc` 0x5B06C1). The harness's
    /// single scenario names no player: the line begins with its colon.
    fn talk(&mut self, open: &mut Open) {
        if !self.chat.draw(self.now) {
            return;
        }
        let texts = self.run.sources.catalogue;
        let lines: Vec<String> = (self.chat.shown().iter())
            .map(|said| said_text(texts, said, &|_| String::new()))
            .collect();
        let width = i64::from(meeting::TEXT_SIZE[0]);
        let count = |line: &str| line_count(self.font, &encode_1252(line).0, width, self.bugs);
        open.said(built(&lines, count, meeting::TEXT_LINES));
    }

    /// `answer` played: a box, the creature dialog or the split dialog laid out and given, a
    /// portrait's hero screen shown; since T4b2b the engine's commands applied and the screen laid
    /// out again ([`Self::update`]), the held artifact's change laid out, OK's close with the
    /// held artifact given to the visitor.
    fn play(&mut self, open: &mut Open, answer: Answer) -> Result<(), String> {
        match answer {
            Answer::Nothing | Answer::Changed => {}
            Answer::Open(opening) => {
                self.run.lines.push(format!("opened {opening:?}"));
                let child = meeting::child(open, &self.run.kit, &self.run.begun.view, opening);
                open.give(child);
            }
            Answer::Described(text, picture) => {
                let popup = self.run.popup((text, picture))?;
                open.describe(popup);
            }
            Answer::Hero(side) => {
                let id = open.meeting.heroes[side].hero;
                self.run.lines.push(format!("shown hero {id}"));
                self.hero = Some(self.run.show(id, Memory::new(self.bugs))?);
            }
            Answer::Command(command) => self.commands(open, vec![command])?,
            Answer::Commands(commands) => self.commands(open, commands)?,
            Answer::Refresh => {
                self.run.lines.push(format!("held {:?}", open.held()));
                self.update(open)?;
            }
            Answer::Close => {
                self.run.lines.push("closed".into());
                self.give_back(open)?;
                self.closed = true;
            }
        }
        Ok(())
    }

    /// `commands` applied by the engine in order, then the screen laid out again.
    fn commands(&mut self, open: &mut Open, commands: Vec<GameCommand>) -> Result<(), String> {
        for command in commands {
            self.run.lines.push(format!("command {command:?}"));
            if let Some(why) = self.run.apply(command)? {
                self.run.lines.push(format!("refused {why}"));
            }
        }
        self.update(open)
    }

    /// The screen laid out again from the engine's view with the artifact held now and given.
    fn update(&self, open: &mut Open) -> Result<(), String> {
        let held = held_of(open);
        let (shown, window) = laid(&self.run, self.layout, self.shown, held.as_ref())?;
        open.update(window, shown);
        Ok(())
    }

    /// The artifact held on `open`'s cursor given to the visitor at the close
    /// (`swap_manager_close` 0x5AED20: `held::Read::back`), when one is held.
    fn give_back(&mut self, open: &Open) -> Result<(), String> {
        let Some((off, held, steps)) = held_of(open) else {
            return Ok(());
        };
        let visitor = open.meeting.heroes[0].hero;
        let back = self.run.read((off, visitor), (&held, &steps))?.back;
        if let Some(command) = held::give_back_to((off, visitor), (&held, &steps), back) {
            self.run.lines.push(format!("given back {command:?}"));
            if let Some(why) = self.run.apply(command)? {
                self.run.lines.push(format!("refused {why}"));
            }
        }
        Ok(())
    }

    /// `input` given to what shows: the hero screen a portrait opened (at its close the meeting
    /// laid out again from the engine's view, then the mouse's move at the pointer's place, as
    /// the original's: observed, `portrait-exit`), else the meeting (`last` the run's last).
    fn input(&mut self, open: &mut Open, input: Input, last: bool) -> Result<(), String> {
        // Once closed the screen takes nothing (the park's move after OK).
        if self.closed {
            return Ok(());
        }
        if let Input::Hover(at)
        | Input::Click(at, _)
        | Input::RightPress(at)
        | Input::RightClick(at)
        | Input::Press(at)
        | Input::Release(at) = input
        {
            self.point = at;
        }
        if let Some(screen) = &mut self.hero {
            if crate::hero::step(screen, &mut self.run, input, last)? {
                self.hero = None;
                self.run.lines.push("closed hero".into());
                let (shown, window) = laid(&self.run, self.layout, self.shown, None)?;
                let texts = self.run.sources.catalogue;
                open.refresh(window, shown, self.right);
                open.moved(self.point, texts);
            }
            return Ok(());
        }
        let texts = self.run.sources.catalogue;
        let answer = match input {
            Input::Hover(at) => {
                open.moved(at, texts);
                Answer::Nothing
            }
            Input::Click(at, shift) => {
                open.moved(at, texts);
                let pressed = open.press(at, (false, shift), texts);
                self.right = false;
                self.play(open, pressed)?;
                // A hero screen opened at the press (modal) takes the release: nothing.
                if self.hero.is_some() || self.closed {
                    return Ok(());
                }
                open.release()
            }
            Input::RightPress(at) => {
                if !last {
                    return Err(format!("an input after the right press at {at:?}"));
                }
                open.moved(at, texts);
                open.press(at, (true, false), texts)
            }
            Input::RightClick(at) => {
                open.moved(at, texts);
                let pressed = open.press(at, (true, false), texts);
                self.right = true;
                self.play(open, pressed)?;
                if self.hero.is_some() {
                    return Ok(());
                }
                open.right_release()
            }
            Input::Press(at) => {
                open.moved(at, texts);
                self.right = false;
                open.press(at, (false, false), texts)
            }
            Input::Release(at) => {
                open.moved(at, texts);
                open.release()
            }
            Input::Type(c) => open.typed(c),
            Input::Wait(ms) => {
                self.now += i64::from(ms);
                self.talk(open);
                Answer::Nothing
            }
            Input::Key(code) if self.chat_key(open, code).is_some() => {
                let sent_line = self.chat_key(open, code).and_then(|key| open.chat(key));
                if let Some(Sent { to, text }) = sent_line {
                    let (said, _) = sent((to, text), &self.ping, (0, &[0]));
                    self.chat.say(self.now, said);
                    self.talk(open);
                }
                Answer::Nothing
            }
            Input::Key(code) => {
                let by = format!("{code:#x}");
                let down = open.key(Scan::plain(code), &by);
                self.play(open, down)?;
                if self.closed {
                    return Ok(());
                }
                open.key_up(&by)
            }
        };
        self.play(open, answer)
    }
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    stepped(&mut begun, options.step)?;
    let layout = files::load_layout(&options.map)?;
    let map_tables = files::load_tables(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let bugs = Bugs::Original;
    let mut batch = Batch::default();
    let (sizes, question) = parts(&mut batch, &archives, &layout, (&catalogue, bugs))?;
    load(&mut batch, &archives, &layout.meeting.font)?;
    let manifest = begun.manifest.clone();
    let rules = begun.rules.clone();
    let sources = Sources {
        manifest: &manifest,
        rules: &rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let portraits = Portraits {
        large: &map_tables.map.status.portraits,
        small: &map_tables.map.lists.portraits,
    };
    let from = (&archives[..], &layout.message, &map_tables.map, &catalogue);
    let told = |told: &hero::Told, style: Style| told_box(from, (told, style), (0, bugs));
    let asks = |upgrade: &creature::Upgrade| upgrade_box(from, upgrade, (0, bugs)).ok();
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes,
        question: &question,
        upgrade: &asks,
        split: &layout.split,
        quests: &layout.quest_log,
        quick: (&layout.hero_quick_view, &map_tables.map.status),
        told: &told,
        player: 0,
    };
    let visitor = begun.hero;
    // The hero screen a portrait opens: Dismiss disabled (`hero_screen_show`'s edx 1, 0x5B00D6).
    let run = Run::new(
        &mut begun,
        (&sources, kit),
        (&layout.hero, portraits),
        (visitor, true),
    )
    .with_popups(&batch, &layout.message);
    let mut host = Host {
        chat: BattleChat::new(&map_tables.map.clock, &[], [None; 4]).quiet(),
        ping: catalogue.text("map.chat.ping-word", &Args::new()),
        font: batch
            .font(&layout.meeting.font.to_ascii_uppercase())
            .ok_or("the meeting's font is not decoded")?,
        now: 0,
        run,
        hero: None,
        layout: &layout.meeting,
        shown: (&layout.hero, portraits),
        bugs,
        point: [-1, -1],
        right: false,
        closed: false,
    };
    let (shown, window) = laid(&host.run, &layout.meeting, (&layout.hero, portraits), None)?;
    let positions = [shown.heroes[0].positions, shown.heroes[1].positions];
    let mut lines = facts(&shown);
    // The artifacts' moves on: this tool reads its own engine (`crate::held`; E24 M6 T4b4).
    let mut open = Open::new(window, shown, Memory::new(bugs)).with_artifact_moves();
    for (k, &input) in options.inputs.iter().enumerate() {
        host.input(&mut open, input, k + 1 == options.inputs.len())?;
    }
    lines.append(&mut host.run.lines);
    lines.extend(after(&host.run, &tables, (&open, host.closed), &positions)?);
    lines.push(treasury(host.run.begun));
    if host.closed {
        return Ok(lines);
    }
    let mut boxes = open.boxes();
    lines.push(format!("status {}", open.status()));
    shown_at(open.child_mut(), options.shown);
    let mut draws = open.draws(&layout.player_palette);
    if let Some(screen) = &host.hero {
        boxes.extend(screen.boxes());
        lines.push(format!("hero-status {}", screen.status()));
        draws.extend(screen.draws(&layout.player_palette));
    }
    for [x, y, w, h] in boxes {
        lines.push(format!("box {x} {y} {w} {h}"));
    }
    let scene = Scene {
        draws: draws.into_iter().map(Draw::Dialog).collect(),
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs,
    };
    for name in h3_map_view::batch::names(&scene) {
        load(&mut batch, &archives, &name)?;
    }
    load(&mut batch, &archives, &layout.cursor.artifact_def)?;
    let mut screen = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
    // The artifact held on the cursor at the pointer (a box over the screen shows the default).
    if let (Some(at), Some(frame)) = (options.pointer, open.cursor()) {
        held_cursor(&batch, &layout, &mut screen, (at, frame), bugs)?;
    }
    write_png(&options.out, &h3_render::png::encode(&screen))?;
    Ok(lines)
}

fn write_png(out: &Path, png: &[u8]) -> Result<(), String> {
    if let Some(dir) = out.parent() {
        writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    writes::write(out, png).map_err(|e| format!("{}: {e}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_options_parse() {
        let o = Options::parse(&args(
            "s.toml --step right --out o.png --hero 1 --input hover:100,20 --install i --map m \
             --packs p --input hover:-3,4",
        ))
        .unwrap();
        assert_eq!(
            (
                o.file, o.hero, o.step, o.install, o.map, o.packs, o.out, o.inputs
            ),
            (
                PathBuf::from("s.toml"),
                1,
                [1, 0],
                PathBuf::from("i"),
                PathBuf::from("m"),
                PathBuf::from("p"),
                PathBuf::from("o.png"),
                vec![Input::Hover([100, 20]), Input::Hover([-3, 4])]
            )
        );
        let o = Options::parse(&args(
            "s.toml --step left --out o.png --input click:1,2 --input rpress:3,4 \
             --input rclick:5,6 --input key:enter",
        ))
        .unwrap();
        assert_eq!(
            o.inputs,
            vec![
                Input::Click([1, 2], false),
                Input::RightPress([3, 4]),
                Input::RightClick([5, 6]),
                Input::Key(RETURN)
            ]
        );
        assert_eq!((o.shown, o.pointer), (None, None));
        let o = Options::parse(&args(
            "s.toml --step left --out o.png --input sclick:1,2 --shown 3,4 --pointer 5,-6",
        ))
        .unwrap();
        assert_eq!(
            (o.inputs, o.shown, o.pointer),
            (
                vec![Input::Click([1, 2], true)],
                Some([3, 4]),
                Some([5, -6])
            )
        );
        for wrong in ["--shown 3", "--shown x,4", "--pointer 5", "--pointer 5,y"] {
            assert!(
                Options::parse(&args(&format!("s.toml --step up --out o.png {wrong}"))).is_err()
            );
        }
        for wrong in ["tap:1,2", "hover", "hover:1", "hover:x,2", "hover:1,y"] {
            assert!(
                Options::parse(&args(&format!(
                    "s.toml --step up --out o.png --input {wrong}"
                )))
                .is_err()
            );
        }
        assert!(Options::parse(&args("s.toml --out o.png")).is_err());
        assert!(Options::parse(&args("--step up --out o.png")).is_err());
        assert!(Options::parse(&args("s.toml --step up")).is_err());
        assert!(Options::parse(&args("s.toml --step up --out o.png --hero x")).is_err());
        assert!(Options::parse(&args("s.toml --step x --out o.png")).is_err());
        assert!(Options::parse(&args("s.toml --step up --out o.png --wrong 1")).is_err());
        assert!(Options::parse(&args("s.toml --step up --out")).is_err());
    }
}
