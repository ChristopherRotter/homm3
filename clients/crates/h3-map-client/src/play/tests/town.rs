//! Play's town screen over a session whose answers come late or that refuses its commands (E24 M7
//! T8, R3-6): the in-process host answers `TownScreen` and `TownOffer` at once and refuses nothing
//! the screen offers, so a server's late answer, the hall's click held for its offer and the
//! engine's refusals run here over [`Late`], a session over play's `Viewed`. On the installation's
//! archives (skipped without them).

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use h3_battle_client::game_seat::GameSeat;
use h3_formats::lod::LodArchive;
use h3_game::GameRuleset;
use h3_map_view::clock::{ChatLine, Said};
use h3_map_view::engine::{GameRecord, Leveled, Live};
use h3_map_view::hero::Held;
use h3_map_view::keys::Keys;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::reach::TownOpened;
use h3_map_view::situation::Situation;
use h3_map_view::sound::Cue;
use h3_map_view::tables::ViewArt;
use h3_map_view::timeline::Typed;
use h3_map_view::town::Table;
use h3_map_view::town::panel::TownLayout;
use h3_protocol::wire::game::{
    Amount, Answer, ArmyStack, BookSpell, Decision, GameCommand, GameEvent, GameManifest,
    GameObservation, HeldStep, HeroFacts, MovedArtifact, Moves, Pos as WirePos, Rumour,
    ThievesGuild, TownCommand, TownHeroChange, TownOffer, TownScreen,
};
use h3_render::Bugs;
use h3_sdl::{Event, Key};
use h3_ui::book::Memory as BookMemory;
use h3_ui::message;
use h3_ui::text::Catalogue;

use super::{BUILD_VISIT_PLAY, CASTLE_SHIPYARD, CASTLE_TAVERN, MapFile, SHIP_PLAY, red_view};
use crate::dialogs::{Attended, Closed, Dialog, Input, Settings};
use crate::files;
use crate::held::Read;
use crate::hot_seat::{self, HotSeat};
use crate::paint::Seated;
use crate::play::{End, Kept, begin};
use crate::town_play::{Chain, Facts, Fixed, Halls, Hosted, Sources, opened_town};
use crate::town_screen::Kit;
use crate::window::{self, Ended, KeptMessage, Session, SideClock};

mod ally;
mod gate;
mod market;

/// `castle-smith` (E24 M7 T6a2): Ashford's Blacksmith with a visitor wearing no war machine.
const CASTLE_SMITH: &str = include_str!("../../../../../map/town/situations/castle-smith.toml");
/// `castle-book` (E24 M7 T5b): Ashford's Mage Guild with a visitor without a spell book.
const CASTLE_BOOK: &str = include_str!("../../../../../map/town/situations/castle-book.toml");

/// `ally-play` (E24 M7 T4d2) with Mana Vortexes: Red's Dungeon Ashford, its ally Blue's hero on its
/// entrance from the start, and Red's own hero elsewhere (R8 (a), design-m7 §7.84).
const ALLY_VORTEX: &str = r#"
size = 36
terrain = "grass"
explored = "start"
view = [8, 12, 0]
heroes = [
    { at = [5, 8], map_army = [[0, 10]] },
    { at = [18, 20], owner = 1, map_army = [[0, 10]] },
    { at = [33, 33], owner = 2 },
]
towns = [
    { at = [20, 20], faction = 5, owner = 0, buildings = "capitol", name = "Ashford", bits = [18] },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
select = { hero = [5, 8] }
"#;

/// Which management commands a [`Late`] session refuses.
type Refuses = fn(&GameCommand) -> bool;

/// What a [`Late`] session answers late or refuses, set by the test while the town screen holds
/// the session (since E24 M6 T8 any hosted window, `super::hosted`).
#[derive(Default)]
pub(super) struct Plan {
    /// The town screen's facts' asks still answered none, one each.
    screens: Cell<u32>,
    /// The hall's offer's asks still answered none, one each.
    offers: Cell<u32>,
    /// The asks of a book, a cast's targets, the rumour and the Thieves' Guild still answered
    /// none, one each.
    pub(super) queries: Cell<u32>,
    /// The town screen's facts' asks made.
    asked: Cell<u32>,
    /// The management commands refused (in the host's words, as a server's).
    pub(super) refused: Cell<Option<Refuses>>,
    /// Whether each answer of a decision is refused.
    pub(super) answers_refused: Cell<bool>,
    /// The answers of a decision and the management commands sent, refused or not.
    pub(super) sent: RefCell<Vec<String>>,
    /// Whether the session reads no held artifact (a server's: `Session::artifact_moves` off).
    pub(super) unheld: Cell<bool>,
    /// The session's error at its next reading, its connection dropped.
    pub(super) error: Cell<bool>,
}

/// A session over another (play's `Viewed`) whose town screen's facts and hall's offer come late
/// and whose management refuses as its [`Plan`] says, else the other's.
pub(super) struct Late<'s, 'p> {
    pub(super) inner: &'s mut dyn Session,
    pub(super) plan: &'p Plan,
}

/// One late answer less of `late`: whether it was late.
fn late(late: &Cell<u32>) -> bool {
    let left = late.get();
    late.set(left.saturating_sub(1));
    left > 0
}

impl Session for Late<'_, '_> {
    fn map(&self) -> &Path {
        self.inner.map()
    }

    fn sod(&self) -> bool {
        self.inner.sod()
    }

    fn rules(&self) -> &GameRuleset {
        self.inner.rules()
    }

    fn colour(&self) -> u8 {
        self.inner.colour()
    }

    fn record(&self) -> Result<(GameRecord, Live), String> {
        self.inner.record()
    }

    fn end_turn(&mut self, now: u64) -> Result<Ended, String> {
        self.inner.end_turn(now)
    }

    fn waited(&mut self, now: u64) -> Result<Ended, String> {
        self.inner.waited(now)
    }

    fn waits(&self) -> bool {
        self.inner.waits()
    }

    fn kept(&mut self, now: u64) -> Result<Option<KeptMessage>, String> {
        self.inner.kept(now)
    }

    fn dropped(&mut self, now: u64) -> Result<Vec<String>, String> {
        self.inner.dropped(now)
    }

    fn tick(&mut self, now: u64) -> Result<bool, String> {
        if self.plan.error.get() {
            return Err("the test's connection dropped".into());
        }
        self.inner.tick(now)
    }

    fn leave(&mut self) {
        self.inner.leave();
    }

    fn moves(&mut self, hero: u16) -> Result<Option<Option<Moves>>, String> {
        self.inner.moves(hero)
    }

    fn walk(&mut self, now: u64, hero: u16, path: Vec<WirePos>) -> Result<Option<String>, String> {
        self.inner.walk(now, hero, path)
    }

    fn decision(&self) -> Option<Decision> {
        self.inner.decision()
    }

    fn answer(&mut self, now: u64, answer: Answer) -> Result<Option<String>, String> {
        self.plan.sent.borrow_mut().push(format!("{answer:?}"));
        if self.plan.answers_refused.get() {
            return Ok(Some("the test's host refuses it".into()));
        }
        self.inner.answer(now, answer)
    }

    fn revisit(&mut self, now: u64, hero: u16) -> Result<Option<String>, String> {
        self.inner.revisit(now, hero)
    }

    fn answer_default(&mut self) -> Result<bool, String> {
        self.inner.answer_default()
    }

    fn held_level(&self) -> Option<(Leveled, u8)> {
        self.inner.held_level()
    }

    fn seated(&self) -> Option<&Seated> {
        self.inner.seated()
    }

    fn first_day(&self) -> bool {
        self.inner.first_day()
    }

    fn clock(&self) -> Option<(u32, Option<u32>)> {
        self.inner.clock()
    }

    fn warning_sample(&mut self, read: &mut dyn FnMut() -> Option<u32>) -> Option<u32> {
        self.inner.warning_sample(read)
    }

    fn chat(&mut self, now: u64) -> Vec<ChatLine> {
        self.inner.chat(now)
    }

    fn keep_chat(&mut self, lines: Vec<ChatLine>, ms: u32, now: u64) {
        self.inner.keep_chat(lines, ms, now);
    }

    fn chat_samples(&mut self, read: &mut dyn FnMut() -> [Option<u32>; 3]) -> [Option<u32>; 3] {
        self.inner.chat_samples(read)
    }

    fn humans(&self) -> Vec<u8> {
        self.inner.humans()
    }

    fn say(&mut self, typed: &Typed) -> Result<(), String> {
        self.inner.say(typed)
    }

    fn heard(&mut self) -> Vec<Said> {
        self.inner.heard()
    }

    fn started(&mut self, now: u64) {
        self.inner.started(now);
    }

    fn turn_left(&mut self, now: u64) -> Option<u32> {
        self.inner.turn_left(now)
    }

    fn battle(&mut self, now: u64, battle: u32) -> Option<GameSeat> {
        self.inner.battle(now, battle)
    }

    fn army(&self, hero: u16) -> Option<Vec<ArmyStack>> {
        self.inner.army(hero)
    }

    fn view(&self) -> Option<GameObservation> {
        self.inner.view()
    }

    fn closing_view(&self) -> Option<GameObservation> {
        self.inner.closing_view()
    }

    fn facts(&self, hero: u16) -> Option<HeroFacts> {
        self.inner.facts(hero)
    }

    fn artifact_moves(&self) -> bool {
        !self.plan.unheld.get() && self.inner.artifact_moves()
    }

    fn artifact_held(&self, heroes: (u16, u16), held: &Held, steps: &[HeldStep]) -> Option<Read> {
        self.inner.artifact_held(heroes, held, steps)
    }

    fn combinations(&self) -> BTreeSet<u32> {
        self.inner.combinations()
    }

    fn remember(&mut self, combinations: BTreeSet<u32>) {
        self.inner.remember(combinations);
    }

    fn manage(&mut self, now: u64, command: GameCommand) -> Result<Option<String>, String> {
        self.plan.sent.borrow_mut().push(format!("{command:?}"));
        if self
            .plan
            .refused
            .get()
            .is_some_and(|refused| refused(&command))
        {
            return Ok(Some("the test's host refuses it".into()));
        }
        self.inner.manage(now, command)
    }

    fn town(&mut self, now: u64, command: TownCommand) -> Result<Option<String>, String> {
        self.inner.town(now, command)
    }

    fn offer(&mut self, town: u16) -> Result<Option<Option<TownOffer>>, String> {
        if late(&self.plan.offers) {
            return Ok(None);
        }
        self.inner.offer(town)
    }

    fn town_screen(&mut self, town: u16) -> Result<Option<Option<TownScreen>>, String> {
        self.plan.asked.set(self.plan.asked.get() + 1);
        if late(&self.plan.screens) {
            return Ok(None);
        }
        self.inner.town_screen(town)
    }

    fn book(
        &mut self,
        hero: u16,
        moved: &[MovedArtifact],
    ) -> Result<Option<Option<Vec<BookSpell>>>, String> {
        if late(&self.plan.queries) {
            return Ok(None);
        }
        self.inner.book(hero, moved)
    }

    fn biography(&mut self, hero: u16) -> Result<Option<Option<String>>, String> {
        if late(&self.plan.queries) {
            return Ok(None);
        }
        self.inner.biography(hero)
    }

    fn income(&mut self) -> Result<Option<Option<Vec<Amount>>>, String> {
        if late(&self.plan.queries) {
            return Ok(None);
        }
        self.inner.income()
    }

    fn rumour(&mut self) -> Result<Option<Option<Rumour>>, String> {
        if late(&self.plan.queries) {
            return Ok(None);
        }
        self.inner.rumour()
    }

    fn thieves_guild(&mut self) -> Result<Option<Option<ThievesGuild>>, String> {
        if late(&self.plan.queries) {
            return Ok(None);
        }
        self.inner.thieves_guild()
    }

    fn cast(
        &mut self,
        now: u64,
        hero: u16,
        spell: u16,
        target: Option<WirePos>,
    ) -> Result<window::Cast, String> {
        self.inner.cast(now, hero, spell, target)
    }

    fn cast_targets(&mut self, hero: u16, spell: u16) -> Result<Option<window::Targets>, String> {
        if late(&self.plan.queries) {
            return Ok(None);
        }
        self.inner.cast_targets(hero, spell)
    }

    fn book_memory(&self) -> Option<BookMemory> {
        self.inner.book_memory()
    }

    fn keep_book(&mut self, memory: BookMemory) {
        self.inner.keep_book(memory);
    }

    fn page_turns(&self) -> Option<std::sync::Arc<crate::page_turn::PageTurns>> {
        self.inner.page_turns()
    }

    fn last_events(&self) -> Vec<GameEvent> {
        self.inner.last_events()
    }

    fn lent(&self, hero: u16) -> Option<window::Lent> {
        self.inner.lent(hero)
    }

    fn opening(&mut self, battle: u32) -> Option<GameSeat> {
        self.inner.opening(battle)
    }

    fn serve(&mut self, seat: &mut GameSeat) -> Result<Vec<String>, String> {
        self.inner.serve(seat)
    }

    fn returned(&mut self, now: u64) -> Result<bool, String> {
        self.inner.returned(now)
    }

    fn battle_ran(&mut self, now: u64) -> Option<u32> {
        self.inner.battle_ran(now)
    }

    fn side_clock(&mut self, now: u64, attacker: bool) -> Option<SideClock> {
        self.inner.side_clock(now, attacker)
    }

    fn dialogs(&self) -> bool {
        self.inner.dialogs()
    }

    fn online(&self) -> bool {
        self.inner.online()
    }

    fn system_options(&mut self, now: u64) -> Result<Box<dyn Attended + '_>, String> {
        self.inner.system_options(now)
    }

    fn save(&mut self, now: u64) -> Result<Box<dyn Attended + '_>, String> {
        self.inner.save(now)
    }

    fn dialog_closed(&mut self, closed: Closed) -> Result<Option<End>, String> {
        self.inner.dialog_closed(closed)
    }

    fn settings(&self) -> Option<Settings> {
        self.inner.settings()
    }
}

/// What play's town screen is drawn with (the installation's and the client's data; since E24 M6 T8
/// any hosted window).
#[derive(Clone, Copy)]
pub(super) struct Drawn<'a> {
    pub(super) layout: &'a AdventureLayout,
    pub(super) tables: &'a ViewArt,
    pub(super) battle: &'a h3_view::tables::Tables,
    pub(super) archives: &'a [LodArchive<'a>],
    pub(super) texts: &'a Catalogue,
    pub(super) keys: &'a Keys,
    pub(super) town: &'a (Table, TownLayout),
    pub(super) rules: &'a GameRuleset,
    pub(super) map: &'a h3_map_view::art::MapArt,
    pub(super) manifest: &'a GameManifest,
}

impl Drawn<'_> {
    /// Play's sources with the town screen's answers `screens`.
    pub(super) fn sources<'s>(&'s self, screens: &'s [(u16, TownScreen)]) -> Sources<'s> {
        Sources {
            layout: self.layout,
            tables: self.tables,
            texts: self.texts,
            town: self.town,
            battle: self.battle,
            map: self.map,
            rules: self.rules,
            picks: None,
            bugs: Bugs::Original,
            screens,
        }
    }

    /// The facts of Red's first town in `s`'s view with the answers `screens`, their chain, kit
    /// and halls.
    pub(super) fn opened(
        &self,
        s: &dyn Session,
        screens: &[(u16, TownScreen)],
    ) -> (Chain<Facts>, Kit<'_>, Halls) {
        self.opened_at(s, 0, screens)
    }

    /// [`Drawn::opened`]'s of Red's town at `place` in its list.
    pub(super) fn opened_at(
        &self,
        s: &dyn Session,
        place: usize,
        screens: &[(u16, TownScreen)],
    ) -> (Chain<Facts>, Kit<'_>, Halls) {
        let view = s.view().unwrap();
        let opened = TownOpened::Listed(place);
        let facts = Facts::of(&view, opened, &self.sources(screens), 0).unwrap();
        let mut kit = Kit::new(
            self.town.clone(),
            (self.layout, self.tables, self.texts),
            self.archives,
        )
        .unwrap();
        let halls = Halls::of(&facts, self.rules, &mut kit).unwrap();
        (Chain::new(facts), kit, halls)
    }

    /// What the screen lays its windows out with besides the session's, its halls `halls`.
    pub(super) fn fixed<'f>(&'f self, halls: &'f Halls) -> Fixed<'f> {
        Fixed {
            layout: self.layout,
            tables: self.tables,
            texts: self.texts,
            town: self.town,
            battle: self.battle,
            map: self.map,
            manifest: self.manifest,
            picks: None,
            bugs: Bugs::Original,
            colour: 0,
            halls,
            waiting: false,
            keys: self.keys,
            videos: &[],
            build: None,
        }
    }
}

/// Red's game on the situation `text` (its map written as `name`) begun in play's hot seat with
/// what the screen is drawn with, given to `test` with Red's view; nothing without the
/// installation.
fn with_town(text: &str, name: &str, test: impl FnOnce(&Drawn<'_>, &mut dyn Session)) {
    with_game(text, name, hot_seat::UNLIMITED, test);
}

/// [`with_town`]'s of any situation (E24 M6 T8), its turns timed by `timer`
/// (`h3_game::turn_duration_minutes`' index: 0 a minute).
pub(super) fn with_game(
    text: &str,
    name: &str,
    timer: u8,
    test: impl FnOnce(&Drawn<'_>, &mut dyn Session),
) {
    with_drawn(text, name, |drawn, file| {
        let game = begin(&file.0, None, (4, timer), drawn.rules).unwrap();
        let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
        let mut kept = Kept::default();
        test(
            drawn,
            &mut red_view(&mut hot, (&file.0, drawn.rules), &mut kept),
        );
    });
}

/// What the screen is drawn with on the situation `text`'s map (written as `name`), given to
/// `test` with the map's file; nothing without the installation.
pub(super) fn with_drawn(text: &str, name: &str, test: impl FnOnce(&Drawn<'_>, &MapFile)) {
    let install = files::default_install();
    if !install.join("Data").exists() {
        return;
    }
    let dir = files::default_map();
    let layout = files::load_layout(&dir).unwrap();
    let map_tables = files::load_tables(&dir).unwrap();
    let battle =
        h3_battle_client::assets::load(&dir.join("../assets"), h3_battle_client::assets::ALL)
            .unwrap();
    let lods = files::read_archives(&install).unwrap();
    let archives = files::parse_archives(&lods).unwrap();
    let texts = crate::texts::catalogue(&install, &dir, &archives).unwrap();
    let keys = Keys::original();
    let town = (
        crate::town::load_table(&dir).unwrap(),
        crate::town::load_town_layout(&dir).unwrap(),
    );
    let rules = h3_battle_client::maps::rules().unwrap();
    let situation = Situation::parse(text).unwrap();
    let templates = files::templates(&archives).unwrap();
    let bytes = crate::situation::map_bytes(&situation, &install, &templates).unwrap();
    let temp = std::env::temp_dir().join(format!("h3-map-client-late-{}", std::process::id()));
    fs::create_dir_all(&temp).unwrap();
    let file = MapFile(temp.join(format!("{name}.h3m")));
    fs::write(&file.0, h3_map::writer::gzip(&bytes)).unwrap();
    let (_, raw) = crate::paint::read_map(&file.0).unwrap();
    let map = h3_map_view::art::MapArt::from_raw(&raw).unwrap();
    let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let mut kept = Kept::default();
    let viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
    let manifest = viewed.record().unwrap().0.header.manifest;
    let drawn = Drawn {
        layout: &layout,
        tables: &map_tables.map,
        battle: &battle,
        archives: &archives,
        texts: &texts,
        keys: &keys,
        town: &town,
        rules: &rules,
        map: &map,
        manifest: &manifest,
    };
    test(&drawn, &file);
}

/// Red's `Open` of its first town in `s`: the town.
pub(super) fn open_first(drawn: &Drawn<'_>, s: &mut dyn Session) -> u16 {
    open_at(drawn, s, 0)
}

/// Red's `Open` of its town at `place` of its list in `s`: the town.
fn open_at(drawn: &Drawn<'_>, s: &mut dyn Session, place: usize) -> u16 {
    let opened = TownOpened::Listed(place);
    let town = opened_town(&s.view().unwrap(), opened, &drawn.sources(&[])).unwrap();
    assert_eq!(s.town(0, TownCommand::Open { town }).unwrap(), None);
    town
}

/// The mouse at `at` (the window's event).
pub(super) fn point(at: (i32, i32)) -> Input {
    Input::Event(Event::Pointer(Some(at)), None)
}

/// A left click at `at` at the host's `now`: the mouse there, the button's press and release.
pub(super) fn click(town: &mut dyn Dialog, now: u64, at: (i32, i32)) {
    town.input(&point(at), now);
    for down in [true, false] {
        town.input(&Input::Event(Event::Click { down, at }, None), now);
    }
}

/// The centre of the button `id` of the box over the screen (E24 M7 T9).
fn centre_of(town: &mut Hosted<'_, '_>, id: u16) -> (i32, i32) {
    let [left, top, right, bottom] = (town.box_buttons().into_iter())
        .find(|&(button, _)| button == id)
        .map(|(_, at)| at)
        .unwrap();
    ((left + right) / 2, (top + bottom) / 2)
}

/// The key `k` pressed and released at the host's `now`.
pub(super) fn key(town: &mut dyn Dialog, now: u64, k: Key) {
    town.input(&Input::Event(Event::Key(k), None), now);
    town.input(&Input::Event(Event::KeyUp(k), None), now);
}

/// Whether one of `lines` holds `text`.
pub(super) fn told(lines: &[String], text: &str) -> bool {
    lines.iter().any(|l| l.contains(text))
}

/// The mouse's point.
const AT: (u64, [i32; 2]) = (0, [233, 470]);

#[test]
fn a_late_town_screen_answer_renews_the_screen_but_not_during_a_switch() {
    // `ship-play`'s Ashford opened without its screen's facts (a server's answer not come): asked
    // at each pass, the ship's line once it came; then Up's switch to Briarwood, its answer
    // late at the switch's facts: not asked again while the switch runs, its line after it.
    with_town(SHIP_PLAY, "late-ship", |drawn, viewed| {
        let ashford = open_at(drawn, viewed, 1);
        let (chain, kit, halls) = drawn.opened_at(viewed, 1, &[]);
        let briarwood = chain.item.list[0].town;
        let plan = Plan::default();
        plan.screens.set(2);
        let mut late = Late {
            inner: viewed,
            plan: &plan,
        };
        let given = (&mut late as &mut dyn Session, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        let ship = format!("town {ashford}'s screen: ship true");
        for now in [400, 450] {
            town.tick(now);
            let lines = town.report();
            assert!(!told(&lines, "'s screen:"), "{lines:?}");
        }
        town.tick(500);
        let lines = town.report();
        assert!(told(&lines, &ship), "{lines:?}");
        assert_eq!(plan.asked.get(), 3);
        // Up: the switch's facts asked once, late.
        plan.screens.set(1);
        key(&mut town, 600, Key::Up);
        assert!(town.screen().switching());
        let lines = town.report();
        assert!(told(&lines, "Switch {"), "{lines:?}");
        assert!(!told(&lines, "'s screen:"), "{lines:?}");
        assert_eq!(plan.asked.get(), 4);
        let mut now = 600;
        while town.screen().switching() {
            now += 20;
            town.tick(now);
            assert_eq!(plan.asked.get(), 4, "asked during the switch at {now}");
        }
        assert!(!told(&town.report(), "'s screen:"));
        town.tick(now + 20);
        let lines = town.report();
        let screen = format!("town {briarwood}'s screen: ship false");
        assert!(told(&lines, &screen), "{lines:?}");
    });
}

#[test]
fn hoard_s_town_list_is_the_original_s() {
    // E24 M7 T9 (MCL-Q38 (a), design-m7 §7.92; captured, `start-hoard`'s `town_list = [9, 3]`):
    // Red's Fortress, the map's town 9, before its Castle, 3, by their tiles. Skipped without the
    // installation's map (ADR-0009).
    let map = files::default_install().join("Maps/Hoard.h3m");
    if !map.exists() {
        return;
    }
    let rules = h3_battle_client::maps::rules().unwrap();
    let game = begin(&map, None, (0, hot_seat::UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let mut kept = Kept::default();
    let red = red_view(&mut hot, (&map, &rules), &mut kept);
    assert_eq!(red.towns().unwrap(), [9, 3]);
}

#[test]
fn what_comes_during_a_switch_is_taken_at_its_end() {
    // E24 M7 T9 (the game's input queue): Down again during Down's switch waits for its end, then
    // switches on; Up beside it follows; a press on Exit held then, its release over it the close.
    with_town(SHIP_PLAY, "queued", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let towns = chain.item.listed;
        assert!(towns > 1);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        key(&mut town, 600, Key::Down);
        assert!(town.screen().switching());
        key(&mut town, 700, Key::Up);
        let exit = (768, 559);
        town.input(&point(exit), 710);
        for (now, down) in [(710, true), (720, false)] {
            town.input(&Input::Event(Event::Click { down, at: exit }, None), now);
        }
        town.tick(840);
        assert_eq!(town.screen().list().1, Some(1), "the first switch");
        assert_eq!(town.screen().taken(), 1);
        // Its end: Up's switch begins, Exit's click still waits.
        town.tick(860);
        assert!(town.screen().switching() && town.screen().closed.is_none());
        town.tick(1_100);
        assert_eq!(
            (town.screen().taken(), town.screen().list().1),
            (2, Some(0))
        );
        town.tick(1_140);
        assert!(town.screen().closed.is_some());
        let lines = town.report();
        assert_eq!(lines.iter().filter(|l| l.contains("Switch {")).count(), 2);
    });
}

#[test]
fn the_halls_click_waits_for_its_offer_and_a_refused_build_keeps_its_dialog() {
    // `build-visit-play`'s Fenhollow: the hall's click with its offer late: a key in between drops
    // it (no hall when the offer comes); clicked again, the hall opens once the offer came. The
    // Academy's dialog, Build by Enter refused by the host: the dialog stays, no visit.
    with_town(BUILD_VISIT_PLAY, "late-hall", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let plan = Plan::default();
        let mut late = Late {
            inner: viewed,
            plan: &plan,
        };
        let given = (&mut late as &mut dyn Session, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        town.report();
        let hall = (89, 266);
        plan.offers.set(2);
        click(&mut town, 500, hall);
        assert!(town.screen().hall_open().is_none());
        town.input(&Input::Event(Event::Key(Key::Space), None), 550);
        town.tick(600);
        let lines = town.report();
        assert!(told(&lines, "the hall's click dropped"), "{lines:?}");
        assert!(town.screen().hall_open().is_none());
        // Again, its offer late at the press, the release and a pass: opened at the one after.
        plan.offers.set(3);
        click(&mut town, 700, hall);
        town.tick(800);
        assert!(town.screen().hall_open().is_none());
        town.tick(900);
        let lines = town.report();
        assert!(told(&lines, "the hall of town"), "{lines:?}");
        assert!(town.screen().hall_open().is_some());
        // The Academy's slot, its dialog; Build refused.
        click(&mut town, 1_000, (400, 280));
        town.tick(1_100);
        assert!(town.screen().hall_open().is_some_and(|(_, b)| b.is_some()));
        plan.refused.set(Some(|c| {
            matches!(
                c,
                GameCommand::Town {
                    command: TownCommand::Build { .. }
                }
            )
        }));
        key(&mut town, 1_200, Key::Return);
        town.tick(1_300);
        let lines = town.report();
        assert!(
            told(&lines, "Build") && told(&lines, "refused"),
            "{lines:?}"
        );
        assert!(!told(&lines, "the build's visit"), "{lines:?}");
        assert!(town.screen().hall_open().is_some_and(|(_, b)| b.is_some()));
    });
}

#[test]
fn a_refused_war_machine_shows_no_box() {
    // E24 M7 T8 (R3-2): `castle-smith`'s Blacksmith, Buy refused by the host: no purchase's box,
    // the dialog still open, no facts waiting for a box.
    with_town(CASTLE_SMITH, "late-smith", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let plan = Plan::default();
        plan.refused.set(Some(|c| {
            matches!(
                c,
                GameCommand::Town {
                    command: TownCommand::BuyWarMachine { .. }
                }
            )
        }));
        let mut late = Late {
            inner: viewed,
            plan: &plan,
        };
        let given = (&mut late as &mut dyn Session, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        click(&mut town, 400, (306, 316));
        town.tick(600);
        let lines = town.report();
        assert!(told(&lines, "Buy true"), "{lines:?}");
        click(&mut town, 700, (309, 433));
        town.tick(800);
        let lines = town.report();
        assert!(
            told(&lines, "BuyWarMachine") && told(&lines, "refused"),
            "{lines:?}"
        );
        assert!(town.screen().window_open().is_some());
        assert!(town.screen().popup.is_none());
        assert!(!town.after_box());
    });
}

#[test]
fn the_books_question_acts_on_a_release_over_its_button_alone() {
    // E24 M7 T8 (R3-4): `castle-book`'s guild, its book's question: Yes pressed, the mouse released
    // away from it: no purchase, the question kept, Yes drawn up; pressed and released on Yes: the
    // book bought, the guild opened.
    with_town(CASTLE_BOOK, "book-release", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let plan = Plan::default();
        let mut late = Late {
            inner: viewed,
            plan: &plan,
        };
        let given = (&mut late as &mut dyn Session, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        click(&mut town, 450, (752, 172));
        town.tick(500);
        assert!(town.screen().popup.is_some());
        let yes = centre_of(&mut town, message::YES);
        let away = (100, 100);
        let button = |town: &mut Hosted<'_, '_>, now: u64, down: bool, at: (i32, i32)| {
            town.input(&point(at), now);
            town.input(&Input::Event(Event::Click { down, at }, None), now);
        };
        button(&mut town, 600, true, yes);
        assert!(town.screen().popup.as_ref().is_some_and(|p| p.ok));
        button(&mut town, 700, false, away);
        town.tick(800);
        let lines = town.report();
        assert!(!told(&lines, "BuySpellBook"), "{lines:?}");
        assert!(town.screen().popup.as_ref().is_some_and(|p| !p.ok));
        assert!(town.screen().window_open().is_none());
        // Pressed and released on Yes: bought, the guild.
        button(&mut town, 900, true, yes);
        button(&mut town, 950, false, yes);
        town.tick(1_000);
        let lines = town.report();
        assert!(
            told(&lines, "BuySpellBook") && told(&lines, "taken"),
            "{lines:?}"
        );
        assert!(town.screen().window_open().is_some());
    });
}

#[test]
fn the_town_screens_own_right_presses_hold_their_boxes() {
    // E24 M7 T8 (R4-4): `build-visit-play`'s Fenhollow: a right press on the hall's icon, a cell,
    // the resource bar's amount and the list's slot holds the screen's own box (the cursor hidden,
    // the frame drawn), its release closes it; one on Exit is not taken (the model refuses it).
    with_town(BUILD_VISIT_PLAY, "right-boxes", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let mut frame =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        let mut now = 500;
        for at in [(99, 432), (38, 475), (65, 587), (768, 446)] {
            town.input(&point(at), now);
            town.input(&Input::Event(Event::Key(Key::RightButton), None), now);
            let held = town.screen().popup.as_ref().is_some_and(|p| p.held);
            assert!(held, "{at:?}");
            assert!(town.hides_cursor(), "{at:?}");
            town.draw(&mut frame).unwrap();
            town.input(
                &Input::Event(Event::KeyUp(Key::RightButton), None),
                now + 100,
            );
            assert_eq!(town.screen().popup, None, "{at:?}");
            assert!(!town.hides_cursor(), "{at:?}");
            now += 200;
        }
        // The left button's press ends one too and does nothing else (E24 M6 T9, design-m6 §6.59),
        // nor the right button's release after it.
        town.input(&point((99, 432)), now);
        town.input(&Input::Event(Event::Key(Key::RightButton), None), now);
        assert!(town.hides_cursor());
        let at = (99, 432);
        town.input(
            &Input::Event(Event::Click { down: true, at }, None),
            now + 20,
        );
        assert_eq!(town.screen().popup, None);
        town.input(
            &Input::Event(Event::Click { down: false, at }, None),
            now + 40,
        );
        town.input(
            &Input::Event(Event::KeyUp(Key::RightButton), None),
            now + 60,
        );
        assert!(town.screen().popup.is_none() && town.screen().hall_open().is_none());
        now += 200;
        town.input(&point((760, 555)), now);
        town.input(&Input::Event(Event::Key(Key::RightButton), None), now);
        assert_eq!(town.screen().popup, None);
        let lines = town.report();
        assert!(!told(&lines, "not modelled"), "{lines:?}");
    });
}

#[test]
fn the_town_s_split_dialog_takes_typed_digits() {
    // E24 M7 T9 (design-m7 §7.103: `split_dialog` 0x449E90, the same dialog as M6's):
    // `build-visit-play`'s Fenhollow, its visitor's first stack split onto its fourth slot: the
    // amount typed into the target's edit, a digit taken back, a letter nothing; OK by Enter sends
    // it. Nothing typed before the dialog shows or after it.
    with_town(BUILD_VISIT_PLAY, "split-typed", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let (slot, split, empty) = ((334, 515), (768, 397), (520, 515));
        click(&mut town, 500, slot);
        assert!(!town.types());
        town.input(&Input::Typed('2'), 550);
        click(&mut town, 600, split);
        click(&mut town, 700, empty);
        assert!(town.over_shown() && town.types());
        // The dialog's two edits, (177, 20) + (20, 218) to (177 + 101, 218 + 37), alone: the town
        // steps under it.
        let edits = |town: &mut Hosted<'_, '_>| {
            let mut frame =
                h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
            town.draw(&mut frame).unwrap();
            let row = |y: usize| frame.pixels()[y * 800 + 197..y * 800 + 455].to_vec();
            (238..275).flat_map(row).collect::<Vec<_>>()
        };
        let before = edits(&mut town);
        town.input(&Input::Typed('x'), 750);
        assert!(edits(&mut town) == before);
        town.input(&Input::Typed('1'), 800);
        let one = edits(&mut town);
        assert!(one != before);
        town.input(&Input::Typed('0'), 850);
        assert!(edits(&mut town) != one);
        key(&mut town, 900, Key::BackSpace);
        assert!(edits(&mut town) == one);
        key(&mut town, 1_000, Key::Return);
        assert!(!town.over_shown() && !town.types());
        let lines = town.report();
        assert!(
            told(&lines, "Split {") && told(&lines, "count: 1 }"),
            "{lines:?}"
        );
    });
}

#[test]
fn a_creature_dialogs_description_is_held_over_the_town_s_bars() {
    // The inbox's E24 M6 T6h read-in (design-m7 §7.87): `build-visit-play`'s Fenhollow, its
    // visitor's first stack's creature dialog (the slot twice): the right button held on its
    // morale's picture shows the description over it with no cursor, its release leaves the dialog
    // as it was; one on a point without a text shows nothing; a left press ends a held one, and
    // Enter then closes the dialog.
    with_town(BUILD_VISIT_PLAY, "described", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let slot = (334, 515);
        click(&mut town, 500, slot);
        click(&mut town, 600, slot);
        assert!(town.over_shown());
        let shot = |town: &mut Hosted<'_, '_>| {
            let mut frame =
                h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
            town.draw(&mut frame).unwrap();
            frame
        };
        let right = |town: &mut Hosted<'_, '_>, down: bool, now: u64| {
            let key = Key::RightButton;
            let event = if down {
                Event::Key(key)
            } else {
                Event::KeyUp(key)
            };
            town.input(&Input::Event(event, None), now);
        };
        let (nothing, morale) = ((300, 5), (163, 228));
        town.input(&point(nothing), 610);
        right(&mut town, true, 610);
        assert!(!town.hides_cursor());
        right(&mut town, false, 612);
        town.input(&point(morale), 614);
        let before = shot(&mut town);
        right(&mut town, true, 616);
        assert!(town.hides_cursor());
        assert_ne!(shot(&mut town), before);
        right(&mut town, false, 618);
        assert!(!town.hides_cursor() && town.over_shown());
        assert_eq!(shot(&mut town), before);
        right(&mut town, true, 620);
        assert!(town.hides_cursor());
        town.input(
            &Input::Event(
                Event::Click {
                    down: true,
                    at: morale,
                },
                None,
            ),
            622,
        );
        town.input(
            &Input::Event(
                Event::Click {
                    down: false,
                    at: morale,
                },
                None,
            ),
            624,
        );
        assert!(!town.hides_cursor() && town.over_shown());
        key(&mut town, 700, Key::Return);
        assert!(!town.over_shown());
        let lines = town.report();
        assert!(!told(&lines, "not decoded"), "{lines:?}");
    });
}

#[test]
fn a_press_on_the_halls_resource_bar_shows_its_box() {
    // E24 M7's leftovers (`MCL-STUB-206` lifted, design-m7 §7.82): `build-visit-play`'s Fenhollow's
    // hall: the button down on the kingdom bar's mercury shows its box at the press, the release
    // the box's; a press and release anywhere its OK (as play's boxes over the town); the gold's
    // area's right press a held box, no cursor; the hall under them all along.
    with_town(BUILD_VISIT_PLAY, "hall-bar", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        click(&mut town, 500, (89, 266));
        assert!(town.screen().hall_open().is_some());
        let mut frame =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        town.draw(&mut frame).unwrap();
        let hall = frame.clone();
        town.report();
        town.sounds();
        let left = |town: &mut dyn Dialog, now: u64, down: bool| {
            let at = (130, 587);
            town.input(&Input::Event(Event::Click { down, at }, None), now);
        };
        town.input(&point((130, 587)), 600);
        left(&mut town, 600, true);
        assert!(town.screen().popup.as_ref().is_some_and(|p| !p.held));
        assert!(town.sounds().is_empty(), "the bar is no button");
        town.draw(&mut frame).unwrap();
        assert_ne!(frame, hall);
        left(&mut town, 650, false);
        assert!(town.screen().popup.as_ref().is_some_and(|p| !p.ok));
        // A press beside its OK nothing (E24 M7 T9), its OK by the mouse down, up as the mouse
        // leaves it, down as it comes back, the box gone at a release over it.
        left(&mut town, 660, true);
        left(&mut town, 670, false);
        assert!(town.screen().popup.is_some() && town.sounds().is_empty());
        let ok = centre_of(&mut town, message::OK);
        for (now, input, down) in [
            (700, Some(true), true),
            (710, None, false),
            (720, None, true),
            (750, Some(false), false),
        ] {
            let at = if now == 710 { (10, 10) } else { ok };
            town.input(&point(at), now);
            if let Some(down) = input {
                town.input(&Input::Event(Event::Click { down, at }, None), now);
            }
            let shown = town.screen().popup.as_ref().is_some_and(|p| p.ok);
            assert_eq!(shown, down, "{now}");
        }
        assert_eq!(town.sounds().len(), 2);
        assert!(town.screen().popup.is_none() && town.screen().hall_open().is_some());
        town.input(&point((480, 587)), 800);
        town.input(&Input::Event(Event::Key(Key::RightButton), None), 800);
        assert!(town.screen().popup.as_ref().is_some_and(|p| p.held));
        assert!(town.hides_cursor());
        town.input(&Input::Event(Event::KeyUp(Key::RightButton), None), 900);
        assert!(town.screen().popup.is_none() && town.screen().hall_open().is_some());
        assert!(!town.hides_cursor());
        let lines = town.report();
        assert!(!told(&lines, "not modelled"), "{lines:?}");
        // The hall goes on: Exit's click ends it.
        click(&mut town, 1_000, (772, 576));
        assert!(town.screen().hall_open().is_none());
    });
}

/// The town's resource bar of a drawn frame (`aresbar.pcx` at (3, 575), 22 rows, short of Exit).
fn bar_of(town: &mut dyn Dialog) -> h3_render::screen::Screen {
    let mut frame = h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
    town.draw(&mut frame).unwrap();
    frame.cut([3, 575, 740, 597]).unwrap()
}

#[test]
fn a_boat_s_price_shows_at_its_show_s_end_though_the_answer_comes_in_it() {
    // T6E-6 (0x5D37AE, then 0x5D37C9 to 0x5D3813): `castle-shipyard`'s Ashford, the town screen's
    // answer after Build late (a server's), come while the ship dissolves in: the resource bar
    // keeps the treasury before the price until the show's end, asked again then.
    with_town(CASTLE_SHIPYARD, "late-boat", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let plan = Plan::default();
        let mut late = Late {
            inner: viewed,
            plan: &plan,
        };
        let given = (&mut late as &mut dyn Session, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let before = bar_of(&mut town);
        click(&mut town, 500, (552, 210));
        plan.screens.set(1);
        click(&mut town, 800, (309, 433));
        let lines = town.report();
        assert!(
            told(&lines, "BuildBoat") && told(&lines, "taken"),
            "{lines:?}"
        );
        assert!(town.screen().shows());
        let asked = plan.asked.get();
        let mut now = 800;
        while town.screen().shows() {
            assert_eq!(
                bar_of(&mut town),
                before,
                "the price during the show at {now}"
            );
            now += 40;
            town.tick(now);
        }
        assert_eq!(plan.asked.get(), asked, "not asked again during the show");
        assert_ne!(bar_of(&mut town), before, "the price at the show's end");
        town.tick(now + 40);
        assert!(plan.asked.get() > asked, "asked again after it");
    });
}

#[test]
fn a_hire_s_price_shows_at_once() {
    // T6E-7 (`town_screen_refresh` 0x5D8301 before the dissolve; recorded, `tavern-hire` at
    // 1 700): `castle-tavern`'s Recruit: the resource bar with the price at the click.
    with_town(CASTLE_TAVERN, "hire-price", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let before = bar_of(&mut town);
        click(&mut town, 500, (28, 293));
        click(&mut town, 1_200, (522, 430));
        assert!(told(&town.report(), "closed after a hire"));
        assert!(town.screen().shows() && town.screen().taken() == 0);
        assert_ne!(bar_of(&mut town), before);
    });
}

#[test]
fn a_right_press_after_a_window_s_close_is_where_the_mouse_is() {
    // T6E-5 (0x5D3489 to 0x5D34A5: a press's own point): `castle-tavern`'s Tavern opened, Cancel
    // clicked, the right button pressed with no move since: Cancel's point (the garrison's empty
    // slot under it, nothing shown), not the Tavern's description.
    with_town(CASTLE_TAVERN, "tavern-mouse", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        click(&mut town, 500, (28, 293));
        click(&mut town, 700, (544, 491));
        let lines = town.report();
        assert!(told(&lines, "the tavern dialog closed"), "{lines:?}");
        town.input(&Input::Event(Event::Key(Key::RightButton), None), 800);
        assert_eq!(town.screen().popup, None);
        town.input(&Input::Event(Event::KeyUp(Key::RightButton), None), 900);
    });
}

#[test]
fn an_ally_s_hero_s_vortex_shows_its_box_in_the_viewer_s_town() {
    // R8 (a) (`town_visit_buildings` 0x5BD952: the town's owner human here): Red's opening of its
    // Ashford, its visitor the ally Blue's: the Vortex's box, told by the town's flag.
    with_town(ALLY_VORTEX, "ally-vortex", |drawn, viewed| {
        open_first(drawn, viewed);
        let events = viewed.last_events();
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town =
            Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &events).unwrap();
        let lines = town.report();
        assert!(told(&lines, "the visit's boxes: [Vortex]"), "{lines:?}");
        town.tick(400);
        assert!(town.screen().popup.is_some());
        key(&mut town, 500, Key::Return);
        assert!(town.screen().popup.is_none());
    });
}

#[test]
fn the_garrison_heros_portrait_opens_its_hero_screen_and_holds_its_quick_view() {
    // E24 M7 T8 (R3-1): `build-visit-play`'s Fenhollow, its visitor put into the garrison by the
    // bars' command (`TownHeroChange::Enter`): the upper portrait selected and clicked again opens
    // its hero screen (Escape closes it); a right press on it holds its quick view. Since E24 M6 T8
    // (R2-3) the Skull Helmet it carries picked up there and put back, the screen staying: the
    // session reads a garrison hero's held artifact as one's on the map.
    let first = "{ at = [18, 20], experience = 50 }";
    let carried = "{ at = [18, 20], experience = 50, backpack = [20] }";
    let text = BUILD_VISIT_PLAY.replacen(first, carried, 1);
    assert!(text.contains(carried));
    with_town(&text, "garrison-hero", |drawn, viewed| {
        let town = open_first(drawn, viewed);
        let enter = TownCommand::Heroes {
            town,
            change: TownHeroChange::Enter {},
        };
        assert_eq!(viewed.town(0, enter).unwrap(), None);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let garrison = chain.item.heroes[0].unwrap();
        assert!(chain.item.heroes[1].is_none());
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let portrait = (270, 419);
        click(&mut town, 500, portrait);
        click(&mut town, 600, portrait);
        let lines = town.report();
        let opened = format!("the hero screen of hero {garrison} opened");
        assert!(told(&lines, &opened), "{lines:?}");
        let backpack = (424, 386);
        for held in [Some(20), None] {
            click(&mut town, 650, backpack);
            let lines = town.report();
            assert!(!told(&lines, "the hero screen closed"), "{lines:?}");
            assert_eq!(town.artifact(), held, "{lines:?}");
        }
        key(&mut town, 700, Key::Escape);
        let lines = town.report();
        assert!(told(&lines, "the hero screen closed"), "{lines:?}");
        town.input(&point(portrait), 800);
        town.input(&Input::Event(Event::Key(Key::RightButton), None), 800);
        assert!(town.hides_cursor());
        town.input(&Input::Event(Event::KeyUp(Key::RightButton), None), 900);
        assert!(!town.hides_cursor());
        let lines = town.report();
        assert!(told(&lines, "Quick(Upper)"), "{lines:?}");
        assert!(!told(&lines, "not laid out"), "{lines:?}");
    });
}

#[test]
fn a_visitor_into_the_garrison_and_out_again_is_placed() {
    // E24 M7 T8c (design-m7 §7.64, the hand test of kit m7b): `build-visit-play`'s Fenhollow, its
    // visitor into the garrison by the portraits (`Enter`) and out again (`Leave`): the screen
    // names him placed (`hero_place`), for the close's `town_after`; nothing before the Leave.
    with_town(BUILD_VISIT_PLAY, "placed", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let visitor = chain.item.heroes[1].unwrap();
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let (upper, lower) = ((270, 419), (270, 515));
        click(&mut town, 500, lower);
        click(&mut town, 600, upper);
        let lines = town.report();
        assert!(told(&lines, "change: Enter } } taken"), "{lines:?}");
        assert!(town.placed().is_empty());
        click(&mut town, 700, upper);
        click(&mut town, 800, lower);
        let lines = town.report();
        assert!(told(&lines, "change: Leave } } taken"), "{lines:?}");
        assert_eq!(town.placed(), [visitor]);
    });
}

#[test]
fn a_button_s_press_reaches_play_s_cues_once_at_the_press() {
    // E24 M7 T8b (`h3_ui::press`; the hand test of kit m7a: no map dialog's button sounded):
    // `build-visit-play`'s Fenhollow, its Exit pressed: its `button.wav` play's effect cue
    // (`dialogs::cues`, as the host turns it), once, at the press (its click the release's); the
    // release none.
    with_town(BUILD_VISIT_PLAY, "press-sample", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        // The faction's music asked at the load: taken first.
        let effects = |town: &mut Hosted<'_, '_>| {
            crate::dialogs::cues(town)
                .into_iter()
                .filter(|c| matches!(c, Cue::Effect { .. }))
                .collect::<Vec<_>>()
        };
        assert!(effects(&mut town).is_empty());
        let button = |town: &mut Hosted<'_, '_>, now: u64, down: bool, at: (i32, i32)| {
            town.input(&point(at), now);
            town.input(&Input::Event(Event::Click { down, at }, None), now);
        };
        let exit = (768, 559);
        button(&mut town, 450, true, exit);
        assert_eq!(effects(&mut town), [Cue::effect("button.wav")]);
        assert!(effects(&mut town).is_empty());
        button(&mut town, 500, false, exit);
        assert!(effects(&mut town).is_empty());
    });
}

/// `castle-mixed` (E24 M7 T5b): Ashford with a Fort and its dwellings in every state, no hero in
/// it; its upgraded Guardhouse at (336, 120) (`town-hire.window.txt`'s).
const CASTLE_MIXED: &str = include_str!("../../../../../map/town/situations/castle-mixed.toml");

/// Ashford with a Fort, its Tavern and its Guardhouse, its garrison full of seven other creatures
/// (Archers, Marksmen, Griffins, Swordsmen, Monks, Cavaliers, Angels): a hire there has no room.
const FULL_GARRISON: &str = r#"
size = 36
terrain = "grass"
explored = "start"
view = [8, 12, 0]
heroes = [{ at = [5, 5] }, { at = [5, 8] }, { at = [33, 5], owner = 1 }]
towns = [{ at = [20, 20], faction = 0, owner = 0, buildings = "fort", name = "Ashford", bits = [
    6, 22], garrison = [[2, 5], [3, 1], [4, 3], [6, 2], [8, 1], [10, 1], [12, 1]] }]
bonus = "gold"
resources = [20, 10, 20, 10, 10, 10, 20000]
select = { hero = [5, 8] }
"#;

/// A point of the view's part `[x0, y0, x1, y1]` where `town` hovers `building` (the mouse moved
/// over it at the host's `now`, 4 pixels apart), none where none does.
fn over(
    town: &mut Hosted<'_, '_>,
    now: u64,
    building: u8,
    [x0, y0, x1, y1]: [i32; 4],
) -> Option<(i32, i32)> {
    (y0..y1)
        .step_by(4)
        .flat_map(|y| (x0..x1).step_by(4).map(move |x| (x, y)))
        .find(|&at| {
            town.input(&point(at), now);
            town.screen().hovered == Some(building)
        })
}

/// The host's next pass over `town` after its `now` with the mouse at rest and the map still
/// (`dialogs::host`'s wait, [`crate::dialogs::wait_ms`]): its time, the town ticked then, and
/// whether it was drawn (its drawing changed).
fn pass(town: &mut Hosted<'_, '_>, now: u64, frame: &mut h3_render::screen::Screen) -> (u64, bool) {
    let due = town.due().map(|ms| ms.saturating_sub(now) * 1_000_000);
    let at = now + u64::from(crate::dialogs::wait_ms(None, due, town.waits()));
    town.tick(at);
    let drawn = town.changed();
    if drawn {
        town.draw(frame).unwrap();
    }
    (at, drawn)
}

/// Whether the town's view as last drawn by the model holds a building's outline (a picture
/// past its background).
fn outlined(town: &Hosted<'_, '_>) -> bool {
    let pictures = (town.screen().drawn.iter())
        .filter(|d| matches!(d, h3_ui::ui::Draw::Picture { .. }))
        .count();
    pictures > 1
}

#[test]
fn the_host_wakes_at_the_town_screen_s_deadlines_its_outline_at_the_step_after_the_move() {
    // E24 M7 T8b (K2; `castle-hover`: the outline at the frame step after the move, 0 to 150 ms
    // later): with the mouse at rest the host's passes come at the town's own changes, each one
    // drawn: the map's fade out's steps, the load, the fade in's step and end, then the frame
    // steps 150 ms apart. The mouse onto the upgraded Guardhouse at 620: hovered at once, its
    // outline drawn at the step due at 750 (not at the 250 ms wait's 870); off it at 960: gone at
    // 1050. Escape at 1100 (its release the model's 1101): the closing's fade out's two steps
    // drawn 50 ms apart, the close (the host's, nothing more drawn) 50 after them.
    with_town(CASTLE_MIXED, "due-outline", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        let mut frame =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        let mut now = 0;
        let mut passes = Vec::new();
        while now < 600 {
            let (at, drew) = pass(&mut town, now, &mut frame);
            assert!(drew, "a pass at {at} drew nothing");
            passes.push(at);
            now = at;
        }
        assert_eq!(passes, [50, 100, 150, 200, 250, 300, 450, 600]);
        town.input(&point((336, 120)), 620);
        assert!(town.screen().hovered.is_some());
        assert!(!outlined(&town));
        assert_eq!(pass(&mut town, 620, &mut frame), (750, true));
        assert!(outlined(&town));
        assert_eq!(pass(&mut town, 750, &mut frame), (900, true));
        assert!(outlined(&town));
        town.input(&point((600, 500)), 960);
        assert_eq!(town.screen().hovered, None);
        assert_eq!(pass(&mut town, 960, &mut frame), (1_050, true));
        assert!(!outlined(&town));
        key(&mut town, 1_100, Key::Escape);
        let lines = town.report();
        assert!(told(&lines, "the town screen closed"), "{lines:?}");
        let mut now = 1_100;
        let mut passes = Vec::new();
        while town.closed().is_none() {
            let (at, drew) = pass(&mut town, now, &mut frame);
            passes.push((at - 1_100, drew));
            now = at;
            assert!(passes.len() < 10);
        }
        assert_eq!(passes, [(51, true), (101, true), (151, false)]);
    });
}

#[test]
fn the_town_screen_s_dead_clicks_are_silent_the_tavern_its_dialog() {
    // E24 M7 T8b (K9): `castle-mixed`'s Ashford, the only town of its list: a click on the panel's
    // picture, the hall's icon, a cell, the status bar and a press on the disabled Up: no line
    // that the model refused them, no box; the Tavern's click: its notice until E24 M7 T6e2, its
    // dialog since (no notice).
    with_town(CASTLE_MIXED, "dead-clicks", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let mut now = 500;
        for at in [(20, 400), (99, 432), (38, 475), (400, 563), (768, 422)] {
            click(&mut town, now, at);
            town.tick(now + 50);
            assert_eq!(town.screen().popup, None, "{at:?}");
            now += 100;
        }
        let lines = town.report();
        assert!(!told(&lines, "not modelled"), "{lines:?}");
        assert!(!told(&lines, "its notice"), "{lines:?}");
        let tavern = over(&mut town, now, 5, [0, 230, 160, 374]).unwrap();
        click(&mut town, now + 100, tavern);
        town.tick(now + 200);
        let lines = town.report();
        assert!(!told(&lines, "its notice"), "{lines:?}");
        assert!(told(&lines, "the tavern dialog opened"), "{lines:?}");
        assert!(town.screen().popup.is_none());
    });
}

#[test]
fn a_hire_without_room_shows_its_box_over_the_dialog_kept_open() {
    // E24 M7 T8b (R4; `recruit_dialog_proc`'s purchase, `army_can_take` false): Ashford's garrison
    // full of seven other creatures, its Guardhouse's hire: Max and Recruit refused by the engine
    // (`HireReject::NoRoom`): the no-room box (GENRLTXT 18, a town's) over the dialog, which stays
    // open; the box's OK by Enter, the dialog still open, nothing bought. Under the box the shared
    // deadline stands (design-m7 §7.105), its overdue step at the OK.
    with_town(FULL_GARRISON, "full-garrison", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let guardhouse = over(&mut town, 400, 30, [304, 92, 420, 220]).unwrap();
        click(&mut town, 1_500, guardhouse);
        town.tick(1_600);
        let lines = town.report();
        assert!(told(&lines, "the recruit dialog opened"), "{lines:?}");
        let hire = Some(h3_map_view::town::sequence::Window::Hire);
        assert_eq!(town.screen().window(), hire);
        click(&mut town, 1_700, (309, 345));
        click(&mut town, 1_800, (387, 345));
        let held = town.screen().deadline();
        town.tick(1_990);
        assert_eq!(town.screen().deadline(), held);
        let lines = town.report();
        assert!(told(&lines, "refused: Hire { error: NoRoom"), "{lines:?}");
        assert!(
            told(&lines, "the recruit dialog opened NoRoom"),
            "{lines:?}"
        );
        assert!(!told(&lines, "not laid out"), "{lines:?}");
        assert!(!told(&lines, "the hire closed"), "{lines:?}");
        assert_eq!(town.screen().window(), hire);
        key(&mut town, 2_000, Key::Return);
        assert!(held < 2_000 && town.screen().deadline() >= 2_100);
        town.tick(2_100);
        let lines = town.report();
        assert!(!told(&lines, "the hire closed"), "{lines:?}");
        assert_eq!(town.screen().window(), hire);
    });
}

#[test]
fn an_empty_portal_shows_its_box_and_another_refused_hire_only_its_line() {
    // E24 M7 T8b (R4; `town_portal_hire` 0x5D2A0C): `build-visit-play`'s Fenhollow, its Portal of
    // Summoning holding nothing: its click shows TCOMMAND 30 in an OK box, no hire asked, no
    // window; its OK by Enter. `castle-mixed`'s Guardhouse with the host refusing the hire's
    // opening (one the original cannot reach): its report line, no box, no window.
    with_town(BUILD_VISIT_PLAY, "empty-portal", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let portal = over(&mut town, 400, 22, [687, 177, 800, 374]).unwrap();
        click(&mut town, 1_500, portal);
        town.tick(1_600);
        let lines = town.report();
        assert!(!told(&lines, "Recruit"), "{lines:?}");
        assert!(!told(&lines, "its notice"), "{lines:?}");
        let text = drawn.texts.text(
            h3_map_view::town::sequence::PORTAL_EMPTY,
            &h3_ui::text::Args::new(),
        );
        assert!(!text.is_empty() && !text.contains("portal-empty"), "{text}");
        let popup = town.screen().popup.clone().unwrap();
        assert!(!popup.held);
        assert_eq!(
            popup.shows,
            h3_map_view::town::sequence::Shows::Message {
                text,
                picture: None,
                at: [-1, -1]
            }
        );
        assert_eq!(town.screen().window(), None);
        key(&mut town, 1_700, Key::Return);
        town.tick(1_800);
        assert_eq!(town.screen().popup, None);
    });
    with_town(CASTLE_MIXED, "refused-hire", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let plan = Plan::default();
        plan.refused.set(Some(|c| {
            matches!(
                c,
                GameCommand::Town {
                    command: TownCommand::Recruit { .. }
                }
            )
        }));
        let mut late = Late {
            inner: viewed,
            plan: &plan,
        };
        let given = (&mut late as &mut dyn Session, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        click(&mut town, 500, (336, 120));
        town.tick(600);
        let lines = town.report();
        assert!(
            told(&lines, "Recruit") && told(&lines, "refused: the test's host refuses it"),
            "{lines:?}"
        );
        assert!(!told(&lines, "the recruit dialog opened"), "{lines:?}");
        assert_eq!(town.screen().popup, None);
        assert_eq!(town.screen().window(), None);
    });
}
