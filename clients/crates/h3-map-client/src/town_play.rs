//! The town screen in play (E24 M7 T3a, *provisional*; `docs/epics/E24-design-m7.md` §7.20): the
//! screen of `h3_map_view::town::sequence` hosted in play's window over the map (a
//! [`crate::dialogs::Dialog`], `crate::dialogs::host`: the map still under it), its facts the
//! engine's view's (`h3_map_view::town::played`), its frames the recordings' drawing
//! ([`crate::town_screen::Kit`]).
//!
//! - **The opening:** the map's frame faded out (½ at 50 ms, ¼ at 100: §7.13), the busy cursor
//!   until then; the town's screen from the load at 150, faded in (¼, ½, whole at 250), the
//!   faction's music asked for there ([`Dialog::music`]). The inputs before 250 dropped (the
//!   original's load holds the procedure and flushes the input).
//! - **The inputs** (E24 M7 T9, design-m7 §7.89): the window's left button's press and release the
//!   model's as they come: a button goes down under the mouse, up as it leaves and clicks at a
//!   release over it (the arrows, Split, Exit, the windows' and the boxes', whose places the host
//!   lays out, [`Hosted::box_laid`]); anything else acts at the press (`town_screen_proc`'s
//!   0x200/12); a press beside an OK box's button nothing; the keys Up, Down, Space, Enter and
//!   Escape. The right button only over the fort's
//!   window and the guild (E24 M7 T5d2: a row's hire, a spell's held box), since E24 M7 T6d4 on
//!   the bars (below) and since E24 M7 T8 (R4-4) wherever the town screen holds its own box
//!   (`Screen::right_own`: a building's description box or dwelling's popup, the hall's and the
//!   fort's icons', the list's quick view, the resource bar's, a cell's growth box), each closed
//!   by the release. A left click on a building of the view: its
//!   window (below), a building of T6's its notice (`MCL-STUB-7`); since E24 M7 T8b (K9) one that
//!   opens nothing in the original, an item it does nothing on (the panel's picture, the icons,
//!   the cells, a disabled arrow, no item) nothing, silently, and an empty Portal of Summoning
//!   its box (R4, TCOMMAND 30). An input the model refuses is told in the report.
//! - **A switch** (a slot's press, Up, Down): since E24 M7's T90 read-in (design-m7 §7.56;
//!   MCL-Q304, E09 decision 328) `TownCommand::Switch` sent for the new town through the session
//!   (with a visitor there the visitor, then the garrison hero, learn the guild's spells: the
//!   switch's `town_screen_load` builds the bars, which teach, 0x5C7007; no visit: no `Open`,
//!   `town_screen_proc` 0x5D4319, 0x5D4996, 0x5D4A45), never on another player's turn (no command
//!   there), a refusal told; then the facts from the view with the new town's screen's facts
//!   asked, the target's given first, by its place (`Screen::give`; its view and click map built
//!   at the switch: their DEFs decoded then, during the fade out).
//! - **The town screen's facts** (E24 M7's T90 read-in, design-m7 §7.56; `GameQuery::TownScreen`,
//!   `Session::town_screen`, E09 design §168: the ship, the cells' weeks, the growth box's map
//!   parts, `h3_map_view::town::played`): asked at each load (the opening's after its `Open`, a
//!   switch's; the Castle Gate's arrival is still a notice, `MCL-STUB-7`) and after each command
//!   the screen sends, then given with the facts (a hot seat's at once, so at the load).
//!   *Provisional*: a server's answer not come yet leaves the last one (none at the opening: no
//!   ship, the growths without the map's inputs) and is asked again at each pass, given when it
//!   comes (the facts again, the town shown renewed, `Screen::renew`: the ship from the next frame
//!   step), not during a switch nor while a purchase's facts wait for its box. Asked on another
//!   player's turn too (a query).
//! - **The closing** (Exit's click, Enter's or Escape's release): the town faded out (½ at +50,
//!   ¼ at +100), then the host's [`Dialog::closed`] at +150, the map faded in by play.
//! - **The pace** (E24 M7 T8b, K2): [`Dialog::due`] tells the host the next of these marks and
//!   of the model's own (`Screen::next_due`: its frame steps, a switch's and a build's show's
//!   steps, its windows' ticks), so that its wait for input ends there: the hover's outline at
//!   the frame step after the move, the frames 150 ms apart and every fade's step shown with the
//!   mouse at rest (the host woke only at an input or 250 ms on before).
//! - **The hall** (E24 M7 T4d1, design-m7 §7.29; `MCL-STUB-7` narrowed): a left click on the
//!   hall's building asks the session for the hall's offer (`Session::offer`,
//!   `GameQuery::TownOffer`) and gives the screen the hall's facts from the view and the offer
//!   (`played::hall`) with the art of the town's faction ([`Halls`], given again at each
//!   switch); the hall drawn over the screen with the kingdom's resource bar (the view's
//!   treasury). Build sends `TownCommand::Build` through the session; the facts after it the
//!   view's, the panel's picture and the list as the load drew them (`TownShown::keep_panel`), the
//!   build's show the model's. An engine's refusal of a build (which the hall's own facts never
//!   offer: `build_dialog_run` refuses nothing) is told in the report, the click dropped.
//! - **The fort's window and the guild** (E24 M7 T5d1, design-m7 §7.35; `MCL-STUB-7` narrowed): a
//!   left click on the Fort, Citadel or Castle gives the screen the fort's facts from the view
//!   (`played::fort`: the rows' counts and the Portal, the growths the engine's; each row's DEF
//!   decoded for its steps), on a Mage Guild the guild's (`played::guild`: the slots, the view's
//!   spells, the Aurora) with the spell book's offer to the town's hero (`played::book_offer`);
//!   the windows' art of the town's faction ([`Halls::windows`], given again at each switch), the
//!   rows' groups from the viewer's own generator seeded at the opening. The offer's Yes sends
//!   `TownCommand::BuySpellBook` through the session (the engine teaches the guild's spells, told
//!   in the report), the bars' treasury the view's after it; the question's Yes and No by their
//!   buttons (Enter and Escape for the model).
//! - **The hires** (E24 M7 T5d2, design-m7 §7.36; `MCL-STUB-7` narrowed to T6's buildings): a
//!   left click on a dwelling or a horde, a left or right press on a fort's row or the Portal's
//!   sends `TownCommand::Recruit` through the session (a horde's refused: its creature level's
//!   dwelling, as the replay's) and lays out M6's recruit dialog from the view
//!   (`crate::recruit_play::Recruit`), hosted over the screen or the fort's window while the
//!   model holds its window (`sequence::Window::Hire`: the parent's Exit disabled, the default
//!   cursor): every input the dialog's (the model the mouse's point), its cards stepped when the
//!   screen's shared frames' deadline moves, drawn by the kit as the replay's. A town's dialog
//!   closes after a purchase with the engine's decision (MCL-Q308, E09 T87; the client's own
//!   `Close` dropped at the T90 read-in). At its close after a purchase the
//!   facts after it from the view (the bars, both resource bars; over the fort its rows' counts,
//!   drawn at its next step), then the model's close.
//! - **The Blacksmith and the Skeleton Transformer** (E24 M7 T6a4, design-m7 §7.40; `MCL-STUB-7`
//!   narrowed): a left click on a Blacksmith (or a Stronghold's Ballista Yard) with a visitor gives
//!   the screen its facts from the view and the ruleset (`played::smith`: the machine, Buy enabled
//!   for the viewer's visitor without it while the treasury pays), its machine's standing group
//!   decoded; Buy sends `TownCommand::BuyWarMachine` through the session, the facts after it the
//!   view's once the purchase's box closed (the resource bar drawn again then). A click on a
//!   Necropolis's Transformer gives its targets (`played::transformer`); a stack's creature type's
//!   dialog is laid out from the view as the creature dialog ([`Bars::child`]); Cancel's click,
//!   when the given army changed, sends the dialog's work through the session
//!   ([`Bars::transform`]: each given stack transformed in place, then the army's moves and
//!   splits to Cancel's slots), the facts after it the view's.
//! - **M6's dialogs from the bars** (E24 M7 T6d4, design-m7 §7.54; the model's and the replay's
//!   since T6d3): the selected portrait clicked again opens M6's hero screen of its hero over the
//!   town screen (`crate::hero_play::HeroScreen`, no Dismiss: `hero_screen_no_dismiss`), every
//!   input its own until it closes (its moves, the kingdom list, the artifacts, the Spell Book
//!   through the session), then after a move the facts after it from the view and the model's
//!   close (the town composed whole again). A right press on a portrait's frame holds its hero's
//!   quick view at [`QUICK_AT`], on a stack its creature dialog with the town (no buttons), each
//!   closed by the release. The modal creature dialog offers the engine's Upgrade (the town
//!   screen's answer's, `creature::upgrade`: E24 M7 R6), its question's Yes sending `TownCommand::Upgrade` through the session (the bars and
//!   the resource bar after it the view's); its creature steps at its idle ticks; an
//!   Upgrade disabled for its price stays drawn after its close to the town's next frame step
//!   ([`remnant`]). On another player's turn the hero screen gated
//!   as M8's, the creature dialog's Upgrade and Dismiss disabled; a kept message drops them all.
//! - **The visit's level-ups** (E24 M7 T6d4 part b, design-m7 §7.55; the model's and the
//!   replay's since T6d3): each hero's level-ups after its boxes, from the engine's events of the
//!   visit (an `Open`'s, a hero's entry's walk's: [`levels::visiting`]), each M5's level-up
//!   dialog at (205, 65) in the viewer's colours over the town screen ([`levels::Shown`]) while the
//!   model holds its window (`sequence::Window::LevelUp`): its offer chosen by a press, its OK by
//!   Enter, Escape or a click; the OK of a level with two offers answers the engine's decision
//!   through the session (`Answer::LevelUp` with the offer chosen), the hero's next levels its
//!   answer tells shown at once, then the visit's next step. Never on another player's turn (no
//!   visit there). Since E24 M7 T7c2 (design-m7 §7.60) a build's visit too: the boxes and
//!   level-ups the events of the hall's `TownCommand::Build` tell of the town's heroes, the
//!   model's build show running them before its dissolve (`Screen::build_visit`).
//! - **The market's window** (E24 M7 T6e3, design-m7 §7.75; `MCL-STUB-7` narrowed): the
//!   Marketplace, the Artifact Merchants and the Freelancer's Guild open M6's market window
//!   ([`market`]).
//! - **The Castle Gate** (E24 M7 T6e4, design-m7 §7.81; `MCL-STUB-7` narrowed; [`gate`]): a left
//!   click on an Inferno's with a visitor lays out M6's town list ([`Over::Gate`]), its OK the
//!   session's `TownCommand::CastleGate`, the town gone to shown from the load on
//!   ([`gate::Jumped`]) with the arrival's boxes; the map told at the close of the hero sent.
//!
//! An adapter: it decodes the archives' parts.

use std::cell::OnceCell;
use std::collections::VecDeque;

use h3_content::ResourceId;
use h3_game::GameRuleset;
use h3_map_view::army::{self, Child};
use h3_map_view::art::MapArt;
use h3_map_view::creature::{self as creature_dialog, At, Whose};
use h3_map_view::engine::Creatures;
use h3_map_view::garrison::Bar;
use h3_map_view::keys::Keys;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::live::Date;
use h3_map_view::notice::Notice;
use h3_map_view::panels;
use h3_map_view::reach::{TownAsked, TownOpened};
use h3_map_view::split::{self, Shared};
use h3_map_view::status::StatusArt;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::build::Record;
use h3_map_view::town::panel::{self, TownLayout};
use h3_map_view::town::played::{self, Listed};
use h3_map_view::town::sequence::{self, Input, Key, Opening, Picture, Screen, Timed, Town, Visit};
use h3_map_view::town::sequence::{Ask, Heroes};
use h3_map_view::town::sequence::{Given as Window, HallKit, WindowKit};
use h3_map_view::town::shown::TownShown;
use h3_map_view::town::transformer::{self, Step};
use h3_map_view::town::visit::{Visited, VisitedTown};
use h3_map_view::town::{Table, View};
use h3_protocol::wire::game::{
    Answer as WireAnswer, ArmyCommand, ArmyRef, ArmySlot, Decision, GameCommand, GameEvent,
    GameObservation, Manage, TownArmy, TownCommand, TownHeroChange, TownScreen, UpgradeOffer,
};
use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_sdl::{Event, Key as SdlKey};
use h3_ui::edit::{BACKSPACE, ESCAPE, RETURN, Scan};
use h3_ui::message;
use h3_ui::shipyard::Open as ShipyardOpen;
use h3_ui::split::Answer as SplitAnswer;
use h3_ui::stats::{self, Memory, Steps};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog as Panel, Draw, Item};

use crate::creature_steps;
use crate::dialogs::{Attended, Closed, Dialog, Input as Given, Telling};
use crate::hall::REQUIREMENTS_FONT;
use crate::hero_play::{self, HeroScreen};
use crate::market_play::Market;
use crate::paint::Painter;
use crate::recruit_play::{self, Recruit};
use crate::tavern_play::{self, Place, Tavern};
use crate::town_screen::Kit;
use crate::university_play::{self, University};
use crate::window::Session;

pub(crate) mod gate;
pub(crate) mod levels;
mod market;

/// The shift that leaves nothing of a colour ([`h3_view::shell::start::faded`]).
pub(crate) const BLACK: u8 = 8;
/// The map's fade out at the opening (§7.13): ½ from here…
const MAP_HALF: u32 = 50;
/// …¼ from here to the town's load.
const MAP_QUARTER: u32 = 100;
/// The closing's fade out of the town (`town_screen_done`'s `window_manager_state` 1, 4, 1): ½
/// at +50, ¼ at +100, the map's fade in from +150.
const CLOSE_HALF: u32 = 50;
const CLOSE_QUARTER: u32 = 100;
const CLOSE_END: u32 = 150;

/// Why a screen ends whose viewer's towns are no more those it opened with (E24 M8 T9, R4-2; for
/// play's report).
pub(crate) const LIST_MOVED: &str = "the viewer's towns changed";

/// What play's town screen reads besides the engine's view, read at play's start.
pub(crate) struct Sources<'a> {
    pub layout: &'a AdventureLayout,
    pub tables: &'a ViewArt,
    pub texts: &'a Catalogue,
    pub town: &'a (Table, TownLayout),
    pub battle: &'a h3_view::tables::Tables,
    pub map: &'a MapArt,
    pub rules: &'a GameRuleset,
    pub picks: Option<u64>,
    pub bugs: Bugs,
    /// The town screen's answers so far, by town (E24 M7's T90 read-in, design-m7 §7.56:
    /// `Session::town_screen`; `played::Sources::screens`).
    pub screens: &'a [(u16, TownScreen)],
}

/// The samples play's town screen starts that the map's sound rules do not name (E24 M7 T8b), for
/// the window's sound to decode with the map's: a build's show's `buildtwn`
/// ([`sequence::BUILD_SAMPLE`]) and each creature's death sound in the battle's asset tables
/// `battle` (the Transformer's conversion's, [`played::deaths`]). A level-up's `nwherolv` and the
/// press samples are the map's own.
pub(crate) fn samples(battle: &h3_view::tables::Tables) -> Vec<String> {
    let deaths = played::deaths(battle).into_values();
    core::iter::once(String::from(sequence::BUILD_SAMPLE))
        .chain(deaths)
        .collect()
}

/// The viewer's amounts (wood, mercury, ore, sulfur, crystal, gems, gold) and the date in `view`
/// as the resource bars show them, its month and week by `rules`' calendar (E24 M7 T3a; since
/// T6b4 the Thieves' Guild's kingdom bar's too, `crate::thieves_play`).
pub(crate) fn kingdom_bar(view: &GameObservation, rules: &GameRuleset) -> ([i32; 7], Date) {
    let calendar = rules.adventure().params().calendar();
    let (week_days, month_weeks) = (
        u32::from(calendar.week_days.get()),
        u32::from(calendar.month_weeks.get()),
    );
    let since = view.day.saturating_sub(1);
    let narrow = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
    let date = Date {
        month: narrow(since / (week_days * month_weeks) + 1),
        week: narrow(since / week_days % month_weeks + 1),
        day: calendar.weekday(view.day).get().into(),
    };
    let mut amounts = [0; 7];
    for (amount, &have) in amounts.iter_mut().zip(&view.treasury) {
        *amount = i32::try_from(have).unwrap_or(i32::MAX);
    }
    (amounts, date)
}

/// The facts of one opening, owned (the hosted screen lends them): each town of the screen
/// player's list as the view shows it, their names and music, the panel's dialog (its items'
/// areas), the resource bar's draws and the town opened. Since E24 M7 T4d2 (design-m7 §7.30) a
/// town opened that is not in the list (an ally's at its visit) after the list's towns, at
/// `listed`: the list's frame hidden (`town_screen_list_place` −1), no switch back to it.
pub(crate) struct Facts {
    pub list: Vec<Listed>,
    /// The screen player's towns' count: the list's own places (`list` and `towns` hold one more
    /// for a town opened outside it).
    pub listed: usize,
    /// How the screen was opened: a town outside the list is found again by it
    /// ([`Self::reopened`]).
    pub opened: TownOpened,
    pub towns: Vec<TownShown>,
    pub names: Vec<String>,
    pub musics: Vec<String>,
    pub panel: Panel,
    pub bar: Vec<Draw>,
    /// The kingdom's resource bar over the hall (E24 M7 T4d1: the town layout's, the view's
    /// treasury).
    pub kingdom: Vec<Draw>,
    pub place: usize,
    /// The opened town's garrison hero and visitor (E24 M7 T3a2: the visit's boxes' heroes).
    pub heroes: [Option<u16>; 2],
    /// The town screen's answers they were built with (E24 M7's T90 read-in, design-m7 §7.56).
    pub screens: Vec<(u16, TownScreen)>,
}

impl Facts {
    /// The facts of the view `view` of the town `opened` opened (`map` the map's art, `table` the
    /// town tables' musics), the resource bar in the viewer `colour`'s.
    ///
    /// # Errors
    /// The opened town is not in the viewer's list, a town's facts do not read.
    pub fn of(
        view: &GameObservation,
        opened: TownOpened,
        sources: &Sources<'_>,
        colour: u8,
    ) -> Result<Self, String> {
        let creatures = Creatures::new(sources.rules);
        // An ally's heroes at the towns as the towns' answers tell them (E24 M7 T9).
        let told = played::with_allies(view, sources.screens);
        let view = &*told;
        let played = played::Sources {
            rules: sources.rules,
            art: sources.tables,
            map: sources.map,
            tables: sources.battle,
            creatures: &creatures,
            texts: sources.texts,
            picks: sources.picks,
            town: &sources.town.0,
            screens: sources.screens,
        };
        let mut list = played::list(view, &played);
        let listed = list.len();
        // A town outside the list (an ally's at its visit, E24 M7 T4d2): after the list's, the top
        // 0 (`town_dialog_create` 0x5C352E: the place −1 less one, kept within 0).
        let (place, top) = match place_of(view, &list, opened, sources.map) {
            Some(place) => (place, played::top(place, listed)),
            None => {
                let outside = outside_of(view, opened, &played)
                    .ok_or("the town opened is not in the viewer's list")?;
                list.push(outside);
                (listed, 0)
            }
        };
        let own = &list[..listed];
        let mut towns = (0..listed)
            .map(|p| played::of(view, (own, p, top), &played))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(outside) = list.get(listed) {
            towns.push(played::outside(view, (own, outside, top), &played)?);
        }
        let names = list.iter().map(|l| l.name.clone()).collect();
        let musics = towns
            .iter()
            .map(|t| {
                (sources.town.0.faction(t.faction)).map_or_else(String::new, |f| f.music.clone())
            })
            .collect();
        let (panel, _) = panel::panel(&sources.town.1, &towns[place].panel.facts(), sources.texts);
        let (amounts, date) = kingdom_bar(view, sources.rules);
        let layout = sources.layout;
        let resources = panels::resource_bar_of(
            layout,
            colour,
            Some(&amounts),
            date,
            sources.texts,
            sources.bugs,
        );
        let bar = layout
            .resource_bar
            .draws(&resources, &layout.player_palette);
        let town_layout = &sources.town.1;
        let kingdom = panels::resource_bar_shown(
            &town_layout.kingdom_bar,
            colour,
            (Some(&amounts), date),
            sources.texts,
            sources.bugs,
        );
        let kingdom = town_layout
            .kingdom_bar
            .draws(&kingdom, &town_layout.player_palette);
        let heroes = played::heroes(view, &list[place], sources.screens);
        Ok(Self {
            list,
            listed,
            opened,
            towns,
            names,
            musics,
            panel,
            bar,
            kingdom,
            place,
            heroes,
            screens: sources.screens.to_vec(),
        })
    }

    /// How the town at `place` is opened again for its facts after a change: by its place in the
    /// list, a town outside it as the screen was opened (E24 M7 T4d2).
    pub fn reopened(&self, place: usize) -> TownOpened {
        if place < self.listed {
            TownOpened::Listed(place)
        } else {
            self.opened
        }
    }

    /// The tile of the shown town's visitor, the viewer's (`town_screen_open`'s `hero_select`
    /// after the close), none without one or for an ally's (E24 M7 T8, R3-3).
    pub fn visitor(&self, place: usize) -> Option<[i32; 3]> {
        let town = self.towns.get(place).filter(|t| !t.visitor_ally)?;
        town.visitor.as_ref()?;
        self.list.get(place)?.entrance
    }

    /// The model's town at `place`, its view and click map from `kit`.
    fn town<'f>(&'f self, kit: &mut Kit<'_>, place: usize) -> Result<Town<'f>, String> {
        let shown = self
            .towns
            .get(place)
            .ok_or_else(|| format!("no town at the list's place {place}"))?;
        let (view, map): (View, _) = kit.view(shown)?;
        Ok(Town {
            view,
            buildings: shown.buildings(),
            map,
            place: (place < self.listed).then_some(place),
            facts: shown.hover(&self.names),
            growths: &shown.growths,
            pond: shown.pond,
            music: &self.musics[place],
        })
    }
}

/// The hall's art of the factions of the viewer's towns (E24 M7 T4d1, design-m7 §7.29), owned
/// beside the screen: each faction's record of its buildings (the session's rules') and its
/// pieces' sizes (a build's show's rectangle), the requirements' font.
pub(crate) struct Halls {
    font: Option<h3_assets::fnt::Font>,
    factions: Vec<(u8, Record, std::collections::BTreeMap<String, [i32; 2]>)>,
}

impl Halls {
    /// The halls of the factions of `facts`' towns, each record of `rules`, decoded through
    /// `kit`.
    ///
    /// # Errors
    /// A piece's DEF or the font does not load.
    pub fn of(facts: &Facts, rules: &GameRuleset, kit: &mut Kit<'_>) -> Result<Self, String> {
        kit.load(REQUIREMENTS_FONT)?;
        let font = kit.batch.font(REQUIREMENTS_FONT).cloned();
        let mut factions = Vec::new();
        for faction in facts.towns.iter().map(|t| t.faction) {
            if factions.iter().any(|(f, _, _)| *f == faction) {
                continue;
            }
            if let Some(record) = Record::of(rules, faction) {
                factions.push((faction, record, kit.sizes(faction)?));
            }
        }
        Ok(Self { font, factions })
    }

    /// The hall's art of `faction` with the town tables and layout `town`, none where a part is
    /// missing.
    #[must_use]
    pub fn kit<'a>(
        &'a self,
        (table, layout): &'a (Table, TownLayout),
        faction: u8,
    ) -> Option<HallKit<'a>> {
        let (_, record, sizes) = self.factions.iter().find(|(f, ..)| *f == faction)?;
        Some(HallKit {
            layout: &layout.hall,
            art: table.faction(faction)?.hall.as_ref()?,
            icons: layout.hall_icons.get(usize::from(faction))?,
            build: &layout.build,
            font: self.font.as_ref()?,
            record,
            kingdom: &layout.kingdom_bar,
            sizes,
        })
    }
}

impl Halls {
    /// The fort's and the guild's art of `faction` with the town layout `town` (E24 M7 T5d1, design-m7
    /// §7.35): the layout's `[fort]` and `[guild]`, the faction's hall icons (the rows' pictures),
    /// the kingdom's resource bar; none for a faction without hall icons.
    #[must_use]
    pub fn windows(layout: &TownLayout, faction: u8) -> Option<WindowKit<'_>> {
        Some(WindowKit {
            fort: &layout.fort,
            guild: &layout.guild,
            icons: layout.hall_icons.get(usize::from(faction))?,
            kingdom: &layout.kingdom_bar,
            smith: &layout.smith,
            transformer: &layout.transformer,
            creature_frame: layout.creature_frame,
        })
    }
}

/// What opened the town screen `asked` in the session's view `view` (E24 M8 T9, R4-6): a list's
/// slot by its town's entrance, whose place there the view shown may be behind of (a town lost
/// since on another player's turn); none for a town the viewer's list no longer holds.
pub(crate) fn asked_town(
    view: &GameObservation,
    asked: &TownAsked,
    sources: &Sources<'_>,
) -> Option<TownOpened> {
    let (TownOpened::Listed(_), Some(door)) = (asked.opened, asked.door) else {
        return Some(asked.opened);
    };
    let door = [i32::from(door.x), i32::from(door.y), i32::from(door.z)];
    let list = listed(view, sources);
    let place = list.iter().position(|l| l.entrance == Some(door));
    place.map(TownOpened::Listed)
}

/// The viewer's towns in `view` in its list's order ([`played::list`]).
fn listed(view: &GameObservation, sources: &Sources<'_>) -> Vec<Listed> {
    let creatures = Creatures::new(sources.rules);
    let played = played::Sources {
        rules: sources.rules,
        art: sources.tables,
        map: sources.map,
        tables: sources.battle,
        creatures: &creatures,
        texts: sources.texts,
        picks: sources.picks,
        town: &sources.town.0,
        screens: &[],
    };
    played::list(view, &played)
}

/// The id of the town `opened` opened in the view `view` (its object's anchor a town's of the
/// viewer's list; since E24 M7 T4d2 an ally's at its visit, [`played::visited`]), none where none
/// is.
pub(crate) fn opened_town(
    view: &GameObservation,
    opened: TownOpened,
    sources: &Sources<'_>,
) -> Option<u16> {
    let creatures = Creatures::new(sources.rules);
    let played = played::Sources {
        rules: sources.rules,
        art: sources.tables,
        map: sources.map,
        tables: sources.battle,
        creatures: &creatures,
        texts: sources.texts,
        picks: sources.picks,
        town: &sources.town.0,
        screens: &[],
    };
    let list = played::list(view, &played);
    place_of(view, &list, opened, sources.map)
        .and_then(|p| list.get(p).map(|l| l.town))
        .or_else(|| outside_of(view, opened, &played).map(|l| l.town))
}

/// The town `opened` opened on the map (its object) in `view` that is not in the viewer's list:
/// an ally's whose buildings the view shows ([`played::visited`]); none for a list's opening.
fn outside_of(
    view: &GameObservation,
    opened: TownOpened,
    played: &played::Sources<'_>,
) -> Option<Listed> {
    let (TownOpened::Map(object) | TownOpened::Entered(object)) = opened else {
        return None;
    };
    let a = played.map.objects.get(object)?.anchor;
    played::visited(
        view,
        [u16::from(a.x), u16::from(a.y), u16::from(a.z)],
        played,
    )
}

/// The place in `list` of the town `opened` opened in `view`.
fn place_of(
    view: &GameObservation,
    list: &[Listed],
    opened: TownOpened,
    map: &MapArt,
) -> Option<usize> {
    match opened {
        TownOpened::Listed(i) => Some(i).filter(|&i| i < list.len()),
        TownOpened::Map(object) | TownOpened::Entered(object) => {
            let anchor = map.objects.get(object).map(|o| o.anchor)?;
            list.iter().position(|l| {
                view.towns.iter().any(|t| {
                    t.town == l.town
                        && (u16::from(anchor.x), u16::from(anchor.y), anchor.z)
                            == (t.anchor.x, t.anchor.y, t.anchor.level)
                })
            })
        }
    }
}

/// The visit's boxes `visited` as the screen shows them: each its text through `texts` and its
/// picture (`h3_map_view::town::visit`).
pub(crate) fn boxes(visited: &[Visited], texts: &Catalogue) -> Vec<Visit> {
    visited
        .iter()
        .map(|v| {
            let picture = v
                .picture()
                .map(|(kind, subtype)| Picture::Of(kind, subtype));
            Visit::Box(texts.text(v.key(), &Args::new()), picture)
        })
        .collect()
}

/// Facts kept for a screen's whole life, one link after another (E24 M7 T3b): each move's set
/// once and lent as long as the first, so the screen's towns may borrow the facts after a move.
pub(crate) struct Chain<T> {
    /// This link's facts.
    pub item: T,
    next: OnceCell<Box<Chain<T>>>,
}

impl<T> Chain<T> {
    /// The chain of `item` alone.
    pub fn new(item: T) -> Self {
        Self {
            item,
            next: OnceCell::new(),
        }
    }

    /// The last link.
    pub fn last(&self) -> &Self {
        let mut link = self;
        while let Some(next) = link.next.get() {
            link = next;
        }
        link
    }

    /// `item` linked after the last link: the new last.
    pub fn push(&self, item: T) -> &Self {
        self.last().next.get_or_init(|| Box::new(Self::new(item)))
    }
}

/// The shown town's bars as the engine names them (E24 M7 T3b, design §7.22): the town and its
/// garrison hero and visitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bars {
    /// The town.
    pub town: u16,
    /// Its garrison hero and its visitor (the viewer's, or an ally's on the viewer's own town's:
    /// E24 M7 T8, R3-3; since E24 M7 T9 an ally's in its own garrison), by id.
    pub heroes: [Option<u16>; 2],
}

impl Bars {
    /// The bars of the town at `place` of `facts`' list in the view `view`.
    pub fn of(view: &GameObservation, facts: &Facts, place: usize) -> Option<Self> {
        let listed = facts.list.get(place)?;
        Some(Self {
            town: listed.town,
            heroes: played::heroes(view, listed, &facts.screens),
        })
    }

    /// The army of `bar`: the garrison hero's or the town's own garrison above, the visitor's
    /// below (none without one).
    fn army(self, bar: Bar) -> Option<ArmyRef> {
        match bar {
            Bar::Upper => Some(
                self.heroes[0].map_or(ArmyRef::Garrison { town: self.town }, |hero| {
                    ArmyRef::Hero { hero }
                }),
            ),
            Bar::Lower => self.heroes[1].map(|hero| ArmyRef::Hero { hero }),
        }
    }

    /// The army of `bar` as the split dialog names it.
    fn whose(self, bar: Bar) -> Option<Whose> {
        match bar {
            Bar::Upper => Some(self.heroes[0].map_or(Whose::Garrison(self.town), Whose::Hero)),
            Bar::Lower => self.heroes[1].map(Whose::Hero),
        }
    }

    /// The army of `bar` as the creature dialog names it, with the town (E24 M7 T6d3,
    /// design-m7 §7.52: `creature_dialog` 0x4C6C50 with the bar's hero and the town, its morale
    /// and luck the town's too): a hero's in the town, else the town's own garrison.
    fn viewed(self, bar: Bar) -> Option<Whose> {
        let town = self.town;
        let in_town = move |hero: u16| Whose::InTown(hero, town);
        match bar {
            Bar::Upper => Some(self.heroes[0].map_or(Whose::Garrison(town), in_town)),
            Bar::Lower => self.heroes[1].map(in_town),
        }
    }

    /// The colour of the owner of the hero of `bar` in `view` (E24 M7 T9: a garrison hero's its
    /// town's owner), none without one.
    fn colour(self, bar: Bar, view: &GameObservation) -> Option<u8> {
        let hero = self.heroes[usize::from(bar == Bar::Lower)]?;
        let on = view.adventure.heroes.iter().find(|h| h.id == hero);
        let town = || view.towns.iter().find(|t| t.town == self.town)?.owner;
        let owner = on.map(|h| h.owner).or_else(town)?;
        Some(view.players.get(usize::from(owner))?.colour)
    }

    /// The held quick view of the hero of `bar` (E24 M7 T6d3, design-m7 §7.52:
    /// `town_screen_bars_right` 0x5D4060, `hero_displayed_army` at level 2) laid out from the view
    /// `view` with the game's `sources` in M6's quick view's dialog (`layout`, the status window's
    /// `art`, the heroes' large portraits `large`) at the town screen's place, (320, 370); none
    /// without the bar's hero or its quick view.
    pub fn quick(
        self,
        bar: Bar,
        view: &GameObservation,
        sources: &creature_dialog::Sources<'_>,
        (layout, art, large): (&Panel, &StatusArt, &[String]),
    ) -> Option<message::MessageBox> {
        let hero = self.heroes[usize::from(bar == Bar::Lower)]?;
        let quick = h3_map_view::hero::quick(sources, view, hero, large)?;
        let mut dialog = layout.clone();
        dialog.place = QUICK_AT;
        Some(message::MessageBox {
            dialog,
            shown: h3_map_view::hero::quick_view(art, &quick, sources.catalogue),
        })
    }

    /// The engine's command `ask` sends: a stack's move (`ArmyCommand::Move` between the bars'
    /// armies), the heroes' (`TownCommand::Heroes`), a window's own; none for a window to lay
    /// out or the hero screen.
    pub fn command(self, ask: &Ask) -> Option<GameCommand> {
        let slot = |(bar, slot): (Bar, u8)| self.army(bar).map(|army| ArmySlot { army, slot });
        match ask {
            Ask::Move { from, to } => Some(GameCommand::Manage {
                manage: Manage::Army {
                    command: ArmyCommand::Move {
                        from: slot(*from)?,
                        to: slot(*to)?,
                    },
                },
            }),
            Ask::Heroes(heroes) => Some(GameCommand::Town {
                command: TownCommand::Heroes {
                    town: self.town,
                    change: match heroes {
                        Heroes::Enter => TownHeroChange::Enter {},
                        Heroes::Leave => TownHeroChange::Leave {},
                        Heroes::Swap => TownHeroChange::Swap {},
                    },
                },
            }),
            Ask::Command(command) => Some(command.clone()),
            // The rest is answered in `Hosted::answer` (the hall, the windows, the hires, the
            // purchases, the bars' dialogs) before a command is asked of the bars.
            Ask::Split { .. }
            | Ask::View { .. }
            | Ask::Hero(_)
            | Ask::Quick(_)
            | Ask::Held(_)
            | Ask::Hall
            | Ask::Build(_)
            | Ask::Fort
            | Ask::Guild
            | Ask::Hire(_)
            | Ask::BuyBook
            | Ask::Smith(_)
            | Ask::BuyMachine(_)
            | Ask::Transformer(_)
            | Ask::CreatureType { .. }
            | Ask::Transform { .. }
            | Ask::Shipyard
            | Ask::University(_)
            | Ask::Tavern
            | Ask::Gate
            | Ask::Market(_) => None,
        }
    }

    /// The engine's commands of the Skeleton Transformer's work `steps` on the army of `bar` (E24
    /// M7 T6a4, design-m7 §7.40): a transformation the town's `Transform` of the visitor's or the
    /// upper bar's army (`TownArmy`), a move or a split the army's (`ArmyCommand`); none without
    /// the bar's army.
    pub fn transform(self, bar: Bar, steps: &[Step]) -> Option<Vec<GameCommand>> {
        let army = self.army(bar)?;
        let which = match bar {
            Bar::Upper => TownArmy::Garrison {},
            Bar::Lower => TownArmy::Visitor {},
        };
        let at = |slot: u8| ArmySlot { army, slot };
        let manage = |command: ArmyCommand| GameCommand::Manage {
            manage: Manage::Army { command },
        };
        let command = |step: &Step| match *step {
            Step::Transform(slot) => GameCommand::Town {
                command: TownCommand::Transform {
                    town: self.town,
                    army: which,
                    slot,
                },
            },
            Step::Move { from, to } => manage(ArmyCommand::Move {
                from: at(from),
                to: at(to),
            }),
            Step::Split { from, to, count } => manage(ArmyCommand::Split {
                from: at(from),
                to: at(to),
                count,
            }),
        };
        Some(steps.iter().map(command).collect())
    }

    /// The window `ask` opens (the creature dialog of mode 1 at (119, 20); the split dialog of
    /// mode 5 with the town's flags, 0x5D4F3D: a side kept unless it is the upper bar without a
    /// garrison hero) laid out from the view `view` with the game's `sources` in the colours of
    /// `player`, its parts decoded by `kit`; none when it does not lay out, or for another ask.
    /// Since E24 M7 T6d3 (design-m7 §7.53) the creature dialog's Upgrade of `offers` (since R6
    /// the engine's, the town screen's answer's: `creature_dialog::upgrade`), its question laid
    /// out (`crate::hero::upgrade_box`).
    ///
    /// # Errors
    /// A part does not decode.
    pub fn child(
        self,
        ask: &Ask,
        view: &GameObservation,
        (sources, player, bugs, offers): (&creature_dialog::Sources<'_>, u8, Bugs, &[UpgradeOffer]),
        kit: &mut Kit<'_>,
        memory: &mut Memory,
    ) -> Result<Option<Child>, String> {
        let layout = kit.layout;
        match *ask {
            // A creature type's dialog over the Transformer (E24 M7 T6a3): no stack, no Dismiss
            // (its stack and question unused), centred.
            Ask::CreatureType { creature, held } => {
                let (sizes, question) = creature_parts(kit, sources, (player, bugs))?;
                let handle = (sources.manifest.keys.creatures.iter())
                    .position(|key| {
                        sources
                            .tables
                            .creatures
                            .get(key)
                            .is_some_and(|e| e.original == creature)
                    })
                    .and_then(|k| u16::try_from(k).ok())
                    .ok_or_else(|| format!("no creature numbered {creature}"))?;
                let modal = creature_dialog::open_type(
                    sources,
                    (handle, !held),
                    (&layout.stats, transformer::TYPE_AT, player, sizes),
                    memory,
                )
                .ok_or_else(|| format!("no type dialog of the creature {creature}"))?;
                let at = At {
                    whose: Whose::Garrison(self.town),
                    slot: 0,
                };
                let open = creature_dialog::Open::new(modal, question, at);
                Ok(Some(if held {
                    Child::Held(open)
                } else {
                    Child::Creature(open)
                }))
            }
            // The creature dialog of a bar's stack with the town (since E24 M7 T6d3): modal (a
            // left click's, its Dismiss as offered) or held by the right button (no buttons).
            Ask::View {
                at: (bar, slot), ..
            }
            | Ask::Held((bar, slot)) => {
                let Some(whose) = self.viewed(bar) else {
                    return Ok(None);
                };
                let (modal, dismiss) = match *ask {
                    Ask::View { dismiss, .. } => (true, dismiss),
                    _ => (false, false),
                };
                let (sizes, question) = creature_parts(kit, sources, (player, bugs))?;
                let at = At { whose, slot };
                // The modal one's Upgrade (E24 M7 T6d3): the bar's army upgraded.
                let army = match bar {
                    Bar::Upper => TownArmy::Garrison {},
                    Bar::Lower => TownArmy::Visitor {},
                };
                let upgrade = (modal.then_some(offers))
                    .and_then(|offers| creature_dialog::upgrade(view, (at, army), offers));
                let parts = (kit.archives, &layout.message, kit.tables, sources.catalogue);
                let upgrade = upgrade
                    .map(|upgrade| {
                        let asked = crate::hero::upgrade_box(parts, &upgrade, (player, bugs))?;
                        Ok::<_, String>((upgrade, asked))
                    })
                    .transpose()?;
                // In its hero's owner's colours (`creature_dialog_create` 0x5F3CE6), an ally's its
                // own (E24 M7 T9); a garrison's without a hero the viewer's.
                let colours = self.colour(bar, view).unwrap_or(player);
                let open = creature_dialog::open(
                    sources,
                    view,
                    (at, modal, (dismiss, upgrade)),
                    (&layout.stats, army::CREATURE_AT, colours, sizes),
                    question,
                    memory,
                );
                let Some(open) = open else {
                    return Ok(None);
                };
                Ok(Some(if modal {
                    Child::Creature(open)
                } else {
                    Child::Held(open)
                }))
            }
            Ask::Split { from, to } => {
                let (Some(source), Some(target)) = (self.whose(from.0), self.whose(to.0)) else {
                    return Ok(None);
                };
                let keep = |bar: Bar| bar == Bar::Lower || self.heroes[0].is_some();
                let shared = Shared {
                    from: At {
                        whose: source,
                        slot: from.1,
                    },
                    to: At {
                        whose: target,
                        slot: to.1,
                    },
                    keep: [keep(from.0), keep(to.0)],
                };
                Ok(
                    split::open(sources, view, shared, (&layout.split, player, bugs))
                        .map(Child::Split),
                )
            }
            _ => Ok(None),
        }
    }
}

/// Where a bar's hero's quick view is held over the town screen (E24 M7 T6d3, design-m7 §7.52:
/// `town_screen_bars_right` 0x5D4060's, recorded, `hero-right`; the hero screen's own at (420,
/// 370)).
pub(crate) const QUICK_AT: [i32; 2] = [320, 370];

/// A window over the town screen (E24 M7 T3b, design §7.22: M6's creature dialog, its question,
/// or split dialog; since T6d3, design-m7 §7.52, the held creature dialog and a bar's hero's held
/// quick view), the host's to drive and draw (the model marks it, `Screen::window`).
pub(crate) enum Over {
    /// M6's dialog.
    Child(Box<Child>),
    /// A bar's hero's quick view held by the right button (E24 M7 T6d3).
    Quick(message::MessageBox),
    /// The Shipyard's boat dialog (E24 M7 T6e1, design-m7 §7.65).
    Shipyard(Box<Boat>),
    /// The Castle Gate's town list (E24 M7 T6e4, design-m7 §7.80).
    Gate(Box<gate::Gate>),
}

/// The Shipyard's boat dialog over the town screen (E24 M7 T6e1, design-m7 §7.65: M6's
/// `h3_ui::shipyard` with the town's faction, [`shipyard`]): the town whose boat its Build sends
/// (`TownCommand::BuildBoat`), the frames' deadline its boat last stepped at (none before the
/// host's first [`Over::tick`], at its install over the screen).
pub(crate) struct Boat {
    open: ShipyardOpen,
    town: u16,
    deadline: Option<u32>,
}

/// The Shipyard's boat dialog of `town` of `faction` laid out from `kit` (E24 M7 T6e1, design-m7
/// §7.65: `town_screen_proc` 0x5D36F4): M6's `h3_ui::shipyard` at its place in the colours of
/// `player`, the faction's boat (its group 7's frames decoded), the rules' `price`
/// (`h3_map_view::shipyard::town_price`), Build enabled while the viewer's `treasury` (wood to
/// gold) pays and the turn is the viewer's (not `waiting`).
///
/// # Errors
/// The boat's DEF does not load.
pub(crate) fn shipyard(
    kit: &mut Kit<'_>,
    (faction, town): (u8, u16),
    (treasury, price, waiting): (&[i32; 7], &[(ResourceId, u32)], bool),
    player: u8,
) -> Result<Over, String> {
    let layout: &AdventureLayout = kit.layout;
    let layout = &layout.shipyard;
    let frames = match layout.boat(faction) {
        Some(def) => kit
            .groups(def)?
            .get(&h3_ui::shipyard::BOAT_GROUP)
            .copied()
            .unwrap_or(0),
        None => 0,
    };
    let given = (treasury, price);
    let facts = h3_map_view::shipyard::town(layout, (faction, frames), given, waiting);
    let texts = h3_map_view::shipyard::texts(kit.texts);
    let at = (h3_ui::shipyard::PLACE, player);
    let window = h3_ui::shipyard::layout(layout, &facts, &texts, at);
    Ok(Over::Shipyard(Box::new(Boat {
        open: ShipyardOpen::new(window, &facts, &texts),
        town,
        deadline: None,
    })))
}

/// What an input did to the window over the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Done {
    /// Nothing shown changed.
    Nothing,
    /// It changed.
    Changed,
    /// It closed with no command (the OK, Cancel, its counts as before).
    Closed,
    /// It closed with the engine's command.
    Command(GameCommand),
    /// A right press on the running creature dialog's morale, luck or another item with a text:
    /// the text and picture to lay out and hold over it ([`Over::hold`]; the inbox's E24 M6 T6h
    /// read-in, design-m7 §7.87).
    Described(String, Option<message::Picture>),
}

impl Over {
    /// `input` given to the window (its hover remembering in `memory`): the mouse's moves its
    /// hover, a click its press then its release, Enter and Escape its keys; a right press on the
    /// running creature dialog its item's description, held until its release or a left button's.
    pub fn step(&mut self, memory: &mut Memory, input: Input) -> Done {
        // A click moves the mouse there first (its hover, the cursor it sets).
        if let Input::Click(point) = input {
            let moved = self.step_child(memory, Input::Pointer(point));
            let clicked = self.step_child(memory, input);
            return match (moved, clicked) {
                (Done::Changed, Done::Nothing) => Done::Changed,
                (_, clicked) => clicked,
            };
        }
        self.step_child(memory, input)
    }

    /// The press samples its buttons started since they were last taken (E24 M7 T8b: M6's
    /// dialog's, `army::Child::sounds`; a quick view has none), taken.
    pub fn sounds(&mut self) -> Vec<String> {
        match self {
            Self::Child(child) => child.sounds(),
            Self::Quick(_) => Vec::new(),
            // E24 M7 T6e1: Build's and Cancel's (M6's message box's, `h3_ui::press`).
            Self::Shipyard(boat) => boat.open.window.sounds(),
            // E24 M7 T6e4: its OK's and Cancel's.
            Self::Gate(gate) => gate.sounds(),
        }
    }

    /// The window's own clock at the frames' `deadline` (E24 M7 T6e1: the Shipyard's boat, on by
    /// a frame each time the deadline moved, `shipyard_dialog_proc` 0x5D25F3; the host's first
    /// call, at its install over the screen, the deadline it starts from). Whether it changed.
    pub fn tick(&mut self, deadline: u32) -> bool {
        let Self::Shipyard(boat) = self else {
            return false;
        };
        let moved = boat.deadline.is_some_and(|seen| seen != deadline);
        boat.deadline = Some(deadline);
        moved && boat.open.step()
    }

    /// The default cursor's frame the creature dialog set, none before it set one (or for the
    /// split dialog, which sets none).
    pub fn cursor(&self) -> Option<u32> {
        match self.child() {
            Some(Child::Creature(open)) => open.modal.cursor,
            _ => None,
        }
    }

    /// Whether a box shows over the creature dialog: its question or a held description.
    fn asks(&self) -> bool {
        self.describes()
            || matches!(self.child(), Some(Child::Creature(open)) if open.asked.is_some())
    }

    /// Whether a description is held over the creature dialog (`popup_run_held` hides the mouse).
    pub fn describes(&self) -> bool {
        matches!(self.child(), Some(Child::Creature(open)) if open.describes())
    }

    /// The description `popup` ([`Done::Described`]'s laid out) held over the creature dialog.
    fn hold(&mut self, popup: message::MessageBox) {
        if let Self::Child(child) = self
            && let Child::Creature(open) = child.as_mut()
        {
            open.hold(popup);
        }
    }

    /// M6's dialog, none for a quick view, the Shipyard's or the Castle Gate's.
    fn child(&self) -> Option<&Child> {
        match self {
            Self::Child(child) => Some(child),
            Self::Quick(_) | Self::Shipyard(_) | Self::Gate(_) => None,
        }
    }

    /// `input` given to the Shipyard's boat dialog `boat` (E24 M7 T6e1): the mouse's moves its
    /// button's and its status line's, the left button its buttons, Enter Build and Escape
    /// Cancel; Build closes it with the engine's `BuildBoat` of its town.
    fn step_boat(boat: &mut Boat, input: Input) -> Done {
        let open = &mut boat.open;
        let answer = match input {
            Input::Pointer(point) => {
                let moved = open.moved(point);
                if open.hover(point) && moved == h3_ui::shipyard::Answer::Nothing {
                    h3_ui::shipyard::Answer::Changed
                } else {
                    moved
                }
            }
            Input::Click(point) => match open.press(point) {
                h3_ui::shipyard::Answer::Changed | h3_ui::shipyard::Answer::Nothing => {
                    open.release()
                }
                closed => closed,
            },
            Input::Press(point) => open.press(point),
            Input::Release(_) => open.release(),
            Input::RightRelease(_) if open.window.holds_mouse() => open.release(),
            Input::KeyDown(Key::Return) => open.key(message::Key::Ok, "Return"),
            Input::KeyDown(Key::Escape) => open.key(message::Key::Cancel, "Escape"),
            Input::KeyUp(Key::Return) => open.key_up("Return"),
            Input::KeyUp(Key::Escape) => open.key_up("Escape"),
            _ => h3_ui::shipyard::Answer::Nothing,
        };
        match answer {
            h3_ui::shipyard::Answer::Nothing => Done::Nothing,
            h3_ui::shipyard::Answer::Changed => Done::Changed,
            h3_ui::shipyard::Answer::Cancel => Done::Closed,
            h3_ui::shipyard::Answer::Build => Done::Command(GameCommand::Town {
                command: TownCommand::BuildBoat { town: boat.town },
            }),
        }
    }

    fn step_child(&mut self, memory: &mut Memory, input: Input) -> Done {
        let key = |k: Key| match k {
            Key::Return => Some((Scan::plain(RETURN), message::Key::Ok, "Return")),
            Key::Escape => Some((Scan::plain(ESCAPE), message::Key::Cancel, "Escape")),
            _ => None,
        };
        let creature = |answer: creature_dialog::Answer| match answer {
            creature_dialog::Answer::Nothing => Done::Nothing,
            creature_dialog::Answer::Changed => Done::Changed,
            creature_dialog::Answer::Closed(_) => Done::Closed,
            creature_dialog::Answer::Command(command) => Done::Command(command),
        };
        let split = |open: &split::Open, answer: SplitAnswer| match answer {
            SplitAnswer::Nothing => Done::Nothing,
            SplitAnswer::Changed => Done::Changed,
            SplitAnswer::Ok(after) => open.command(after).map_or(Done::Closed, Done::Command),
            SplitAnswer::Cancel => Done::Closed,
        };
        let either = |a: Done, b: Done| match (a, b) {
            (Done::Nothing, b) => b,
            (Done::Changed, Done::Nothing) => Done::Changed,
            (_, b) => b,
        };
        if let Self::Shipyard(boat) = self {
            return Self::step_boat(boat, input);
        }
        if let Self::Gate(gate) = self {
            return gate.step(input);
        }
        let Self::Child(child) = self else {
            // A held quick view at its release (E24 M7 T6d3).
            return match input {
                Input::RightRelease(_) => Done::Closed,
                _ => Done::Nothing,
            };
        };
        match (child.as_mut(), input) {
            (Child::Creature(open), Input::Pointer(point)) => {
                let button = open.moved(point) != creature_dialog::Answer::Nothing;
                if open.hover(memory, point) || button {
                    Done::Changed
                } else {
                    Done::Nothing
                }
            }
            (Child::Creature(open), Input::Click(point)) => match creature(open.press(point)) {
                pressed @ (Done::Closed | Done::Command(_)) => pressed,
                pressed => either(pressed, creature(open.release())),
            },
            (Child::Creature(open), Input::Press(point)) => creature(open.press(point)),
            // The mouse's move to the press's point first, its item's hover (E24 M7 T9: recorded,
            // `rampart-luck`: the default cursor's frame 1 and the status line after the box).
            (Child::Creature(open), Input::RightPress(point)) => {
                let moved = open.hover(memory, point);
                match open.describe(point) {
                    Some((text, picture)) => Done::Described(text, picture),
                    None if moved => Done::Changed,
                    None => Done::Nothing,
                }
            }
            (Child::Creature(open), Input::RightRelease(_)) => creature(open.right_release()),
            // A held creature dialog at its release (E24 M7 T6a3: a creature type's over the
            // Transformer; T6d3: a bar's stack's).
            (Child::Held(_), Input::RightRelease(_)) => Done::Closed,
            (Child::Creature(open), Input::Release(_)) => creature(open.release()),
            (Child::Creature(open), Input::KeyDown(k)) => {
                key(k).map_or(Done::Nothing, |(_, k, by)| creature(open.key(k, by)))
            }
            (Child::Creature(open), Input::KeyUp(k)) => {
                key(k).map_or(Done::Nothing, |(.., by)| creature(open.key_up(by)))
            }
            (Child::Split(open), Input::Pointer(point)) => {
                let button = open.dialog.moved(point) != SplitAnswer::Nothing;
                if open.dialog.hover(point) || button {
                    Done::Changed
                } else {
                    Done::Nothing
                }
            }
            (Child::Split(open), Input::Click(point)) => {
                let answer = open.dialog.press(point);
                match split(open, answer) {
                    pressed @ (Done::Closed | Done::Command(_)) => pressed,
                    pressed => {
                        let answer = open.dialog.release();
                        either(pressed, split(open, answer))
                    }
                }
            }
            (Child::Split(open), Input::Press(point)) => {
                let answer = open.dialog.press(point);
                split(open, answer)
            }
            (Child::Split(open), Input::RightRelease(_)) if !open.dialog.window.holds_mouse() => {
                Done::Nothing
            }
            // A button's own loop ends at either button's release (design-m6 §6.63).
            (Child::Split(open), Input::Release(_) | Input::RightRelease(_)) => {
                let answer = open.dialog.release();
                split(open, answer)
            }
            (Child::Split(open), Input::KeyDown(k)) => match key(k) {
                Some((scan, _, by)) => {
                    let answer = open.dialog.key(scan, by);
                    split(open, answer)
                }
                None => Done::Nothing,
            },
            (Child::Split(open), Input::KeyUp(k)) => match key(k) {
                Some((.., by)) => {
                    let answer = open.dialog.key_up(by);
                    split(open, answer)
                }
                None => Done::Nothing,
            },
            _ => Done::Nothing,
        }
    }

    /// Its draws in the colours of `players` (`PLAYERS.PAL`): the creature dialog, its question
    /// and a held description, the split dialog, a quick view.
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let boxed = |m: &message::MessageBox| m.dialog.draws(&m.shown, players);
        let child = match self {
            Self::Child(child) => child.as_ref(),
            Self::Quick(quick) => return boxed(quick),
            Self::Shipyard(boat) => return boat.open.draws(players),
            Self::Gate(gate) => return gate.draws(players),
        };
        match child {
            Child::Creature(open) | Child::Held(open) => open.boxes().flat_map(boxed).collect(),
            Child::Split(open) => open.dialog.draws(players),
            Child::Notice(open) => boxed(&open.message),
        }
    }
}

/// What the window over the screen did with an input, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Driven {
    /// It still shows.
    Shows,
    /// It closed with no command: the host tells the screen (`Screen::window_closed`).
    Closed,
    /// It closed with the engine's command: the host sends it, gives the facts after it, then
    /// tells the screen.
    Command(GameCommand),
}

/// `input` at the screen's millisecond `t` given to the window `over` over `screen` (E24 M7 T3b,
/// design §7.22; its hover remembering in `memory`): the cursor it sets, its question or a held
/// description shown or gone (the cursor before the box restored) and its change told to the
/// screen; its close. A description is laid out here with the parts of `kit` (the creature
/// dialog's, [`creature_parts`]) in the colours of `player`.
///
/// # Errors
/// A description's font is not decoded.
pub(crate) fn drive(
    over: &mut Over,
    screen: &mut Screen<'_>,
    (memory, kit): (&mut Memory, &Kit<'_>),
    (player, bugs): (u8, Bugs),
    (t, input): (u32, Input),
) -> Result<Driven, String> {
    let (cursor, asked) = (over.cursor(), over.asks());
    let done = match over.step(memory, input) {
        Done::Described(text, picture) => {
            let layout = &kit.layout.message;
            let popup =
                crate::creature::popup(&kit.batch, layout, (text, picture), (player, bugs))?;
            over.hold(popup);
            Done::Changed
        }
        done => done,
    };
    if over.cursor() != cursor
        && let Some(frame) = over.cursor()
    {
        screen.window_cursor(t, frame);
    }
    let asks = over.asks();
    if asks && !asked {
        screen.window_asks(t, true);
    }
    let closing = matches!(done, Done::Closed | Done::Command(_));
    if asked && !asks {
        if !closing {
            screen.window_asks(t, false);
        }
        if let Some(frame) = over.cursor() {
            screen.window_cursor(t, frame);
        }
    }
    Ok(match done {
        Done::Nothing | Done::Described(..) => Driven::Shows,
        Done::Changed => {
            screen.window_changed(t);
            Driven::Shows
        }
        Done::Closed => Driven::Closed,
        Done::Command(command) => Driven::Command(command),
    })
}

/// What a creature dialog over the town screen is laid out with (`kit`'s): the sizes of the morale's
/// and the luck's described pictures, and its Dismiss's question in the colours of `player`.
pub(crate) fn creature_parts(
    kit: &mut Kit<'_>,
    sources: &creature_dialog::Sources<'_>,
    (player, bugs): (u8, Bugs),
) -> Result<([[i32; 2]; 2], message::MessageBox), String> {
    let layout = kit.layout;
    let described = [&layout.stats.morale_described, &layout.stats.luck_described];
    for name in described {
        kit.load(name)?;
    }
    let sizes = described.map(|d| {
        kit.batch
            .sprite(&d.to_ascii_uppercase())
            .map_or([0, 0], |s| {
                [s.def.width, s.def.height].map(|v| i32::try_from(v).unwrap_or(i32::MAX))
            })
    });
    let font = |name: &str| {
        kit.batch
            .font(&name.to_ascii_uppercase())
            .ok_or_else(|| format!("{name}: not decoded"))
    };
    let fonts = (
        font(&layout.message.font)?,
        font(&layout.message.caption_font)?,
    );
    let question =
        creature_dialog::question(&layout.message, fonts, sources.catalogue, (player, bugs));
    Ok((sizes, question))
}

/// The creature of the modal creature dialog `over` the screen (E24 M7 T6d3, design-m7 §7.53:
/// `creature_dialog_proc`'s idle tick steps it, `dialog_creature_step` 0x4EB060; recorded,
/// `castle-upgrade`'s Pikemen at 810 two steps on): its steps from the game's generator's state
/// `seed`, its DEF's groups decoded by `kit`, with the frames' `deadline` it stepped at last; none
/// for another window.
///
/// # Errors
/// Its DEF does not decode.
pub(crate) fn creature_steps(
    over: &Over,
    kit: &mut Kit<'_>,
    (seed, deadline): (u32, u32),
) -> Result<Option<(Steps, u32)>, String> {
    let Over::Child(child) = over else {
        return Ok(None);
    };
    let Child::Creature(open) = child.as_ref() else {
        return Ok(None);
    };
    let Some(def) = creature_steps::def_of(&open.modal) else {
        return Ok(None);
    };
    Ok(Some((Steps::new(kit.groups(&def)?, false, seed), deadline)))
}

/// The creature of the dialog `over` the screen stepped once (`steps`), its picture drawn at the
/// step's group and frame.
pub(crate) fn step_creature(over: &mut Over, steps: &mut Steps) {
    steps.step();
    let Over::Child(child) = over else {
        return;
    };
    let Child::Creature(open) = child.as_mut() else {
        return;
    };
    creature_steps::show(&mut open.modal, steps);
}

/// What the creature dialog `over` the screen leaves on it at its close (E24 M7 T6d3, design-m7
/// §7.53: recorded, `castle-upgrade` at 2210, gone at the town's step at 2300): its
/// Upgrade disabled (`creature_dialog` 0x4C6C50 disables it before the dialog shows, so its draw
/// is in the screen the dialog saved under it and restores) drawn in the colours of `players`;
/// since T9 (design-m7 §7.97) for its price alone: another player's turn disables it and the
/// Dismiss (`creature_dialog_run` 0x5F4806) without a draw ([`creature::Open::poor`]). Nothing for
/// another window.
pub(crate) fn remnant(over: &Over, players: &str) -> Vec<Draw> {
    let Over::Child(child) = over else {
        return Vec::new();
    };
    let Child::Creature(open) = child.as_ref() else {
        return Vec::new();
    };
    let message = &open.modal.open.message;
    let items: Vec<Item> = (message.dialog.items.iter())
        .filter(|item| open.poor() && item.id() == stats::UPGRADE)
        .cloned()
        .collect();
    if items.is_empty() {
        return Vec::new();
    }
    let alone = Panel {
        place: message.dialog.place,
        shadow: None,
        items,
    };
    alone.draws(&message.shown, players)
}

/// The text of the box a heroes' move the engine refused with `why` shows (E24 M7 T3b, design
/// §7.22: `town_hero_in_click`'s GENRLTXT 276, `town_hero_out_click`'s 19 with the owner's heroes
/// on the map, here the viewer's list in `view`, and 20), by its error's name (play's session
/// tells a refusal by its name, *provisional*); none for another refusal.
pub(crate) fn refusal(why: &str, view: &GameObservation, texts: &Catalogue) -> Option<String> {
    let [no_room, heroes, empty] = REFUSALS;
    if why.contains("ArmiesDoNotFit") {
        Some(texts.text(no_room, &Args::new()))
    } else if why.contains("TooManyHeroes") {
        let count = i64::try_from(view.hero_list.len()).unwrap_or(i64::MAX);
        Some(texts.text(heroes, &Args::new().number("count", count)))
    } else if why.contains("EmptyArmy") {
        Some(texts.text(empty, &Args::new()))
    } else {
        None
    }
}

/// The string catalogue's keys of the heroes' refusals' boxes (`clients/text/keys.toml`).
pub(crate) const REFUSALS: [&str; 3] = [
    "map.town.refused.no-room",
    "map.town.refused.heroes",
    "map.town.refused.empty",
];

/// The town screen hosted over play's map.
pub(crate) struct Hosted<'f, 's> {
    /// The facts of the opening, then of each move after it (E24 M7 T3b).
    chain: &'f Chain<Facts>,
    /// The last of them.
    facts: &'f Facts,
    /// The town whose screen's facts were asked and have not come (E24 M7's T90 read-in,
    /// design-m7 §7.56: a server's answer), asked again at each pass ([`Self::poll_screen`]).
    awaited: Option<u16>,
    /// The session the moves go through (E24 M7 T3b) and what its sources do not hold.
    s: &'s mut dyn Session,
    fixed: Fixed<'f>,
    /// The windows' memory (the creature dialog's hover).
    memory: Memory,
    /// The window over the screen (E24 M7 T3b), and the one laid out for the click that asked it
    /// (since E24 M7 T6d4 a right press's too: a bar's hero's quick view, a held stack).
    over: Option<Over>,
    pending: Option<Option<Over>>,
    /// The modal creature dialog's creature's steps and the frames' deadline it last stepped at
    /// (E24 M7 T6d4, design-m7 §7.54: its idle tick's, the replay's).
    creature: Option<(Steps, u32)>,
    /// What a closed creature dialog left on the screen and the frames' deadline it stays to (E24
    /// M7 T6d4: an Upgrade disabled for its price, [`remnant`]).
    remains: Option<(Vec<Draw>, u32)>,
    /// A portrait's hero screen over the screen (E24 M7 T6d4, design-m7 §7.54: M6's, no Dismiss),
    /// and the one laid out for the click that asked it.
    hero: Option<HeroScreen<'f>>,
    pending_hero: Option<HeroScreen<'f>>,
    /// The hire over the screen (E24 M7 T5d2: M6's recruit dialog), and the one laid out for the
    /// click that asked it.
    hire: Option<Recruit<'f>>,
    pending_hire: Option<Recruit<'f>>,
    /// The Magic University's dialog over the screen (E24 M7 T6e1: M6's, the session's decision),
    /// and the one laid out for the click that asked it.
    university: Option<University<'f>>,
    pending_university: Option<University<'f>>,
    /// The tavern dialog over the screen (E24 M7 T6e2: M6's, the town's place; its Thieves' Guild
    /// over it its own), and the one laid out for the click that asked it.
    tavern: Option<Tavern<'f>>,
    pending_tavern: Option<Tavern<'f>>,
    /// The market's window over the screen (E24 M7 T6e3: M6's, the session's decision), and the one
    /// laid out for the click that asked it ([`market`]).
    market: Option<Market<'f>>,
    pending_market: Option<Market<'f>>,
    /// The facts after a tavern's hire and the model's count of facts taken at which the panel
    /// shows them (E24 M7 T6e2: the hire's dissolve's first step, `Screen::taken`).
    after_hire: Option<(&'f Facts, usize)>,
    /// What a Castle Gate's jump left (E24 M7 T6e4, design-m7 §7.80).
    jumped: gate::Jumped<'f>,
    /// The facts after the Shipyard's boat (E24 M7 T6e1), the screen's once the ship's show ended
    /// (its price taken then and the resource bar drawn again, 0x5D37C9 to 0x5D3813).
    after_show: Option<&'f Facts>,
    /// The visit's level-ups not shown yet, one for each of the model's level-up steps left (E24
    /// M7 T6d4 part b, design-m7 §7.55), and the one over the screen.
    levels: VecDeque<levels::Level>,
    level_up: Option<(levels::Level, levels::Shown)>,
    /// The hall's click held while its offer is asked of a server (E24 M8 T5a: the queries
    /// asynchronous), played once the offer came.
    held: Option<Input>,
    /// The facts after a war machine's purchase (E24 M7 T6a4), the screen's once its box closed
    /// (the town's resource bar drawn again then, 0x5D394F).
    bar_after_box: Option<&'f Facts>,
    /// A gift told over the screen (E24 M6 T9): the facts read again, the bar's treasury with them.
    gifted: bool,
    kit: Kit<'f>,
    screen: Screen<'f>,
    /// The host's millisecond of the opening (the model's 0).
    began: u64,
    /// The model's millisecond the host's passes reached last (E24 M7 T8b, K2: the closing's
    /// fade out steps by it, the model's clock stopped at its end).
    passed: u32,
    /// The model's millisecond last drawn, and the fade last drawn.
    drawn: Option<(u32, u8)>,
    /// Opened over a screen already black (E24 L10: from the Kingdom Overview, whose close faded it
    /// out): the opening's fade out shows black.
    black: bool,
    /// The town's screen last composed (the closing's fade out shows it).
    last: Option<Pixels>,
    /// The model's lines read so far (its `music` asked for).
    read: usize,
    /// The music asked for, not yet given to the host.
    music: Option<String>,
    /// The music asked for last (E24 M7 T8b: the close's, [`Self::track`]).
    track: Option<String>,
    /// The heroes the screen put on the map, by their ids (E24 M7 T8c: [`Self::placed`]).
    placed: Vec<u16>,
    /// The mouse as the window's events left it (E24 M7 T5d2: the right button's point).
    mouse: [i32; 2],
    /// The mouse's, the buttons' and the keys' events that came during a switch or a build's show,
    /// in order, each with the mouse then (E24 M7 T9, design-m7 §7.89: the game's input queue,
    /// taken as it ends).
    queued: VecDeque<(Event, [i32; 2])>,
    /// The model's close's millisecond, then the host's close.
    end: Option<u32>,
    closed: bool,
    lines: Vec<String>,
    /// The press samples the inputs started, not taken yet (E24 M7 T8b, [`Self::hear`]).
    heard: Vec<String>,
}

/// What play's town screen lays its moves' facts and windows out with besides the session's rules
/// (E24 M7 T3b): play's sources but the rules, the game's manifest, the viewer's colour.
pub(crate) struct Fixed<'f> {
    pub layout: &'f AdventureLayout,
    pub tables: &'f ViewArt,
    pub texts: &'f Catalogue,
    pub town: &'f (Table, TownLayout),
    pub battle: &'f h3_view::tables::Tables,
    pub map: &'f MapArt,
    pub manifest: &'f h3_protocol::wire::game::GameManifest,
    pub picks: Option<u64>,
    pub bugs: Bugs,
    pub colour: u8,
    /// The hall's art of each faction of the list (E24 M7 T4d1).
    pub halls: &'f Halls,
    /// Opened on another player's turn in a server's view (E24 M8 T5b2c3b, design-m8 §8.27): the
    /// screen's changes disabled (`Screen::wait`), a hire laid out from the view read-only, the
    /// creature dialog's Upgrade and Dismiss disabled; since E24 M7 T6d4 a portrait's hero screen
    /// gated as M8's (`hero_play::Fixed::waiting`).
    pub waiting: bool,
    /// The window's table of keys (E24 M7 T6d4: a portrait's hero screen's spell book,
    /// `crate::book_play::scan`).
    pub keys: &'f Keys,
    /// The video archives the town's Tavern's clip is looked up in (E24 M7 T6e2,
    /// `crate::tavern::archives_of`).
    pub videos: &'f [std::path::PathBuf],
    /// How long a build's sample is heard and waited for, ms (E24 M6 T9, design-m6 §6.62;
    /// [`Screen::sample_heard`]).
    pub build: Option<u32>,
}

impl<'f> Fixed<'f> {
    /// Play's sources with `rules` and the town screen's answers `screens`.
    fn sources<'a>(
        &'a self,
        rules: &'a GameRuleset,
        screens: &'a [(u16, TownScreen)],
    ) -> Sources<'a> {
        Sources {
            layout: self.layout,
            tables: self.tables,
            texts: self.texts,
            town: self.town,
            battle: self.battle,
            map: self.map,
            rules,
            picks: self.picks,
            bugs: self.bugs,
            screens,
        }
    }
}

impl<'f, 's> Hosted<'f, 's> {
    /// The screen of the facts' town opened at the host's `now` (ms), the mouse at `pointer`,
    /// drawn from `kit`, with Town Outlines `outlines` and the profile `bugs`; since E24 M7 T3a2
    /// the visit's boxes after the load's fade in ([`Screen::visit`]) from the events of the
    /// visit's command `events` (an `Open`'s, a hero's entry's walk's), since E24 M7 T6d4 part b
    /// each hero's level-ups after its boxes ([`levels::visiting`]).
    ///
    /// # Errors
    /// The town's view does not load.
    pub fn open(
        chain: &'f Chain<Facts>,
        mut kit: Kit<'f>,
        (s, fixed): (&'s mut dyn Session, Fixed<'f>),
        (now, pointer): (u64, [i32; 2]),
        (outlines, bugs): (bool, Bugs),
        events: &[GameEvent],
    ) -> Result<Self, String> {
        let facts = &chain.item;
        let town = facts.town(&mut kit, facts.place)?;
        let faction = facts.towns[facts.place].faction;
        let hall = fixed.halls.kit(fixed.town, faction);
        let mut screen = Screen::open(Opening {
            town,
            after: Vec::new(),
            outlines,
            pointer,
            poll_ms: kit.tables.poll_ms,
            bugs,
            panel: &facts.panel,
            bar: &kit.layout.resource_bar,
            towns: facts.listed,
            music: true,
            texts: kit.texts,
            hall,
            windows: Halls::windows(&fixed.town.1, faction),
        });
        // The windows' draws (the fort's rows' groups) from the viewer's own generator, seeded by
        // the time (E24 M7 T5d1: the original's `rand()` state is the game's, not the engine's).
        let seed = u32::try_from(now & u64::from(u32::MAX))
            .unwrap_or(0)
            .wrapping_mul(2_654_435_761)
            | 1;
        screen.seed(seed);
        screen.sample_heard(fixed.build);
        if fixed.waiting {
            screen.wait();
        }
        let mut lines = vec![format!(
            "the town screen opened: {} (place {}){}",
            facts.names[facts.place],
            facts.place,
            if fixed.waiting {
                ", on another's turn"
            } else {
                ""
            }
        )];
        let view = s.view();
        let opened = facts.list.get(facts.place).map(|l| l.town);
        // The Vortex's box's town (E24 M7's leftovers, design-m7 §7.84): an `Open` changes nothing
        // else of its town's view, so a flag its events clear was set; an entry's visitor is the
        // viewer's own.
        let place =
            (view.as_ref().zip(opened)).map_or_else(VisitedTown::default, |(view, town)| {
                VisitedTown {
                    full: !matches!(facts.opened, TownOpened::Entered(_)),
                    ..VisitedTown::of(view, town, &levels::here(s))
                }
            });
        let lent = levels::lent(s, facts.heroes);
        let visiting = levels::visiting(
            events,
            (facts.heroes, place, &lent),
            (view.as_ref(), s.rules()),
            kit.texts,
        );
        if !visiting.boxes.is_empty() {
            lines.push(format!("the visit's boxes: {:?}", visiting.boxes));
        }
        if !visiting.levels.is_empty() {
            let ups: Vec<_> = (visiting.levels.iter())
                .map(|l| (l.hero, l.leveled.up.level))
                .collect();
            lines.push(format!("the visit's level-ups (hero, level): {ups:?}"));
        }
        screen.visit(visiting.steps);
        // The opened town's screen's facts not in its facts (a server's answer not come at the
        // opening, or none to give): asked again at the first pass.
        let awaited = opened.filter(|&town| !facts.screens.iter().any(|&(t, _)| t == town));
        Ok(Self {
            chain,
            facts,
            awaited,
            s,
            fixed,
            memory: Memory::new(bugs),
            over: None,
            pending: None,
            creature: None,
            remains: None,
            hero: None,
            pending_hero: None,
            hire: None,
            pending_hire: None,
            university: None,
            pending_university: None,
            tavern: None,
            pending_tavern: None,
            market: None,
            pending_market: None,
            after_hire: None,
            jumped: gate::Jumped::default(),
            after_show: None,
            levels: visiting.levels,
            level_up: None,
            held: None,
            bar_after_box: None,
            gifted: false,
            kit,
            screen,
            began: now,
            passed: 0,
            drawn: None,
            black: false,
            last: None,
            read: 0,
            music: None,
            track: None,
            placed: Vec::new(),
            mouse: pointer,
            queued: VecDeque::new(),
            end: None,
            closed: false,
            lines,
            heard: Vec::new(),
        })
    }

    /// The model's millisecond at the host's `now`.
    fn ms(&self, now: u64) -> u32 {
        u32::try_from(now.saturating_sub(self.began)).unwrap_or(u32::MAX)
    }

    /// The model played to `t` with `input` there (none: its time alone): a switch's town given
    /// first, since E24 M7 T3b what the input asks answered (a move through the session at the
    /// host's `now`, [`Self::answer`]; an input a notice takes dropped), the music asked for kept,
    /// a refusal told; its close kept.
    fn play(&mut self, t: u32, input: Option<Input>, now: u64) {
        if self.end.is_some() {
            return;
        }
        // The hall's click held for its offer (E24 M8 T5a) played again first, its hall asking
        // the offer again; a click or a key since drops it (the screen went on without it).
        if let Some(held) = self.held.take() {
            if input.is_some_and(|i| !matches!(i, Input::Pointer(_) | Input::Release(_))) {
                self.lines.push(format!(
                    "at {t} ms: the hall's click dropped before its offer came"
                ));
            } else {
                self.play(t, Some(held), now);
            }
        }
        let at = t.max(self.screen.now() + u32::from(input.is_some()));
        // A visit's level-up over the screen takes the input (E24 M7 T6d4 part b), the screen the
        // mouse's point.
        if let Some(given) = input
            && self.level_up.is_some()
        {
            if let Err(why) = self.screen.play(&[Timed { at, input: given }], at) {
                self.lines.push(why.to_string());
            }
            self.level_input(at, given, now);
            self.read();
            return;
        }
        // A window over the screen takes the input (E24 M7 T3b), the screen the mouse's point.
        if let Some(given) = input
            && self.over.is_some()
        {
            if let Err(why) = self.screen.play(&[Timed { at, input: given }], at) {
                self.lines.push(why.to_string());
            }
            self.over_input(at, given, now);
            self.creature_stepped(at);
            self.read();
            return;
        }
        let mut input = input;
        if let Some(given) = input {
            if let Err(why) = self.screen.play(&[], at - 1) {
                self.lines.push(why.to_string());
            }
            if !self.answer(at, given, now) {
                input = None;
                // A button's click refused (a purchase's, a build's): the button up all the same
                // (E24 M7 T9).
                self.screen.let_go(at);
            }
        }
        if let Some(input) = input
            && let Some(place) = self.screen.switch_place(input)
        {
            // Its `Switch` and the town screen's facts first (E24 M7's T90 read-in).
            self.switched(at, place, now);
            match self.facts.town(&mut self.kit, place) {
                Ok(town) => {
                    self.screen.give(town);
                    self.kits_of(self.facts.towns[place].faction);
                    self.lines.push(format!(
                        "at {at} ms: switched to {} (place {place})",
                        self.facts.names[place]
                    ));
                }
                Err(why) => self.lines.push(format!("at {at} ms: {why}")),
            }
        }
        let inputs: Vec<Timed> = input.map(|input| Timed { at, input }).into_iter().collect();
        if let Err(why) = self.screen.play(&inputs, at) {
            // A building's window not built yet: its notice over the screen; the model's own kind
            // of refusal, never a click it drops (a build's show, a switch: E24 M7 T8, R2-1).
            // stub: MCL-STUB-7 (the town screen's buildings' windows a notice in play)
            if why.window.is_some() {
                let text = self.kit.texts.text(Notice::TownWindow.key(), &Args::new());
                self.screen.tell(text);
                self.lines
                    .push(format!("at {at} ms: a building's window, its notice"));
            } else {
                self.lines.push(why.to_string());
            }
        }
        // The facts after a tavern's hire from its dissolve's first step (E24 M7 T6e2).
        if let Some((after, taken)) = self.after_hire
            && self.screen.taken() >= taken
        {
            self.facts = after;
            self.after_hire = None;
        }
        // The town a Castle Gate's jump went to from its load (E24 M7 T6e4).
        if let Some(after) = self.jumped.loaded(self.screen.taken()) {
            self.facts = after;
        }
        // The facts after the Shipyard's boat at the ship's show's end (E24 M7 T6e1: its price
        // taken and the resource bar drawn again then).
        if !self.screen.shows()
            && let Some(after) = self.after_show.take()
        {
            self.facts = after;
        }
        // The facts after a war machine's purchase at its box's close (E24 M7 T6a4: the town's
        // resource bar drawn again, 0x5D394F).
        if self.screen.popup.is_none()
            && self.screen.window_open().is_none()
            && let Some(after) = self.bar_after_box.take()
        {
            self.facts = after;
        }
        // The window the click opened, as its ask laid it out (none: closed at once); a hire's
        // cards stepped when the screen's frames' deadline moved (E24 M7 T5d2).
        match self.screen.window() {
            Some(sequence::Window::Hire) => match self.hire.as_mut() {
                Some(hire) => {
                    if hire.step_at(self.screen.deadline()) {
                        self.screen.window_changed(at);
                    }
                }
                None => match self.pending_hire.take() {
                    Some(mut hire) => {
                        hire.step_at(self.screen.deadline());
                        self.hire = Some(hire);
                    }
                    None => {
                        if let Err(why) = self.screen.window_closed(at, false) {
                            self.lines.push(why.to_string());
                        }
                    }
                },
            },
            // The visit's next level-up (E24 M7 T6d4 part b), none left: closed at once (told).
            Some(sequence::Window::LevelUp) => {
                if self.level_up.is_none() {
                    self.level_open(at);
                }
            }
            // The Magic University's dialog (E24 M7 T6e1), as its ask laid it out.
            Some(sequence::Window::University) => {
                if self.university.is_none() {
                    match self.pending_university.take() {
                        Some(university) => self.university = Some(university),
                        None => {
                            if let Err(why) = self.screen.window_closed(at, false) {
                                self.lines.push(why.to_string());
                            }
                        }
                    }
                }
            }
            // The tavern dialog (E24 M7 T6e2), as its ask laid it out.
            Some(sequence::Window::Tavern) => {
                if self.tavern.is_none() {
                    match self.pending_tavern.take() {
                        Some(tavern) => self.tavern = Some(tavern),
                        None => {
                            if let Err(why) = self.screen.window_closed(at, false) {
                                self.lines.push(why.to_string());
                            }
                        }
                    }
                }
            }
            // The market's window (E24 M7 T6e3), as its ask laid it out.
            Some(sequence::Window::Market) => {
                if self.market.is_none() {
                    self.market = self.pending_market.take();
                    if self.market.is_none()
                        && let Err(why) = self.screen.window_closed(at, false)
                    {
                        self.lines.push(why.to_string());
                    }
                }
            }
            // A portrait's hero screen (E24 M7 T6d4), as its ask laid it out.
            Some(sequence::Window::Hero) => {
                if self.hero.is_none() {
                    match self.pending_hero.take() {
                        Some(hero) => self.hero = Some(hero),
                        None => {
                            if let Err(why) = self.screen.window_closed(at, false) {
                                self.lines.push(why.to_string());
                            }
                        }
                    }
                }
            }
            Some(_) if self.over.is_none() => match self.pending.take().flatten() {
                Some(mut over) => {
                    // The Shipyard's boat's steps from the deadline as it opens (E24 M7 T6e1).
                    over.tick(self.screen.deadline());
                    // The modal creature dialog's creature, stepped at its ticks (E24 M7 T6d4)
                    // from the game's generator as the screen has it now.
                    let from = (self.screen.generator(), self.screen.deadline());
                    match creature_steps(&over, &mut self.kit, from) {
                        Ok(steps) => self.creature = steps,
                        Err(why) => self
                            .lines
                            .push(format!("at {at} ms: the creature's steps: {why}")),
                    }
                    self.over = Some(over);
                }
                None => {
                    if let Err(why) = self.screen.window_closed(at, false) {
                        self.lines.push(why.to_string());
                    }
                }
            },
            _ => {}
        }
        self.creature_stepped(at);
        self.read();
    }

    /// The windows' art of the `faction` of the town a switch or a Castle Gate's jump shows given to
    /// the screen: the hall's (E24 M7 T4d1), the fort's and the guild's (T5d1).
    fn kits_of(&mut self, faction: u8) {
        let fixed = &self.fixed;
        self.screen
            .give_hall_kit(fixed.halls.kit(fixed.town, faction));
        self.screen
            .give_windows_kit(Halls::windows(&fixed.town.1, faction));
    }

    /// The visit's next level-up's dialog laid out over the screen at the model's `at` (E24 M7
    /// T6d4 part b, design-m7 §7.55: [`levels::Shown::lay`] from the session's view, in the
    /// viewer's colours); none left or one that does not lay out: the model's window closed at
    /// once (told), the engine's decision left open with every later one of the visit: the map asks
    /// them after the town screen's close (`crate::window::opened::over`; E24 M7's review, item 3).
    fn level_open(&mut self, at: u32) {
        let laid = match (self.levels.pop_front(), self.s.view()) {
            (Some(level), Some(view)) => {
                let names = (&view, &self.fixed.map.hero_names);
                // An ally's human's (E24 M7 T9) in its own colours, as the original's.
                let colour = level.lent.unwrap_or(self.fixed.colour);
                levels::Shown::lay(&mut self.kit, names, &level, colour).map(|shown| (level, shown))
            }
            (None, _) => Err("no level-up left".to_owned()),
            (Some(_), None) => Err("the session gives no view".to_owned()),
        };
        match laid {
            Ok((level, shown)) => {
                self.lines.push(format!(
                    "at {at} ms: hero {}'s level-up to level {} shown{}",
                    level.hero,
                    level.leveled.up.level,
                    if level.asks { "" } else { " (given at once)" }
                ));
                self.level_up = Some((level, shown));
                self.screen.window_changed(at);
            }
            Err(why) => {
                self.lines
                    .push(format!("at {at} ms: the visit's level-up: {why}"));
                self.levels.clear();
                if let Err(why) = self.screen.window_closed(at, false) {
                    self.lines.push(why.to_string());
                }
            }
        }
    }

    /// `input` at the model's `at` given to the visit's level-up over the screen (E24 M7 T6d4
    /// part b): at its OK a level with two offers answers the engine's decision through the
    /// session at the host's `now` with the offer chosen, the hero's next levels
    /// its answer tells shown at once (the model's window kept); then the model's close (the
    /// visit's next step, else the town). A refusal is told; the level still open then, it and
    /// every later one are the map's to ask (as [`Self::level_open`]'s).
    fn level_input(&mut self, at: u32, input: Input, now: u64) {
        let Some((_, shown)) = self.level_up.as_mut() else {
            return;
        };
        let described = shown.describes();
        match shown.step(input) {
            levels::Done::Nothing => return,
            // The held description gone (E24 L3): the dialog the topmost again with its cursor.
            levels::Done::Changed if described => {
                self.screen.window_top(at, "level_up");
                return;
            }
            levels::Done::Changed => {
                self.screen.window_changed(at);
                return;
            }
            // A right press on an offer (E24 L3): its description held over the dialog.
            levels::Done::Described(offer) => {
                let colours = (self.fixed.colour, self.fixed.bugs);
                if let Err(why) = shown.describe(&self.kit, offer, colours) {
                    self.lines.push(format!("at {at} ms: {why}"));
                    return;
                }
                self.screen.window_top(at, "message");
                return;
            }
            levels::Done::Closed => {}
        }
        let Some((level, mut shown)) = self.level_up.take() else {
            return;
        };
        // Its samples not taken yet go with it (E24 M7 T8b: a click's press, taken at once).
        self.heard.extend(shown.sounds());
        if level.asks {
            let offer = shown.offer();
            let answer = WireAnswer::LevelUp { offer };
            let next = match self.s.answer(now, answer) {
                Ok(None) => {
                    self.lines.push(format!(
                        "at {at} ms: hero {}'s level-up to level {} taken: {offer:?}",
                        level.hero, level.leveled.up.level
                    ));
                    let events = self.s.last_events();
                    let rules = self.s.rules();
                    match self.s.lent(level.hero) {
                        Some(lent) => levels::lent_levels(&lent, level.hero, rules, true),
                        None => self.s.view().map_or_else(Vec::new, |view| {
                            levels::levels_of(&events, level.hero, (&view, rules), true)
                        }),
                    }
                }
                Ok(Some(why)) => {
                    self.lines
                        .push(format!("at {at} ms: the level-up's offer refused: {why}"));
                    Vec::new()
                }
                Err(why) => {
                    self.lines.push(format!(
                        "at {at} ms: the level-up's offer: the session's error: {why}"
                    ));
                    Vec::new()
                }
            };
            // The hero's next levels (the engine draws one after the one before is answered):
            // shown at once, the model's window kept.
            // One the game still holds after a refusal: the map's to ask, before any later one.
            if next.is_empty() && self.holds(&level) {
                self.levels.clear();
            }
            if !next.is_empty() {
                for later in next.into_iter().rev() {
                    self.levels.push_front(later);
                }
                self.level_open(at);
                return;
            }
        }
        if let Err(why) = self.screen.window_closed(at, false) {
            self.lines.push(why.to_string());
        }
    }

    /// Whether the game holds the visit's level-up `level` open still: the viewer's by its hero, an
    /// ally's human's any of his.
    fn holds(&self, level: &levels::Level) -> bool {
        if level.lent.is_some() {
            return self.s.held_level().is_some();
        }
        let of = (level.hero, level.leveled.up.level);
        matches!(self.s.decision(), Some(Decision::LevelUp { level_up })
            if (level_up.hero, level_up.level) == of)
    }

    /// The creature of the dialog over the screen stepped when the frames' deadline moved since it
    /// last stepped (E24 M7 T6d4, design-m7 §7.54: its idle tick's, `dialog_creature_step`
    /// 0x4EB060, as the replay's; none while its question shows, the model holding the tick), the
    /// screen drawn again at the model's `at`.
    fn creature_stepped(&mut self, at: u32) {
        let deadline = self.screen.deadline();
        // The Shipyard's boat (E24 M7 T6e1) on the same deadline.
        if let Some(over) = self.over.as_mut()
            && over.tick(deadline)
        {
            self.screen.window_changed(at);
        }
        if let (Some(over), Some((steps, seen))) = (self.over.as_mut(), self.creature.as_mut())
            && deadline != *seen
        {
            *seen = deadline;
            step_creature(over, steps);
            self.screen.window_changed(at);
        }
    }

    /// The window's `given` input at the model's `t` and the host's `now` while a portrait's hero
    /// screen shows over the town screen (E24 M7 T6d4, design-m7 §7.54): the model played to it
    /// with the mouse's point (its window takes no other: the town's procedure held, its frames'
    /// deadline kept), then the input the screen's (its moves through the session, M6's); its
    /// close told ([`Self::hero_closed`]).
    fn hero_input(&mut self, t: u32, given: &Given, now: u64) {
        let at = t.max(self.screen.now() + 1);
        let point = match *given {
            Given::Event(Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. }, _) => {
                Some([x, y])
            }
            _ => None,
        };
        if let Some(point) = point {
            self.mouse = point;
        }
        let inputs: Vec<Timed> = point
            .map(|point| Timed {
                at,
                input: Input::Pointer(point),
            })
            .into_iter()
            .collect();
        if let Err(why) = self.screen.play(&inputs, at) {
            self.lines.push(why.to_string());
        }
        let Some(hero) = self.hero.as_mut() else {
            return;
        };
        hero.input(&mut *self.s, given, now);
        let (lines, closed) = (hero.report(), hero.closed());
        let paid = hero.enlisted().is_some();
        self.lines
            .extend(lines.into_iter().map(|l| format!("at {at} ms: {l}")));
        // An Upgrade's price on the resource bar at once (E24 M6, design-m6 §6.71).
        if paid {
            self.give_after(at, self.shown());
        }
        if closed {
            self.hero_closed(at);
        }
        self.read();
    }

    /// The portrait's hero screen closed at the model's `at` (E24 M7 T6d4, design-m7 §7.54): after
    /// a move made in it the facts after it given from the session's view (the bars with the
    /// move: the screen's moves reach the map only at the town screen's close, its
    /// `Closing::after`), then the model's close (the click's end, the hover at the click's point,
    /// the frame steps due; no redraw of the original's own: the town composed whole again).
    fn hero_closed(&mut self, at: u32) {
        let Some(mut hero) = self.hero.take() else {
            return;
        };
        self.lines.extend(
            hero.report()
                .into_iter()
                .map(|l| format!("at {at} ms: {l}")),
        );
        let took = hero.moved() && self.give_after(at, self.shown());
        if let Err(why) = self.screen.window_closed(at, took) {
            self.lines.push(why.to_string());
        }
    }

    /// The hero screen of the hero of `bar` in `bars` (E24 M7 T6d4, design-m7 §7.54:
    /// `town_garrison_click`'s mode 4, `hero_screen_show` with `hero_screen_no_dismiss` 1) laid out
    /// from the session's view for the window the click opens at the model's `at`: M6's screen
    /// without Dismiss (`hero_play::Fixed::no_dismiss`), on another player's turn gated as M8's
    /// (`hero_play::Fixed::waiting`: mode 4 has no turn test); a screen that does not lay out told
    /// (the window closed at once).
    fn hero_open(&mut self, at: u32, bars: Bars, bar: Bar) {
        let Some(hero) = bars.heroes[usize::from(bar == Bar::Lower)] else {
            self.lines.push(format!(
                "at {at} ms: a hero screen of a bar without its hero"
            ));
            return;
        };
        let fixed = hero_play::Fixed {
            layout: self.fixed.layout,
            archives: self.kit.archives(),
            tables: self.fixed.battle,
            art: self.fixed.tables,
            catalogue: self.fixed.texts,
            manifest: self.fixed.manifest,
            visitors: &[],
            sod: self.s.sod(),
            no_dismiss: true,
            player: self.fixed.colour,
            bugs: self.fixed.bugs,
            waiting: self.fixed.waiting,
            keys: self.fixed.keys,
        };
        // An ally's (E24 M7 T9, design-m7 §7.93): what the town's answer tells of it.
        let ally = self.facts.screens.iter().find_map(|(town, screen)| {
            let ally = screen.allies.iter().find(|a| a.hero == hero)?;
            Some((*town, ally.clone()))
        });
        match HeroScreen::open_told(&*self.s, fixed, hero, ally) {
            Ok(mut screen) => {
                self.lines
                    .extend((screen.report().into_iter()).map(|l| format!("at {at} ms: {l}")));
                self.pending_hero = Some(screen);
            }
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the hero screen: {why}")),
        }
    }

    /// The window's `given` input at the model's `t` and the host's `now` while a hire shows over
    /// the screen (E24 M7 T5d2): the model played to it with the mouse's point (its window takes
    /// no other), the hire's cards stepped as the deadline moved, then the input the hire's (its
    /// answers through the session); its close told ([`Self::hire_closed`]).
    fn hire_input(&mut self, t: u32, given: &Given, now: u64) {
        let at = t.max(self.screen.now() + 1);
        let point = match *given {
            Given::Event(Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. }, _) => {
                Some([x, y])
            }
            _ => None,
        };
        let inputs: Vec<Timed> = point
            .map(|point| Timed {
                at,
                input: Input::Pointer(point),
            })
            .into_iter()
            .collect();
        if let Err(why) = self.screen.play(&inputs, at) {
            self.lines.push(why.to_string());
        }
        let Some(hire) = self.hire.as_mut() else {
            return;
        };
        hire.step_at(self.screen.deadline());
        hire.input(&mut *self.s, given, now);
        // A card's creature dialog run over it moves the frames' deadline (E24 M6 T9).
        if hire.ran_creature() {
            self.screen.creature_ran(at);
            hire.step_at(self.screen.deadline());
        }
        // A window of its own loop over it holds the deadline, the overdue step at its close
        // (design-m7 §7.105).
        self.screen.hire_covered(at, hire.covered());
        hire.step_at(self.screen.deadline());
        let lines = hire.report();
        let (changed, closed) = (hire.changed(), hire.closed().is_some());
        self.lines
            .extend(lines.into_iter().map(|l| format!("at {at} ms: {l}")));
        if changed {
            self.screen.window_changed(at);
        }
        if closed {
            self.hire_closed(at);
        }
        self.read();
    }

    /// The Shipyard's boat dialog of the town shown laid out at the model's `at` (E24 M7 T6e1,
    /// design-m7 §7.65: [`shipyard`] with the town's faction, the viewer's treasury from the view
    /// and whether the town is read alone, [`Screen::reads`]: Build disabled then); one that does
    /// not lay out told (the window closed at once).
    fn shipyard_open(&mut self, at: u32) {
        let place = self.shown();
        let town = self.facts.list.get(place).map(|l| l.town);
        let laid = self
            .s
            .view()
            .ok_or_else(|| "the session gives no view".to_owned())
            .and_then(|view| {
                let town = town.ok_or("the town is not in the list")?;
                let faction = (view.towns.iter().find(|t| t.town == town))
                    .and_then(|t| u8::try_from(t.faction).ok())
                    .ok_or("the town is not in the view")?;
                let (treasury, _) = kingdom_bar(&view, self.s.rules());
                let price = h3_map_view::shipyard::town_price(self.s.rules());
                let given = (&treasury, price, self.screen.reads());
                shipyard(&mut self.kit, (faction, town), given, self.fixed.colour)
            });
        match laid {
            Ok(over) => {
                self.lines
                    .push(format!("at {at} ms: the Shipyard's dialog opened"));
                self.pending = Some(Some(over));
            }
            Err(why) => {
                self.lines
                    .push(format!("at {at} ms: the Shipyard's dialog: {why}"));
                self.pending = Some(None);
            }
        }
    }

    /// The Shipyard's Build at the model's `at` and the host's `now` (E24 M7 T6e1): the engine's
    /// `BuildBoat` through the session (a refusal or an error told: the dialog closed as by
    /// Cancel), the facts after it from the view with the town's ship standing (the original's
    /// `town_screen_show_build` 20 builds it whatever the screen's answer said), given to the
    /// screen for the ship's show; the screen's own facts (the resource bar) its once the show
    /// ended ([`Self::after_show`]). Whether it was taken.
    fn boat(&mut self, at: u32, command: GameCommand, now: u64) -> bool {
        match self.s.manage(now, command.clone()) {
            Ok(None) => self.lines.push(format!("at {at} ms: {command:?} taken")),
            Ok(Some(why)) => {
                self.lines
                    .push(format!("at {at} ms: {command:?} refused: {why}"));
                return false;
            }
            Err(why) => {
                self.lines.push(format!(
                    "at {at} ms: {command:?}: the session's error: {why}"
                ));
                return false;
            }
        }
        let place = self.shown();
        let town = self.facts.list.get(place).map(|l| l.town);
        let mut screens = (town.and_then(|t| self.ask_screen(at, t)))
            .unwrap_or_else(|| self.facts.screens.clone());
        for (_, screen) in screens.iter_mut().filter(|(t, _)| Some(*t) == town) {
            screen.ship = true;
        }
        let facts = self.facts_with(place, &screens).map(|mut facts| {
            if let (Some(now), Some(before)) =
                (facts.towns.get_mut(place), self.facts.towns.get(place))
            {
                now.keep_panel(before);
            }
            facts
        });
        let facts = match facts {
            Ok(facts) => &self.chain.push(facts).item,
            Err(why) => {
                self.lines
                    .push(format!("at {at} ms: the facts after it: {why}"));
                return false;
            }
        };
        match facts.town(&mut self.kit, place) {
            Ok(shown) => {
                self.screen.give(shown);
                self.after_show = Some(facts);
                true
            }
            Err(why) => {
                self.lines.push(format!("at {at} ms: {why}"));
                false
            }
        }
    }

    /// The Magic University of the town shown for the hero of `bar` at the model's `at` and the
    /// host's `now` (E24 M7 T6e1, design-m7 §7.65): `TownCommand::University` through the session
    /// (a refusal or an error told: the window closed at once), M6's dialog laid out from the
    /// engine's decision in the view (`university_play::University`, at the town's place with the
    /// Conflux's building), the mouse where the click left it (T6E-5); one that does not lay out
    /// told, the decision left. On another player's turn (E24 M7 T6e2) laid out read-only from the
    /// view, nothing sent.
    fn university_open(&mut self, at: u32, bar: Bar, now: u64) {
        let place = self.shown();
        let bars = self
            .s
            .view()
            .and_then(|view| Bars::of(&view, self.facts, place));
        let Some((town, Some(hero))) =
            bars.map(|b| (b.town, b.heroes[usize::from(bar == Bar::Lower)]))
        else {
            self.lines.push(format!(
                "at {at} ms: the University: no student in the view"
            ));
            return;
        };
        let fixed = university_play::Fixed {
            layout: self.fixed.layout,
            archives: self.kit.archives(),
            catalogue: self.fixed.texts,
            player: self.fixed.colour,
            bugs: self.fixed.bugs,
        };
        // On another player's turn (E24 M7 T6e2, `MCL-STUB-208` lifted; MCL-Q103 (a)): laid out
        // read-only from the view, no command sent (a server refuses it off the player's turn).
        if self.fixed.waiting {
            let opened = self
                .s
                .view()
                .ok_or_else(|| "the session gives no view".to_owned())
                .and_then(|view| {
                    University::open_waiting(&view, self.s.rules(), (town, hero), fixed)
                });
            match opened {
                Ok(mut university) => {
                    self.lines.push(format!(
                        "at {at} ms: the University's dialog opened on another's turn"
                    ));
                    university.mouse_at(self.mouse);
                    self.pending_university = Some(university);
                }
                Err(why) => self
                    .lines
                    .push(format!("at {at} ms: the University's dialog: {why}")),
            }
            return;
        }
        let command = GameCommand::Town {
            command: TownCommand::University { town, hero },
        };
        match self.s.manage(now, command.clone()) {
            Ok(None) => self.lines.push(format!("at {at} ms: {command:?} taken")),
            Ok(Some(why)) => {
                self.lines
                    .push(format!("at {at} ms: {command:?} refused: {why}"));
                return;
            }
            Err(why) => {
                self.lines.push(format!(
                    "at {at} ms: {command:?}: the session's error: {why}"
                ));
                return;
            }
        }
        match University::open(&*self.s, fixed) {
            Ok(mut university) => {
                self.lines
                    .push(format!("at {at} ms: the University's dialog opened"));
                university.mouse_at(self.mouse);
                self.pending_university = Some(university);
            }
            Err(why) => {
                self.lines
                    .push(format!("at {at} ms: the University's dialog: {why}"));
                let leave = WireAnswer::University {
                    answer: h3_protocol::wire::game::UniversityAnswer::Leave {},
                };
                if let Err(why) = self.s.answer(now, leave) {
                    self.lines.push(format!("at {at} ms: its leave: {why}"));
                }
            }
        }
    }

    /// The window's `given` input at the model's `t` and the host's `now` while the Magic
    /// University's dialog shows (E24 M7 T6e1): the model played to it with the mouse's point
    /// (the town's procedure held), the input the dialog's (its answers the session's); what
    /// shows topmost told to the model ([`Screen::window_top`]: its page, a box over it); its
    /// close told ([`Self::university_closed`]).
    fn university_input(&mut self, t: u32, given: &Given, now: u64) {
        let at = t.max(self.screen.now() + 1);
        let input = match *given {
            Given::Event(Event::Pointer(Some((x, y))), _) => Some(Input::Pointer([x, y])),
            Given::Event(
                Event::Click {
                    down: true,
                    at: (x, y),
                },
                _,
            ) => Some(Input::Press([x, y])),
            Given::Event(
                Event::Click {
                    down: false,
                    at: (x, y),
                },
                _,
            ) => Some(Input::Release([x, y])),
            Given::Event(Event::Key(SdlKey::Return), _) => Some(Input::KeyDown(Key::Return)),
            Given::Event(Event::KeyUp(SdlKey::Return), _) => Some(Input::KeyUp(Key::Return)),
            Given::Event(Event::Key(SdlKey::Escape), _) => Some(Input::KeyDown(Key::Escape)),
            Given::Event(Event::KeyUp(SdlKey::Escape), _) => Some(Input::KeyUp(Key::Escape)),
            _ => None,
        };
        let inputs: Vec<Timed> = input.map(|input| Timed { at, input }).into_iter().collect();
        if let Err(why) = self.screen.play(&inputs, at) {
            self.lines.push(why.to_string());
        }
        let Some(university) = self.university.as_mut() else {
            return;
        };
        let top = university.top();
        university.input(&mut *self.s, given, now);
        let lines = university.report();
        let (changed, closed, shown) = (
            university.changed(),
            university.closed().is_some(),
            university.top(),
        );
        self.lines
            .extend(lines.into_iter().map(|l| format!("at {at} ms: {l}")));
        if shown != top && !closed {
            self.screen.window_top(at, shown);
        } else if changed {
            self.screen.window_changed(at);
        }
        if closed {
            self.university_closed(at);
        }
        self.read();
    }

    /// The Magic University's dialog closed at the model's `at` (E24 M7 T6e1): after a purchase
    /// the screen's facts the view's (the resource bar drawn again, 0x5D3B00: the town's view
    /// draws nothing else of it), then the model's close.
    fn university_closed(&mut self, at: u32) {
        let Some(university) = self.university.take() else {
            return;
        };
        if university.bought() {
            let place = self.shown();
            match self.facts_after(at, place) {
                Ok(facts) => self.facts = &self.chain.push(facts).item,
                Err(why) => self
                    .lines
                    .push(format!("at {at} ms: the facts after it: {why}")),
            }
        }
        self.lines
            .push(format!("at {at} ms: the University's dialog closed"));
        if let Err(why) = self.screen.window_closed(at, false) {
            self.lines.push(why.to_string());
        }
    }

    /// The town shown's tavern dialog laid out at the model's `at` and the host's `now` (E24 M7
    /// T6e2, design-m7 §7.71): M6's `tavern_play::Tavern` at the town's place (its visitor's
    /// refusal, on another player's turn no rumour and Recruit disabled, in an ally's town no hero
    /// visits Recruit disabled: MCL-Q180 (a)), its rumour asked of the
    /// session (it opens once the answer came, the screen's window meanwhile shown without it).
    fn tavern_open(&mut self, at: u32, now: u64) {
        let place = self.shown();
        // The town's visitor refuses Recruit (`tavern_recruit_visitor_test` 0x5D821E).
        let visitor = (self.s.view())
            .and_then(|view| Bars::of(&view, self.facts, place))
            .is_some_and(|bars| bars.heroes[1].is_some());
        // An ally's town is read from afar, nothing served (MCL-Q180 (a), the user, 2026-12-28; the
        // original hires there: `town_tavern_click` 0x5D82B0).
        let ally = self.of_ally(place) && !visitor;
        let fixed = tavern_play::Fixed {
            layout: self.fixed.layout,
            town: &self.fixed.town.1,
            archives: self.kit.archives(),
            tables: self.fixed.battle,
            art: self.fixed.tables,
            catalogue: self.fixed.texts,
            manifest: self.fixed.manifest,
            videos: self.fixed.videos.to_vec(),
            sod: self.s.sod(),
            player: self.fixed.colour,
            bugs: self.fixed.bugs,
            place: Place::Town {
                visitor,
                waiting: self.fixed.waiting,
                ally,
            },
        };
        let mut tavern = Tavern::new(fixed);
        let mouse = self.mouse;
        tavern.input(
            &mut *self.s,
            &Given::Event(Event::Pointer(Some((mouse[0], mouse[1]))), None),
            now,
        );
        if let Err(why) = tavern.ask(&mut *self.s, now) {
            self.lines
                .push(format!("at {at} ms: the tavern dialog: {why}"));
            return;
        }
        self.lines
            .extend((tavern.report().into_iter()).map(|l| format!("at {at} ms: {l}")));
        self.pending_tavern = Some(tavern);
    }

    /// The window's `given` input (none: a pass without one) at the model's `t` and the host's
    /// `now` while the tavern dialog shows (E24 M7 T6e2): the model played to it with the mouse's
    /// point (the town's procedure held), the input the dialog's (its rumour, guild and held hero
    /// screen the session's); what shows topmost told to the model ([`Screen::window_top`]: an
    /// offer's held hero screen, the Thieves' Guild and its own held boxes); its close told
    /// ([`Self::tavern_closed`]).
    fn tavern_input(&mut self, t: u32, given: Option<&Given>, now: u64) {
        let at = t.max(self.screen.now() + u32::from(given.is_some()));
        let input = match given {
            Some(Given::Event(Event::Pointer(Some((x, y))), _)) => Some(Input::Pointer([*x, *y])),
            Some(Given::Event(
                Event::Click {
                    down: true,
                    at: (x, y),
                },
                _,
            )) => Some(Input::Press([*x, *y])),
            Some(Given::Event(
                Event::Click {
                    down: false,
                    at: (x, y),
                },
                _,
            )) => Some(Input::Release([*x, *y])),
            Some(Given::Event(Event::Key(SdlKey::Return), _)) => Some(Input::KeyDown(Key::Return)),
            Some(Given::Event(Event::KeyUp(SdlKey::Return), _)) => Some(Input::KeyUp(Key::Return)),
            Some(Given::Event(Event::Key(SdlKey::Escape), _)) => Some(Input::KeyDown(Key::Escape)),
            Some(Given::Event(Event::KeyUp(SdlKey::Escape), _)) => Some(Input::KeyUp(Key::Escape)),
            _ => None,
        };
        let inputs: Vec<Timed> = input.map(|input| Timed { at, input }).into_iter().collect();
        if given.is_some()
            && let Err(why) = self.screen.play(&inputs, at)
        {
            self.lines.push(why.to_string());
        }
        let Some(tavern) = self.tavern.as_mut() else {
            return;
        };
        let top = tavern.top();
        match given {
            Some(given) => tavern.input(&mut *self.s, given, now),
            None => tavern.tick(&mut *self.s, now),
        }
        let lines = tavern.report();
        let (changed, closed, shown) = (tavern.changed(), tavern.closed().is_some(), tavern.top());
        self.lines
            .extend(lines.into_iter().map(|l| format!("at {at} ms: {l}")));
        if shown != top && !closed {
            self.screen.window_top(at, shown);
        } else if changed && given.is_some() {
            self.screen.window_changed(at);
        }
        if closed {
            self.tavern_closed(at, now);
        }
        self.read();
    }

    /// The tavern dialog closed at the model's `at` and the host's `now` (E24 M7 T6e2, design-m7
    /// §7.71): its Recruit the town's hire (`TownCommand::Hire` of the slot through the session; a
    /// refusal or an error told, the close then Cancel's), the facts after it given to the model
    /// (the hired hero the visitor) and the panel's from the hire's dissolve's first step, the
    /// hired hero's visit's boxes and level-ups from the command's events as a build's
    /// (`levels::visiting`); then the model's close.
    fn tavern_closed(&mut self, at: u32, now: u64) {
        let Some(tavern) = self.tavern.take() else {
            return;
        };
        let place = self.shown();
        let slot = tavern.hired();
        let town = self.facts.list.get(place).map(|l| l.town);
        let took = match (slot, town) {
            (Some(slot), Some(town)) => self.hire_hero(at, (town, slot), now),
            _ => false,
        };
        self.lines.push(format!(
            "at {at} ms: the tavern dialog closed{}",
            if took { " after a hire" } else { "" }
        ));
        if let Err(why) = self.screen.window_closed(at, took) {
            self.lines.push(why.to_string());
        }
    }

    /// The tavern's hire of `slot` in `town` at the model's `at` and the host's `now` (E24 M7
    /// T6e2): `TownCommand::Hire` through the session, the facts after it from the view given to
    /// the model and kept for the panel ([`Self::after_hire`]), the hired hero's visit
    /// (`Screen::build_visit`). Whether it was taken.
    fn hire_hero(&mut self, at: u32, (town, slot): (u16, usize), now: u64) -> bool {
        let command = GameCommand::Town {
            command: TownCommand::Hire {
                town,
                slot: u8::try_from(slot).unwrap_or(u8::MAX),
            },
        };
        match self.s.manage(now, command.clone()) {
            Ok(None) => self.lines.push(format!("at {at} ms: {command:?} taken")),
            Ok(Some(why)) => {
                self.lines
                    .push(format!("at {at} ms: {command:?} refused: {why}"));
                return false;
            }
            Err(why) => {
                self.lines.push(format!(
                    "at {at} ms: {command:?}: the session's error: {why}"
                ));
                return false;
            }
        }
        let place = self.shown();
        // The hired hero's visit (`town_tavern_click`'s `town_visit_buildings` 0x5D846C): its
        // boxes and level-ups from the hire's events.
        let events = self.s.last_events();
        let view = self.s.view();
        let after = self.facts_after(at, place);
        let facts = match after {
            Ok(facts) => &self.chain.push(facts).item,
            Err(why) => {
                self.lines
                    .push(format!("at {at} ms: the facts after it: {why}"));
                return false;
            }
        };
        let heroes = (view.as_ref())
            .and_then(|view| Bars::of(view, facts, place))
            .map_or([None, None], |bars| [None, bars.heroes[1]]);
        // The hired hero is the viewer's: its own points tell the Vortex's box.
        let visited = (view.as_ref()).map_or_else(VisitedTown::default, |view| {
            VisitedTown::of(view, town, &levels::here(self.s))
        });
        let lent = levels::lent(&*self.s, heroes);
        let visiting = levels::visiting(
            &events,
            (heroes, visited, &lent),
            (view.as_ref(), self.s.rules()),
            self.kit.texts,
        );
        if !visiting.boxes.is_empty() {
            self.lines.push(format!(
                "at {at} ms: the hired hero's visit's boxes: {:?}",
                visiting.boxes
            ));
        }
        match facts.town(&mut self.kit, place) {
            Ok(shown) => self.screen.give(shown),
            Err(why) => {
                self.lines.push(format!("at {at} ms: {why}"));
                return false;
            }
        }
        self.after_hire = Some((facts, self.screen.taken() + 1));
        self.levels.extend(visiting.levels);
        self.screen.build_visit(visiting.steps);
        true
    }

    /// The hire closed at the model's `at` (E24 M7 T5d2): after a purchase the facts after it
    /// given (over the fort its rows' counts first, `played::fort`; the town's from the view),
    /// then the model's close (the fort or the town the topmost again).
    fn hire_closed(&mut self, at: u32) {
        let Some(hire) = self.hire.take() else {
            return;
        };
        let mut took = hire.bought();
        self.lines.push(format!(
            "at {at} ms: the hire closed{}",
            if took { " after a purchase" } else { "" }
        ));
        if took {
            if self.screen.window_open().is_some() {
                self.fort(at);
            }
            took = self.give_after(at, self.shown());
        }
        if let Err(why) = self.screen.window_closed(at, took) {
            self.lines.push(why.to_string());
        }
    }

    /// The hire of the original id `building` in the town shown, at the model's `at` and the host's
    /// `now` (E24 M7 T5d2): `TownCommand::Recruit` through the session (one the engine refuses:
    /// the other buildings of its creature line and step by the record's roles, `played::recruiting`,
    /// since E24 M7 T8), M6's recruit dialog laid out from the view for the window the click opens
    /// (an ally's town's read-only, no `Recruit` sent: `recruit_dialog_init_town` 0x5515C8 sets its
    /// +0x4C for a town not the current player's);
    /// a refusal or a dialog that does not lay out told (the window closed at once), an open hire
    /// then closed.
    fn hire_open(&mut self, at: u32, building: u8, now: u64) {
        let place = self.shown();
        let Some(listed) = self.facts.list.get(place) else {
            return;
        };
        let town = listed.town;
        let faction = self
            .s
            .view()
            .and_then(|v| v.towns.iter().find(|t| t.town == town).map(|t| t.faction));
        // The building, then those of its creature line and step by the record's roles (a horde's
        // dwelling, a dwelling's horde: E24 M7 T8, R3-7, R4-1).
        let buildings = faction.map_or_else(
            || vec![building],
            |f| played::recruiting(self.s.rules(), f, building),
        );
        if self.fixed.waiting || self.of_ally(place) {
            self.hire_read(at, (town, &buildings), now);
            return;
        }
        let mut taken = false;
        for &original in &buildings {
            let index = faction.and_then(|f| played::build_index(self.s.rules(), f, original));
            let Some(index) = index else {
                self.lines.push(format!(
                    "at {at} ms: no building {original} in town {town}'s record"
                ));
                continue;
            };
            let command = GameCommand::Town {
                command: TownCommand::Recruit {
                    town,
                    building: index,
                },
            };
            match self.s.manage(now, command.clone()) {
                Ok(None) => {
                    self.lines.push(format!("at {at} ms: {command:?} taken"));
                    taken = true;
                    break;
                }
                Ok(Some(why)) => self
                    .lines
                    .push(format!("at {at} ms: {command:?} refused: {why}")),
                Err(why) => {
                    self.lines.push(format!(
                        "at {at} ms: {command:?}: the session's error: {why}"
                    ));
                    return;
                }
            }
        }
        if !taken {
            return;
        }
        let fixed = recruit_play::Fixed {
            layout: self.fixed.layout,
            archives: self.kit.archives(),
            tables: self.fixed.battle,
            catalogue: self.fixed.texts,
            manifest: self.fixed.manifest,
            player: self.fixed.colour,
            bugs: self.fixed.bugs,
        };
        match Recruit::open(&*self.s, fixed, now) {
            Ok(hire) => {
                self.lines
                    .push(format!("at {at} ms: the recruit dialog opened"));
                self.pending_hire = Some(hire);
            }
            Err(why) => {
                self.lines
                    .push(format!("at {at} ms: the recruit dialog: {why}"));
                let close = h3_protocol::wire::game::Answer::Hire {
                    answer: h3_protocol::wire::game::HireAnswer::Close {},
                };
                if let Err(why) = self.s.answer(now, close) {
                    self.lines.push(format!("at {at} ms: its close: {why}"));
                }
            }
        }
    }

    /// Whether the town at `place` of the facts' list is another player's, an ally's.
    fn of_ally(&self, place: usize) -> bool {
        self.facts.towns.get(place).is_some_and(|town| town.ally)
    }

    /// The hire of the first of the original ids `buildings` that sells (`played::recruiting`'s) in
    /// `town` on another player's turn (E24 M8 T5b2c3b, design-m8 §8.27) or in an ally's town
    /// (MCL-Q195, §8.57), at the model's `at` and the host's `now`: no `Recruit` sent (the engine
    /// refuses it off the player's turn and in a town not its own), M6's recruit dialog laid out
    /// read-only from the view's hire (`played::hire`); a hire that does not read or lay out told
    /// (the window closed at once).
    fn hire_read(&mut self, at: u32, (town, buildings): (u16, &[u8]), now: u64) {
        let hire = self
            .s
            .view()
            .ok_or_else(|| "the session gives no view".to_owned())
            .and_then(|view| played::hire(&view, (town, buildings), self.s.rules()));
        let fixed = recruit_play::Fixed {
            layout: self.fixed.layout,
            archives: self.kit.archives(),
            tables: self.fixed.battle,
            catalogue: self.fixed.texts,
            manifest: self.fixed.manifest,
            player: self.fixed.colour,
            bugs: self.fixed.bugs,
        };
        let opened = hire.and_then(|hire| Recruit::open_waiting(&*self.s, fixed, &hire, now));
        match opened {
            Ok(hire) => {
                self.lines.push(format!(
                    "at {at} ms: the recruit dialog opened {}",
                    if self.fixed.waiting {
                        "on another's turn"
                    } else {
                        "in an ally's town"
                    }
                ));
                self.pending_hire = Some(hire);
            }
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the recruit dialog: {why}")),
        }
    }

    /// Ended at the model's `t` with its cancel, `why` (told), for a message the session kept on
    /// another player's turn or its error (E24 M8 T5b2c3c, design-m8 §8.28), since E24 M6 T8
    /// (design-m6 §6.50) for the viewer's own turn's end too (`town_screen_proc` 0x5D3281, its
    /// exit 0x7800): the windows over it gone (a decision of theirs is the session's: it answered
    /// it at the turn's end), the model's end as Exit's ([`Screen::cancel`]), the town without
    /// them composed again for the fade out.
    pub(crate) fn cancel(&mut self, t: u32, why: &str) {
        if let Err(e) = self.screen.play(&[], t) {
            self.lines.push(e.to_string());
        }
        self.over = None;
        self.pending = None;
        self.creature = None;
        self.remains = None;
        // A portrait's hero screen too (E24 M7 T6d4), its memories kept.
        if let Some(mut hero) = self.hero.take() {
            hero.shut(&mut *self.s, why);
            let at = self.screen.now();
            let lines = hero.report().into_iter();
            self.lines.extend(lines.map(|l| format!("at {at} ms: {l}")));
        }
        self.pending_hero = None;
        self.hire = None;
        self.pending_hire = None;
        // The University's (E24 M7 T6e1: its decision the session drops with the turn's end).
        self.university = None;
        self.pending_university = None;
        // The tavern dialog's (E24 M7 T6e2: on another player's turn it sends nothing).
        self.tavern = None;
        self.pending_tavern = None;
        // The market's (E24 M7 T6e3: its decision the session drops with the turn's end).
        self.market = None;
        self.pending_market = None;
        self.after_hire = None;
        self.jumped.drop_facts();
        self.after_show = None;
        // The visit's level-ups (E24 M7 T6d4 part b).
        self.levels.clear();
        self.level_up = None;
        self.held = None;
        self.bar_after_box = None;
        self.last = None;
        self.screen.cancel();
        self.lines.push(format!(
            "at {} ms: {why}: the screen ends",
            self.screen.now()
        ));
        self.read();
    }

    /// The model's lines read since the last time: the music asked for kept, its close kept.
    fn read(&mut self) {
        for (_, kind, value) in &self.screen.lines()[self.read..] {
            // (Another player's turn plays its own tune on: the request dropped there, E24 M8,
            // design-m8 §8.53.)
            if kind == "music" && !self.fixed.waiting {
                self.music = value.split(' ').next().map(str::to_owned);
                self.track.clone_from(&self.music);
            }
        }
        self.read = self.screen.lines().len();
        if let Some(closed) = self.screen.closed {
            self.end = Some(closed);
            self.lines
                .push(format!("at {closed} ms: the town screen closed"));
        }
    }

    /// What `input` at the model's `at` asks answered before the screen plays it (E24 M7 T3b,
    /// design §7.22; [`Screen::ask`]): a window laid out from the session's view; a stack's move,
    /// since E24 M7 T3b2b the heroes' moves (`TownCommand::Heroes`: the map learns them at the
    /// close, design-m7 §7.24) or a window's command sent through the session
    /// (`Session::manage`, a refusal told) and the facts after it given from its view; since E24
    /// M7 T6d4 a portrait's hero screen, a bar's hero's quick view and a held stack's creature
    /// dialog (design-m7 §7.54). Whether the screen plays the input (false: dropped).
    fn answer(&mut self, at: u32, input: Input, now: u64) -> bool {
        let Some(ask) = self.screen.ask(input) else {
            return true;
        };
        // The hall (E24 M7 T4d1): its facts the view's and the offer's, a build the session's;
        // since E24 M8 T5a its click held while the offer is asked (dropped now, played again at
        // the next pass).
        if let Ask::Hall = ask {
            if !self.hall(at) {
                self.held = Some(input);
                return false;
            }
            return true;
        }
        if let Ask::Build(building) = ask {
            return self.build(at, building, now);
        }
        // The fort's window and the guild (E24 M7 T5d1): their facts the view's, the book's
        // purchase the session's.
        match ask {
            Ask::Fort => {
                self.fort(at);
                return true;
            }
            Ask::Guild => {
                self.guild(at);
                return true;
            }
            Ask::BuyBook => return self.buy_book(at, now),
            // The hires (E24 M7 T5d2): M6's recruit dialog over the screen or the fort.
            Ask::Hire(building) => {
                self.hire_open(at, building, now);
                return true;
            }
            // The Blacksmith and the Skeleton Transformer (E24 M7 T6a4): their facts the view's
            // and the ruleset's, the machine's purchase and the Transformer's work the session's.
            Ask::Smith(building) => {
                self.smith(at, building);
                return true;
            }
            // Buy's click played only when the engine took the purchase (E24 M7 T8, R3-2: else
            // the dialog stays, no box, as a refused build's).
            Ask::BuyMachine(building) => return self.buy_machine(at, building, now),
            Ask::Transformer(_) => {
                self.transformer(at);
                return true;
            }
            Ask::Transform { bar, steps } => {
                self.transform(at, (bar, &steps), now);
                return true;
            }
            // The Shipyard's boat dialog and the Magic University (E24 M7 T6e1, design-m7 §7.65):
            // M6's dialogs over the screen, Build's boat and the University's decision the
            // session's.
            Ask::Shipyard => {
                self.shipyard_open(at);
                return true;
            }
            Ask::University(bar) => {
                self.university_open(at, bar, now);
                return true;
            }
            // The tavern dialog (E24 M7 T6e2, design-m7 §7.71): M6's over the screen, its rumour
            // and Thieves' Guild the session's, its Recruit the town's hire.
            Ask::Tavern => {
                self.tavern_open(at, now);
                return true;
            }
            // The Castle Gate's town list (E24 M7 T6e4, design-m7 §7.80): M6's over the screen,
            // its OK the session's jump.
            Ask::Gate => return self.gate_open(at),
            // The market's window (E24 M7 T6e3, design-m7 §7.75): M6's over the screen, its trades
            // the session's.
            Ask::Market(first) => {
                self.market_open(at, first, now);
                return true;
            }
            _ => {}
        }
        let place = self.shown();
        let Some(view) = self.s.view() else {
            self.lines
                .push(format!("at {at} ms: {ask:?}: the session gives no view"));
            return false;
        };
        // An ally's hero there as the town's answer tells it (E24 M7 T9, design-m7 §7.93): the bars'
        // dialogs show it as an own one.
        let view = played::with_allies(&view, &self.facts.screens);
        let Some(bars) = Bars::of(&view, self.facts, place) else {
            self.lines
                .push(format!("at {at} ms: {ask:?}: the town is not in the list"));
            return false;
        };
        // A portrait's hero screen (E24 M7 T6d4, design-m7 §7.54): M6's, laid out from the view.
        if let Ask::Hero(bar) = ask {
            self.hero_open(at, bars, bar);
            return true;
        }
        let fixed = &self.fixed;
        let sources = creature_dialog::Sources {
            manifest: fixed.manifest,
            rules: self.s.rules(),
            tables: fixed.battle,
            catalogue: fixed.texts,
        };
        // A bar's hero's quick view held by the right button (E24 M7 T6d4, design-m7 §7.54: M6's
        // at `QUICK_AT`, the replay's), no command.
        if let Ask::Quick(bar) = ask {
            let art = &fixed.tables.status;
            let laid = (&fixed.layout.hero_quick_view, art, art.portraits.as_slice());
            let quick = bars.quick(bar, &view, &sources, laid);
            self.lines.push(format!(
                "at {at} ms: {ask:?}{}",
                if quick.is_some() {
                    ""
                } else {
                    ": not laid out"
                }
            ));
            self.pending = Some(quick.map(Over::Quick));
            return true;
        }
        if matches!(
            ask,
            Ask::View { .. } | Ask::Split { .. } | Ask::CreatureType { .. } | Ask::Held(_)
        ) {
            // The creature dialog's Upgrade the engine's (E24 M7 R6, design-m7 §7.85: the town
            // screen's answer's, asked at each load and after each command), a stack held by the
            // right button with the town (no buttons).
            let screens = &self.facts.screens;
            let offers = (screens.iter().find(|&&(t, _)| t == bars.town))
                .map_or(&[][..], |(_, screen)| &screen.upgrades);
            let given = (&sources, fixed.colour, fixed.bugs, offers);
            match bars.child(&ask, &view, given, &mut self.kit, &mut self.memory) {
                Ok(mut child) => {
                    // On another player's turn its Upgrade and Dismiss disabled (E24 M8 T5b2c3b,
                    // `creature_dialog_run` 0x5F4806).
                    if self.fixed.waiting
                        && let Some(Child::Creature(open)) = child.as_mut()
                    {
                        open.wait();
                    }
                    self.lines.push(format!(
                        "at {at} ms: {ask:?}{}",
                        if child.is_some() {
                            ""
                        } else {
                            ": not laid out"
                        }
                    ));
                    self.pending = Some(child.map(|c| Over::Child(Box::new(c))));
                }
                Err(why) => {
                    self.lines.push(format!("at {at} ms: {ask:?}: {why}"));
                    self.pending = Some(None);
                }
            }
            return true;
        }
        let Some(command) = bars.command(&ask) else {
            return false;
        };
        self.sent(at, command, now);
        true
    }

    /// The hall's facts of the town shown given to the screen (E24 M7 T4d1): the view's and the
    /// session's offer (`Session::offer`); a fact that does not read told (the click then the
    /// notice's: the screen refuses the hall without its facts). Whether they were given or told;
    /// not while the offer's answer has not come (E24 M8 T5a: a server's).
    fn hall(&mut self, at: u32) -> bool {
        let place = self.shown();
        let Some(town) = self.facts.list.get(place).map(|l| l.town) else {
            return true;
        };
        let offer = match self.s.offer(town) {
            Ok(Some(offer)) => offer,
            Ok(None) => return false,
            Err(why) => {
                self.lines
                    .push(format!("at {at} ms: the hall's offer: {why}"));
                None
            }
        };
        let facts = self
            .s
            .view()
            .ok_or_else(|| "the session gives no view".to_owned());
        let facts = facts.and_then(|view| {
            played::hall(
                &view,
                (town, offer.as_ref()),
                self.s.rules(),
                self.fixed.colour,
            )
        });
        match facts {
            Ok(facts) => {
                self.lines.push(format!(
                    "at {at} ms: the hall of town {town}: buildable {:?}, paid {:?}",
                    facts.buildable, facts.payable
                ));
                self.screen.give_hall(facts);
            }
            Err(why) => self.lines.push(format!("at {at} ms: the hall: {why}")),
        }
        true
    }

    /// The fort's facts of the town shown given to the screen (E24 M7 T5d1, design-m7 §7.35): the
    /// view's rows (`played::fort`), each row's creature's DEF's groups decoded (its steps'); a fact
    /// that does not read told (the click then the notice's: the screen refuses the window without
    /// its facts).
    fn fort(&mut self, at: u32) {
        let Some(town) = self.facts.list.get(self.shown()).map(|l| l.town) else {
            return;
        };
        let facts = self
            .s
            .view()
            .ok_or_else(|| "the session gives no view".to_owned())
            .and_then(|view| {
                let sources = (self.s.rules(), self.fixed.battle);
                let screen = (self.facts.screens.iter())
                    .find(|&&(t, _)| t == town)
                    .map(|(_, s)| s);
                played::fort(&view, (town, screen), sources, self.fixed.colour)
            })
            .and_then(|mut facts| {
                facts.frames = (facts.rows.iter())
                    .map(|row| self.kit.groups(&row.creature.def))
                    .collect::<Result<_, _>>()?;
                Ok(facts)
            });
        match facts {
            Ok(facts) => {
                let counts: Vec<Option<i32>> = facts.rows.iter().map(|r| r.count).collect();
                self.lines.push(format!(
                    "at {at} ms: the fort of town {town}: the rows' counts {counts:?}"
                ));
                self.screen.give_window(Window::Fort(facts));
            }
            Err(why) => self.lines.push(format!("at {at} ms: the fort: {why}")),
        }
    }

    /// The guild's facts of the town shown and the book's offer given to the screen (E24 M7 T5d1):
    /// the view's (`played::guild`, the offer to the town's heroes); a fact that does not read
    /// told.
    fn guild(&mut self, at: u32) {
        let Some(listed) = self.facts.list.get(self.shown()) else {
            return;
        };
        let town = listed.town;
        let facts = self
            .s
            .view()
            .ok_or_else(|| "the session gives no view".to_owned())
            .and_then(|view| {
                // Whether an ally's visitor is offered the book, the town's answer (E24 M7 T9).
                let screens = &self.facts.screens[..];
                let heroes = played::heroes(&view, listed, screens);
                let asked = (town, heroes, screens);
                played::guild(&view, asked, self.s.rules(), self.fixed.colour)
            });
        match facts {
            Ok((facts, book)) => {
                self.lines.push(format!(
                    "at {at} ms: the guild of town {town}: spells {:?}, the book's offer {book:?}",
                    facts.spells
                ));
                self.screen.give_window(Window::Guild(facts, book));
            }
            Err(why) => self.lines.push(format!("at {at} ms: the guild: {why}")),
        }
    }

    /// The Blacksmith's facts of the building of original id `building` in the town shown given to
    /// the screen (E24 M7 T6a4, design-m7 §7.40): the view's and the ruleset's
    /// (`played::smith` for the visitor), its machine's standing group's frames decoded; a fact
    /// that does not read told (the click then the notice's).
    fn smith(&mut self, at: u32, building: u8) {
        let Some(listed) = self.facts.list.get(self.shown()) else {
            return;
        };
        let town = listed.town;
        let facts = self
            .s
            .view()
            .ok_or_else(|| "the session gives no view".to_owned())
            .and_then(|view| {
                let [_, visitor] = played::heroes(&view, listed, &[]);
                let sources = (self.s.rules(), self.fixed.battle);
                played::smith(&view, (town, visitor, building), sources, self.fixed.colour)
            })
            .and_then(|mut facts| {
                let groups = self.kit.groups(&facts.machine.def)?;
                facts.frames = groups.get(&2).copied().unwrap_or(1);
                Ok(facts)
            });
        match facts {
            Ok(facts) => {
                self.lines.push(format!(
                    "at {at} ms: the Blacksmith's {building} of town {town}: machine {}, Buy {}",
                    facts.machine.creature, facts.buy
                ));
                self.screen.give_window(Window::Smith(facts));
            }
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the Blacksmith: {why}")),
        }
    }

    /// The war machine of the building of original id `building` bought in the town shown at the
    /// model's `at` and the host's `now` (E24 M7 T6a4: the Blacksmith's Buy):
    /// `TownCommand::BuyWarMachine` of its index in the faction's record through the session (the
    /// engine gives the machine to the visitor and takes its price), the facts after it the view's,
    /// kept until the purchase's box closes (the town's resource bar drawn again then, 0x5D394F); a
    /// refusal told. Whether the engine took it (E24 M7 T8, R3-2: else the screen drops Buy's
    /// click, as [`Self::build`]'s refusal).
    fn buy_machine(&mut self, at: u32, building: u8, now: u64) -> bool {
        let place = self.shown();
        let Some(town) = self.facts.list.get(place).map(|l| l.town) else {
            return false;
        };
        let faction = (self.s.view()).and_then(|view| {
            view.towns
                .iter()
                .find(|t| t.town == town)
                .map(|t| t.faction)
        });
        let Some(index) = faction.and_then(|f| played::build_index(self.s.rules(), f, building))
        else {
            self.lines.push(format!(
                "at {at} ms: the building {building}: not in the town's record"
            ));
            return false;
        };
        let command = GameCommand::Town {
            command: TownCommand::BuyWarMachine {
                town,
                building: index,
            },
        };
        match self.s.manage(now, command.clone()) {
            Ok(None) => self.lines.push(format!("at {at} ms: {command:?} taken")),
            Ok(Some(why)) => {
                self.lines
                    .push(format!("at {at} ms: {command:?} refused: {why}"));
                return false;
            }
            Err(why) => {
                self.lines.push(format!(
                    "at {at} ms: {command:?}: the session's error: {why}"
                ));
                return false;
            }
        }
        let after = self.facts_after(at, place);
        match after {
            Ok(facts) => self.bar_after_box = Some(&self.chain.push(facts).item),
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the facts after it: {why}")),
        }
        true
    }

    /// The Skeleton Transformer's facts given to the screen (E24 M7 T6a4): the ruleset's targets
    /// (`played::transformer`); a fact that does not read told.
    fn transformer(&mut self, at: u32) {
        match played::transformer((self.s.rules(), self.fixed.battle), self.fixed.colour) {
            Ok(facts) => {
                self.lines.push(format!(
                    "at {at} ms: the Transformer: targets {:?}",
                    facts.sale
                ));
                self.screen.give_window(Window::Transformer(facts));
            }
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the Transformer: {why}")),
        }
    }

    /// The Skeleton Transformer's work at its Cancel at the model's `at` and the host's `now` (E24
    /// M7 T6a4, design-m7 §7.40): the engine's commands of its `steps` on the army of `bar`
    /// ([`Bars::transform`]) through the session in order, the first refusal told and the rest
    /// dropped; then the facts after it given from the view as it is (the screen takes them at the
    /// dialog's end).
    fn transform(&mut self, at: u32, (bar, steps): (Bar, &[Step]), now: u64) {
        let place = self.shown();
        let commands = (self.s.view())
            .and_then(|view| Bars::of(&view, self.facts, place))
            .and_then(|bars| bars.transform(bar, steps));
        let Some(commands) = commands else {
            self.lines.push(format!(
                "at {at} ms: the Transformer's work: no army of {bar:?}"
            ));
            return;
        };
        for command in commands {
            match self.s.manage(now, command.clone()) {
                Ok(None) => self.lines.push(format!("at {at} ms: {command:?} taken")),
                Ok(Some(why)) => {
                    self.lines
                        .push(format!("at {at} ms: {command:?} refused: {why}"));
                    break;
                }
                Err(why) => {
                    self.lines.push(format!(
                        "at {at} ms: {command:?}: the session's error: {why}"
                    ));
                    break;
                }
            }
        }
        self.give_after(at, place);
    }

    /// The spell book bought in the town shown at the model's `at` and the host's `now` (E24 M7
    /// T5d1: the offer's Yes): `TownCommand::BuySpellBook` through the session (the engine gives
    /// the book, takes its price and teaches the guild's spells, E09 §12), the facts after it the
    /// view's (the bars' treasury) without a change of the screen's (the guild opens with the facts
    /// it kept); a refusal told, the guild opened all the same (*provisional*: the offer's own test
    /// is the engine's).
    fn buy_book(&mut self, at: u32, now: u64) -> bool {
        let place = self.shown();
        let Some(listed) = self.facts.list.get(place) else {
            return true;
        };
        let town = listed.town;
        let buyer = self.s.view().and_then(|view| {
            let [garrison, visitor] = played::heroes(&view, listed, &[]);
            visitor.or(garrison)
        });
        let known = |s: &dyn Session| {
            let view = s.view()?;
            let hero = view.heroes.iter().find(|h| Some(h.id) == buyer)?;
            hero.details.as_ref().map(|d| d.spells.len())
        };
        let before = known(&*self.s);
        let command = GameCommand::Town {
            command: TownCommand::BuySpellBook { town },
        };
        match self.s.manage(now, command.clone()) {
            Ok(None) => self.lines.push(format!(
                "at {at} ms: {command:?} taken: hero {buyer:?}'s spells {before:?} then {:?}",
                known(&*self.s)
            )),
            Ok(Some(why)) => {
                self.lines
                    .push(format!("at {at} ms: {command:?} refused: {why}"));
                return true;
            }
            Err(why) => {
                self.lines.push(format!(
                    "at {at} ms: {command:?}: the session's error: {why}"
                ));
                return true;
            }
        }
        let after = self.facts_after(at, place);
        match after {
            Ok(facts) => {
                let link = self.chain.push(facts);
                self.facts = &link.item;
            }
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the facts after it: {why}")),
        }
        true
    }

    /// The build of the original id `building` in the town shown, at the model's `at` and the
    /// host's `now` (E24 M7 T4d1): `TownCommand::Build` through the session, the facts after it
    /// given from the view (the panel's picture and the list as the load drew them); whether the
    /// screen plays the click (not after a refusal, which the report tells).
    fn build(&mut self, at: u32, building: u8, now: u64) -> bool {
        let place = self.shown();
        let Some(town) = self.facts.list.get(place).map(|l| l.town) else {
            return false;
        };
        let view = self.s.view();
        let faction = view
            .as_ref()
            .and_then(|v| v.towns.iter().find(|t| t.town == town))
            .map(|t| t.faction);
        let Some(index) = faction.and_then(|f| played::build_index(self.s.rules(), f, building))
        else {
            self.lines.push(format!(
                "at {at} ms: no building {building} in town {town}'s record"
            ));
            return false;
        };
        let command = GameCommand::Town {
            command: TownCommand::Build {
                town,
                building: index,
            },
        };
        match self.s.manage(now, command.clone()) {
            Ok(None) => self.lines.push(format!("at {at} ms: {command:?} taken")),
            Ok(Some(why)) => {
                self.lines
                    .push(format!("at {at} ms: {command:?} refused: {why}"));
                return false;
            }
            Err(why) => {
                self.lines.push(format!(
                    "at {at} ms: {command:?}: the session's error: {why}"
                ));
                return false;
            }
        }
        // The build's visit (E24 M7 T7c2, design-m7 §7.60): the heroes in the town visit the
        // building built (`town_build_effects` 0x5BF1B1 to 0x5BF1F6), its boxes and level-ups
        // from the build's events, the garrison hero's then the visitor's; a build moves none.
        let events = self.s.last_events();
        let visited = (view.as_ref()).map_or_else(VisitedTown::default, |before| {
            VisitedTown::of(before, town, &levels::here(self.s))
        });
        let view = self.s.view();
        let heroes = (view.as_ref())
            .and_then(|view| Bars::of(view, self.facts, place))
            .map_or([None, None], |bars| bars.heroes);
        let lent = levels::lent(&*self.s, heroes);
        let visiting = levels::visiting(
            &events,
            (heroes, visited, &lent),
            (view.as_ref(), self.s.rules()),
            self.kit.texts,
        );
        if !visiting.boxes.is_empty() {
            self.lines.push(format!(
                "at {at} ms: the build's visit's boxes: {:?}",
                visiting.boxes
            ));
        }
        if !visiting.levels.is_empty() {
            let ups: Vec<_> = (visiting.levels.iter())
                .map(|l| (l.hero, l.leveled.up.level))
                .collect();
            self.lines.push(format!(
                "at {at} ms: the build's visit's level-ups (hero, level): {ups:?}"
            ));
        }
        // `town_screen_refresh` leaves the picture as the load drew it, the list's slot the day's
        // mark (E24 M7 T4c2).
        let after = self.facts_after(at, place);
        match after {
            Ok(facts) => {
                let link = self.chain.push(facts);
                self.facts = &link.item;
                match self.facts.town(&mut self.kit, place) {
                    Ok(town) => self.screen.give(town),
                    Err(why) => self.lines.push(format!("at {at} ms: {why}")),
                }
            }
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the facts after it: {why}")),
        }
        // Its steps run by the model's build show before its dissolve (`Screen::build_visit`, the
        // replay's since T7c1), the level-ups laid out as its steps come (`level_open`).
        self.levels.extend(visiting.levels);
        self.screen.build_visit(visiting.steps);
        true
    }

    /// `input` at the model's `at` given to the window over the screen (E24 M7 T3b): its command
    /// sent through the session and the facts after it given, then its close told.
    fn over_input(&mut self, at: u32, input: Input, now: u64) {
        let Some(over) = self.over.as_mut() else {
            return;
        };
        let look = (self.fixed.colour, self.fixed.bugs);
        let given = (&mut self.memory, &self.kit);
        let driven =
            drive(over, &mut self.screen, given, look, (at, input)).unwrap_or_else(|why| {
                self.lines.push(format!("at {at} ms: {why}"));
                Driven::Shows
            });
        let took = match driven {
            Driven::Shows => return,
            Driven::Closed => false,
            // The Shipyard's Build (E24 M7 T6e1): the ship's show when the engine took it.
            Driven::Command(
                command @ GameCommand::Town {
                    command: TownCommand::BuildBoat { .. },
                },
            ) => self.boat(at, command, now),
            // The Castle Gate's OK (E24 M7 T6e4): the jump when the engine took it.
            Driven::Command(
                command @ GameCommand::Town {
                    command: TownCommand::CastleGate { target, .. },
                },
            ) => self.jump(at, command, target, now),
            Driven::Command(command) => {
                self.sent(at, command, now);
                true
            }
        };
        // A disabled Upgrade (on another player's turn its Dismiss too) left on the screen at the
        // close until the town's next frame step (E24 M7 T6d4, the replay's), none where the close
        // runs one.
        let left = (self.over.take())
            .map(|o| remnant(&o, &self.kit.layout.player_palette))
            .unwrap_or_default();
        self.creature = None;
        let deadline = self.screen.deadline();
        if let Err(why) = self.screen.window_closed(at, took) {
            self.lines.push(why.to_string());
        }
        self.remains =
            (!left.is_empty() && self.screen.deadline() == deadline).then_some((left, deadline));
    }

    /// `command` at the model's `at` sent through the session at the host's `now` (a refusal
    /// told), the facts after it given to the screen from the session's view as it is (a
    /// refusal's too: the screen takes them); since E24 M7 T3b2b a heroes' move the engine refuses
    /// its box ([`refusal`], T3b1's: the original's), the facts kept.
    fn sent(&mut self, at: u32, command: GameCommand, now: u64) {
        let place = self.shown();
        let placing = self.placing(&command);
        match self.s.manage(now, command.clone()) {
            Ok(None) => {
                self.lines.push(format!("at {at} ms: {command:?} taken"));
                self.placed.extend(placing);
            }
            Ok(Some(why)) => {
                self.lines
                    .push(format!("at {at} ms: {command:?} refused: {why}"));
                let text = self
                    .s
                    .view()
                    .and_then(|view| refusal(&why, &view, self.fixed.texts));
                if let Some(text) = text {
                    self.screen.refuse(text);
                    return;
                }
            }
            Err(why) => self.lines.push(format!(
                "at {at} ms: {command:?}: the session's error: {why}"
            )),
        }
        // The facts after it, the engine's view as it is (a refusal's too: the screen takes them).
        self.give_after(at, place);
    }

    /// The town screen's facts of `town` asked of the session at the model's `at` (E24 M7's T90
    /// read-in, design-m7 §7.56; `GameQuery::TownScreen`): the answers the facts hold with its
    /// answer in place once it came (a hot seat's at once; none to give: its entry dropped; one
    /// that changed told), none while it has not come (a server's: asked again at each pass,
    /// [`Self::poll_screen`]) or when the session fails (told).
    fn ask_screen(&mut self, at: u32, town: u16) -> Option<Vec<(u16, TownScreen)>> {
        match self.s.town_screen(town) {
            Ok(Some(answer)) => {
                self.awaited = self.awaited.filter(|&t| t != town);
                let before = (self.facts.screens.iter()).find(|&&(t, _)| t == town);
                if before.map(|(_, s)| s) != answer.as_ref() {
                    self.lines.push(match &answer {
                        Some(a) => format!(
                            "at {at} ms: town {town}'s screen: ship {}, growth {:?}",
                            a.ship, a.growth
                        ),
                        None => format!("at {at} ms: town {town}'s screen: none"),
                    });
                }
                let mut screens = self.facts.screens.clone();
                screens.retain(|&(t, _)| t != town);
                screens.extend(answer.map(|answer| (town, answer)));
                Some(screens)
            }
            Ok(None) => {
                self.awaited = Some(town);
                None
            }
            Err(why) => {
                self.lines
                    .push(format!("at {at} ms: the town screen's facts: {why}"));
                None
            }
        }
    }

    /// Whether the viewer's towns are not those the screen opened with (E24 M8 T9, R4-2: one lost
    /// to another player under a waiting screen): its places name others then. An ally's town it
    /// opened with lost to another team too (MCL-Q195): the view tells nothing more of it.
    fn list_moved(&self) -> bool {
        let (own, outside) = self.facts.list.split_at(self.facts.listed);
        let same = |now: Vec<u16>| own.iter().map(|l| l.town).eq(now);
        !self.s.towns().is_none_or(same) || !outside.iter().all(|l| self.s.tells(l.town))
    }

    /// The facts of the town at `place` from the session's view as it is with the town screen's
    /// answers `screens` (E24 M7 T3b's, since the T90 read-in with the answers).
    ///
    /// # Errors
    /// No view; the viewer's towns moved since ([`Self::list_moved`]: the screen ends at its next
    /// pass); facts that do not lay out.
    fn facts_with(&self, place: usize, screens: &[(u16, TownScreen)]) -> Result<Facts, String> {
        if self.list_moved() {
            return Err(LIST_MOVED.to_owned());
        }
        let view = (self.s.view()).ok_or_else(|| "the session gives no view".to_owned())?;
        let sources = self.fixed.sources(self.s.rules(), screens);
        Facts::of(
            &view,
            self.facts.reopened(place),
            &sources,
            self.fixed.colour,
        )
    }

    /// The facts of the town at `place` now, at the model's `at` (E24 M7's T90 read-in, design-m7
    /// §7.56: after each command the screen sends and at a switch): its screen's facts asked
    /// again first ([`Self::ask_screen`]; a server's not come yet: the last answer kept meanwhile),
    /// then [`Self::facts_with`].
    fn facts_now(&mut self, at: u32, place: usize) -> Result<Facts, String> {
        let town = self.facts.list.get(place).map(|l| l.town);
        let asked = town.and_then(|town| self.ask_screen(at, town));
        let screens = asked.unwrap_or_else(|| self.facts.screens.clone());
        self.facts_with(place, &screens)
    }

    /// The facts of the town at `place` after a change at the model's `at` ([`Self::facts_now`]):
    /// the panel's picture and the list as the load drew them (`TownShown::keep_panel`: a build's
    /// `town_screen_refresh` leaves them, E24 M7 T4c2, and nothing after it draws them again,
    /// `town_garrison_click`'s end redrawing the bars alone, §7.22), until the next load, a
    /// switch's (E24 M7 T8, R3-5; read, `town_screen_load` 0x5C69FA the item's one writer: T9,
    /// design-m7 §7.97).
    fn facts_after(&mut self, at: u32, place: usize) -> Result<Facts, String> {
        let mut facts = self.facts_now(at, place)?;
        if let (Some(now), Some(before)) = (facts.towns.get_mut(place), self.facts.towns.get(place))
        {
            now.keep_panel(before);
        }
        Ok(facts)
    }

    /// Whether facts read now would show before their time ([`Self::poll_screen`]). Also while a
    /// boat's price or a hire's panel waits for its show (T6E-6: 0x5D37C9, the price taken once
    /// `town_screen_show_build` returned), and under the University, the market's window (E24 M7
    /// T6e3) or a hero's screen, whose changes reach the screen at their close alone.
    fn holds_facts(&self) -> bool {
        let shows = self.after_show.is_some() || self.after_hire.is_some();
        let windows = self.university.is_some() || self.market.is_some() || self.hero.is_some();
        let waits = shows || windows || self.jump_pending();
        self.screen.switching() || self.bar_after_box.is_some() || waits
    }

    /// The awaited town screen's facts asked again at the model's `at` (E24 M7's T90 read-in,
    /// design-m7 §7.56, *provisional*: a server's answer come after the load or a command): once
    /// it came and changed, the facts from the view with it (the panel's picture and list as the
    /// load drew them, `TownShown::keep_panel`), the town shown renewed with them when it is the
    /// answer's ([`Screen::renew`]: the ship's piece drawn from the next frame step). Not during a
    /// switch (its load gives the new town) nor while a purchase's facts wait for its box's close,
    /// the ship's show, the hire's dissolve or a Castle Gate's jump (they would replace the
    /// renewed ones, or these show before them): asked again after them.
    fn poll_screen(&mut self, at: u32) {
        if self.holds_facts() {
            return;
        }
        if core::mem::take(&mut self.gifted) {
            let place = self.shown();
            match self.facts_after(at, place) {
                Ok(facts) => self.renewed(at, place, facts),
                Err(why) => (self.lines).push(format!("at {at} ms: the facts after it: {why}")),
            }
        }
        let Some(town) = self.awaited else {
            return;
        };
        let Some(screens) = self.ask_screen(at, town) else {
            return;
        };
        let of = |screens: &[(u16, TownScreen)]| {
            (screens.iter().find(|&&(t, _)| t == town)).map(|(_, s)| s.clone())
        };
        if of(&screens) == of(&self.facts.screens) {
            return;
        }
        let place = self.shown();
        match self.facts_with(place, &screens) {
            Ok(mut facts) => {
                if let (Some(now), Some(before)) =
                    (facts.towns.get_mut(place), self.facts.towns.get(place))
                {
                    now.keep_panel(before);
                }
                if facts.list.get(place).is_some_and(|l| l.town == town) {
                    self.renewed(at, place, facts);
                } else {
                    self.facts = &self.chain.push(facts).item;
                }
            }
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the facts with them: {why}")),
        }
    }

    /// `facts` of the town at `place`, the one shown, its facts from the model's `at` on, the
    /// screen drawn again.
    fn renewed(&mut self, at: u32, place: usize, facts: Facts) {
        self.facts = &self.chain.push(facts).item;
        match self.facts.town(&mut self.kit, place) {
            Ok(shown) => self.screen.renew(shown),
            Err(why) => self.lines.push(format!("at {at} ms: {why}")),
        }
        self.drawn = None;
    }

    /// A switch to the town at `place` at the model's `at` and the host's `now` (E24 M7's T90
    /// read-in, design-m7 §7.56; MCL-Q304, E09 decision 328): `TownCommand::Switch` for its town
    /// through the session (with a visitor there the visitor, then the garrison hero, learn the
    /// guild's spells; no visit), never on another player's turn (no command there: the screen's
    /// `waiting`), a refusal told; then the facts given from the view with its screen's facts
    /// asked ([`Self::facts_now`]: the original's `town_ship_update` at the switch's load).
    fn switched(&mut self, at: u32, place: usize, now: u64) {
        let Some(town) = self.facts.list.get(place).map(|l| l.town) else {
            return;
        };
        if !self.fixed.waiting {
            let command = TownCommand::Switch { town };
            match self.s.town(now, command) {
                Ok(None) => self.lines.push(format!("at {at} ms: {command:?} taken")),
                Ok(Some(why)) => self
                    .lines
                    .push(format!("at {at} ms: {command:?} refused: {why}")),
                Err(why) => self.lines.push(format!(
                    "at {at} ms: {command:?}: the session's error: {why}"
                )),
            }
        }
        match self.facts_now(at, place) {
            Ok(facts) => self.facts = &self.chain.push(facts).item,
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the facts at the switch: {why}")),
        }
    }

    /// The facts of the town at `place` after a change at the model's `at` given to the screen
    /// from the session's view as it is (both resource bars' treasury with them); whether they
    /// were (else told).
    fn give_after(&mut self, at: u32, place: usize) -> bool {
        match self.facts_after(at, place) {
            Ok(facts) => {
                let link = self.chain.push(facts);
                self.facts = &link.item;
                match self.facts.town(&mut self.kit, place) {
                    Ok(town) => {
                        self.screen.give(town);
                        return true;
                    }
                    Err(why) => self.lines.push(format!("at {at} ms: {why}")),
                }
            }
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the facts after it: {why}")),
        }
        false
    }

    /// The music track its loads asked for last (E24 M7 T8b: the faction's of the town shown
    /// last), for the close: it plays on over the map (`h3_map_view::reach::Closing::music`).
    pub fn track(&self) -> Option<&str> {
        self.track.as_deref()
    }

    /// The heroes the screen put on the map, by their ids, for the close
    /// (`h3_map_view::engine::town_after`'s `placed`; E24 M7 T8c, design-m7 §7.64): each taken
    /// `Leave`'s or `Swap`'s garrison hero (`hero_place` 0x4D7900, facing right), one that went
    /// in again later too.
    pub fn placed(&self) -> &[u16] {
        &self.placed
    }

    /// The hero `command` puts on the map when it is taken: a `Leave`'s or a `Swap`'s, the
    /// town's garrison hero in the session's view before it.
    fn placing(&self, command: &GameCommand) -> Option<u16> {
        let GameCommand::Town {
            command:
                TownCommand::Heroes {
                    town,
                    change: TownHeroChange::Leave {} | TownHeroChange::Swap {},
                },
        } = command
        else {
            return None;
        };
        let view = self.s.view()?;
        let held = view.adventure.garrison_heroes.iter();
        held.filter(|h| h.town == *town).map(|h| h.id).next()
    }

    /// The tile of the visitor of the town shown last (the newest facts'), for the close's
    /// selection; without one the hero's a Castle Gate sent last (E24 M7 T6e4: `hero_relocate`
    /// selected it).
    pub fn visitor(&self) -> Option<[i32; 3]> {
        (self.facts.visitor(self.shown())).or_else(|| self.jumped_at())
    }

    /// Whether that selection is a Castle Gate's alone (E24 M7 T9, design-m7 §7.98:
    /// `TownAfter::unshown`): no visitor in the town shown last.
    pub fn sent_alone(&self) -> bool {
        self.facts.visitor(self.shown()).is_none() && self.jumped_at().is_some()
    }

    /// The place of the town the panel shows (E24 M7 T6e4: after a Castle Gate's jump not the
    /// list's own, whose frame stays on the town left).
    fn shown(&self) -> usize {
        self.screen.shown_place().unwrap_or(self.facts.place)
    }

    /// The screen opened over one already black (E24 L10: the Kingdom Overview's town picture,
    /// `town_screen_load`'s fade out of the black its close left).
    pub(crate) const fn over_black(mut self) -> Self {
        self.black = true;
        self
    }

    /// The fade the host's frame takes at the model's `t`: the map's at the opening, the town's at
    /// the closing; none else.
    /// The screen as it shows now, composed (the last composed kept for the closing's fade): the
    /// hall over it (E24 M7 T4d1), the fort's window or the guild (T5d1), else the town screen,
    /// with the window over it (the creature or split dialog, or a hire: E24 M7 T5d2).
    ///
    /// # Errors
    /// A part does not load.
    fn compose_shown(&mut self) -> Result<Pixels, String> {
        let shown = &self.facts.towns[self.shown()];
        let towns = &self.facts.towns;
        let quick = |place: usize| towns.get(place).map(|t| t.quick.clone());
        let mut kept = self.last.take();
        // A closed creature dialog's remnant gone at the town's frame step (E24 M7 T6d4).
        let deadline = self.screen.deadline();
        if self.remains.as_ref().is_some_and(|(_, d)| *d != deadline) {
            self.remains = None;
        }
        let layout = self.kit.layout;
        let window = match (&self.over, self.hire.as_mut(), &self.level_up) {
            (Some(over), ..) => over.draws(&layout.player_palette),
            (None, Some(hire), _) => hire.draws(),
            // The Magic University's (E24 M7 T6e1).
            (None, None, _) if self.university.is_some() => (self.university.as_mut())
                .map(University::draws)
                .unwrap_or_default(),
            // The visit's level-up (E24 M7 T6d4 part b).
            (None, None, Some((_, shown))) => {
                shown.draws(&layout.player_palette, &layout.message.font_palette)
            }
            // The Castle Gate's list until the new town's load (E24 M7 T6e4).
            (None, None, None) if self.jumped.waits() => self.jumped.left(),
            (None, None, None) => (self.remains.as_ref())
                .map(|(draws, _)| draws.clone())
                .unwrap_or_default(),
        };
        let kingdom = &self.facts.kingdom;
        // A hire's price at once (T6E-7: `town_screen_refresh` 0x5D8301 before the dissolve,
        // recorded `tavern-hire` at 1 700), the panel from the dissolve's first step.
        let bar = (self.after_hire).map_or(&self.facts.bar, |(after, _)| &after.bar);
        let pixels = match self
            .kit
            .compose_hall(&self.screen, (shown, kingdom), &mut kept)?
        {
            Some(pixels) => pixels,
            None => {
                match self
                    .kit
                    .compose_window(&self.screen, (shown, kingdom, &window), &mut kept)?
                {
                    Some(pixels) => pixels,
                    None => self.kit.compose(
                        &self.screen,
                        (shown, &quick),
                        (bar, &window),
                        &mut kept,
                    )?,
                }
            }
        };
        self.last = kept;
        Ok(pixels)
    }

    /// The model's millisecond the screen shows: its own, past its end the host's passes' (E24 M7
    /// T8b, K2: the closing's fade out by them).
    fn shown_ms(&self) -> u32 {
        self.screen.now().max(self.passed)
    }

    fn fade(&self, t: u32) -> Option<u8> {
        if let Some(end) = self.end {
            return Some(match t.saturating_sub(end) {
                s if s < CLOSE_HALF => 0,
                s if s < CLOSE_QUARTER => 1,
                _ => 2,
            });
        }
        (t < sequence::LOAD).then_some(match t {
            t if t < MAP_HALF => 0,
            t if t < MAP_QUARTER => 1,
            _ => 2,
        })
    }

    /// The model's input of the window's event.
    fn input_of(&mut self, event: Event) -> Option<Input> {
        let boxed = self.screen.popup.as_ref().is_some_and(|p| !p.held);
        if let Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. } = event {
            self.mouse = [x, y];
        }
        // A box the right button holds is gone at the left button's press, which does nothing else
        // (`popup_run_held` 0x602A40; E24 M6 T9, design-m6 §6.59).
        if matches!(event, Event::Click { down: true, .. }) && self.holds_box() {
            return Some(Input::RightRelease(self.mouse));
        }
        // A window over the screen takes the button's press and release as they come (E24 M7 T3b:
        // the split dialog's bar is dragged; its edits' typing: [`Self::split_typed`]).
        let child = self.over.is_some() || self.level_up.is_some();
        match event {
            Event::Pointer(Some((x, y))) => Some(Input::Pointer([x, y])),
            Event::Click { down, at: (x, y) } if child => Some(if down {
                Input::Press([x, y])
            } else {
                Input::Release([x, y])
            }),
            // The left button as it comes (E24 M7 T9, design-m7 §7.89): the model's buttons down
            // under it, up as it leaves them, a click at a release over one; anything else at the
            // press (a building of the view, a bar's slot, a hall's), a box's OK, Yes and No alone
            // over it.
            Event::Click { down, at: (x, y) } => Some(if down {
                Input::Press([x, y])
            } else {
                Input::Release([x, y])
            }),
            // A box's picture's text held over it (E24 L12), whichever window lies under the box.
            Event::Key(SdlKey::RightButton) if !child && self.screen.helps(self.mouse) => {
                Some(Input::RightPress(self.mouse))
            }
            Event::KeyUp(SdlKey::RightButton) if !child && self.screen.described().is_some() => {
                Some(Input::RightRelease(self.mouse))
            }
            // Under a button the mouse holds its own loop: the right press dropped, its release
            // the button's.
            Event::Key(SdlKey::RightButton) if self.screen.held.is_some() => None,
            Event::KeyUp(SdlKey::RightButton) if self.screen.held.is_some() => {
                Some(Input::RightRelease(self.mouse))
            }
            // The right button over the fort's window or the guild (E24 M7 T5d2: a fort's row's
            // press opens its hire as a left one, `fort-right`; a spell's held box), its release;
            // the town screen's own right presses (its held boxes) not taken in play.
            Event::Key(SdlKey::RightButton) if self.screen.window_open().is_some() && !boxed => {
                Some(Input::RightPress(self.mouse))
            }
            Event::KeyUp(SdlKey::RightButton) if self.screen.window_open().is_some() => {
                Some(Input::RightRelease(self.mouse))
            }
            // The right button over the hall (E24 M7 T8, R2-2): a slot's building's dialog held as
            // a popup until its release.
            Event::Key(SdlKey::RightButton) if self.screen.hall_open().is_some() => {
                Some(Input::RightPress(self.mouse))
            }
            Event::KeyUp(SdlKey::RightButton) if self.screen.hall_open().is_some() => {
                Some(Input::RightRelease(self.mouse))
            }
            // A right press on the bars (E24 M7 T6d4, design-m7 §7.54; `town_screen_bars_right`
            // 0x5D4060): a portrait's frame with its hero holds the hero's quick view, a slot with
            // a stack its creature dialog with the town; since E24 M7 T8 (R4-4) the town screen's
            // own held boxes too (`Screen::right_own`: a building's description box or dwelling's
            // popup, the icons', the list's, the resource bar's, a cell's growth box). Its release
            // closes what it holds.
            Event::Key(SdlKey::RightButton) if self.over.is_none() && self.level_up.is_none() => {
                let input = Input::RightPress(self.mouse);
                (matches!(self.screen.ask(input), Some(Ask::Quick(_) | Ask::Held(_)))
                    || self.screen.right_own(self.mouse))
                .then_some(input)
            }
            // Over the running creature dialog its item's description held (E24 M7, the inbox's
            // T6h read-in, design-m7 §7.87), over a level-up its offer's (E24 L3), nothing over
            // another window.
            Event::Key(SdlKey::RightButton) => Some(Input::RightPress(self.mouse)),
            Event::KeyUp(SdlKey::RightButton)
                if self.over.is_some()
                    || self.level_up.is_some()
                    || self.screen.popup.as_ref().is_some_and(|p| p.held) =>
            {
                Some(Input::RightRelease(self.mouse))
            }
            Event::Key(key) => key_of(key).map(Input::KeyDown),
            Event::KeyUp(key) => key_of(key).map(Input::KeyUp),
            _ => None,
        }
    }

    /// Whether the right button holds a box over the screen: its own, the hall's popup, a bar's
    /// creature dialog or quick view (as `town_screen::Kit::cursor` hides the mouse).
    fn holds_box(&self) -> bool {
        let screen = &self.screen;
        screen.described().is_some()
            || screen.popup.as_ref().is_some_and(|p| p.held)
            || screen.hall_held()
            || matches!(
                screen.window(),
                Some(sequence::Window::Held | sequence::Window::Quick)
            )
    }

    /// The panel's town picture of the town shown and its list slot's, as its newest facts hold
    /// them (a test's).
    #[cfg(test)]
    pub(crate) fn panel_pictures(&self) -> (u32, Option<u32>) {
        let panel = self.facts.towns[self.shown()].panel.facts();
        let slot = (panel.list.place).and_then(|p| panel.list.frames.get(p).copied());
        (panel.picture, slot)
    }

    /// The model of the screen (a test's: E24 M7 T8, R3-6).
    #[cfg(test)]
    pub(crate) const fn screen(&self) -> &Screen<'f> {
        &self.screen
    }

    /// Whether a window of [`Over`] shows (a test's: E24 M7 T6e4).
    #[cfg(test)]
    pub(crate) const fn over_shown(&self) -> bool {
        self.over.is_some()
    }

    /// Whether facts after a purchase wait for its box's close (a test's: E24 M7 T8, R3-6).
    #[cfg(test)]
    pub(crate) const fn after_box(&self) -> bool {
        self.bar_after_box.is_some()
    }

    /// The buttons of the box over the screen given to the model where it asks them (E24 M7 T9:
    /// `Screen::give_box`), laid out over the facts of the town shown; one that does not lay out
    /// told, its keys left.
    fn box_laid(&mut self) {
        if !self.screen.box_asked() {
            return;
        }
        let shown = &self.facts.towns[self.shown()];
        let (buttons, picture) = match self.kit.popup_buttons(&self.screen, shown) {
            Ok(laid) => laid,
            Err(why) => {
                self.lines.push(format!("the box's buttons: {why}"));
                (Vec::new(), None)
            }
        };
        self.screen.give_box(buttons);
        if let Some(frame) = picture {
            self.screen.give_help(frame);
        }
    }

    /// The buttons of the box over the screen (a test's: E24 M7 T9), its place given first.
    #[cfg(test)]
    pub(crate) fn box_buttons(&mut self) -> Vec<sequence::BoxButton> {
        self.box_laid();
        let shown = &self.facts.towns[self.shown()];
        self.kit
            .popup_buttons(&self.screen, shown)
            .map(|(buttons, _)| buttons)
            .unwrap_or_default()
    }

    /// The draws a closed creature dialog left on the screen, their count (a test's).
    #[cfg(test)]
    pub(crate) fn remains(&self) -> usize {
        self.remains.as_ref().map_or(0, |(draws, _)| draws.len())
    }

    /// The window's `input` at the host's `now` (the module's documentation): the hire's or the
    /// portrait's hero screen's while one shows, else the model's as [`Self::input_of`] gives it.
    fn given(&mut self, input: &Given, now: u64) {
        let t = self.ms(now);
        self.passed = self.passed.max(t);
        // The mouse, whichever window takes the input (T6E-5: a right press after a window's
        // close is where the mouse is then, 0x5D3489: `RightPress` takes the point kept here).
        if let Given::Event(Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. }, _) =
            *input
        {
            self.mouse = [x, y];
        }
        // A hire over the screen takes every input (E24 M7 T5d2), typed digits too.
        if self.hire.is_some() && self.end.is_none() {
            self.hire_input(t, input, now);
            return;
        }
        // So does a portrait's hero screen (E24 M7 T6d4), and the Magic University's (T6e1).
        if self.hero.is_some() && self.end.is_none() {
            self.hero_input(t, input, now);
            return;
        }
        if self.university.is_some() && self.end.is_none() {
            self.university_input(t, input, now);
            return;
        }
        // And the tavern dialog (E24 M7 T6e2).
        if self.tavern.is_some() && self.end.is_none() {
            self.tavern_input(t, Some(input), now);
            return;
        }
        // And the market's window (E24 M7 T6e3).
        if self.market.is_some() && self.end.is_none() {
            self.market_input(t, input, now);
            return;
        }
        if self.end.is_none() && self.split_typed(t, *input, now) {
            return;
        }
        let Given::Event(event, _) = *input else {
            return;
        };
        // The load's inputs flushed, the closing's dropped (§7.9).
        if t < sequence::SHOWN || self.end.is_some() {
            if let Event::Pointer(Some((x, y))) = event {
                self.play(t.max(1), Some(Input::Pointer([x, y])), now);
            }
            return;
        }
        // During a switch or a build's show the cursor alone, every message after its end (E24 M7
        // T9), in order.
        if self.screen.holds() || !self.queued.is_empty() {
            self.play(t, None, now);
            self.screen.mouse_now(self.mouse);
            self.queued.push_back((event, self.mouse));
            self.unqueue(t, now);
            return;
        }
        self.event(event, t, now);
    }

    /// `input` typed at the model's `t` into the split dialog over the screen (E24 M7 T9, design-m7
    /// §7.103: `split_dialog` 0x449E90's edits, as over M6's dialogs): a character or Backspace.
    /// Whether it was the dialog's.
    fn split_typed(&mut self, t: u32, input: Given, now: u64) -> bool {
        let Some(Over::Child(child)) = self.over.as_mut() else {
            return false;
        };
        let Child::Split(open) = child.as_mut() else {
            return false;
        };
        let answer = match input {
            Given::Typed(c) => open.dialog.typed(c),
            Given::Event(Event::Key(SdlKey::BackSpace), _) => {
                open.dialog.key(Scan::plain(BACKSPACE), "BackSpace")
            }
            _ => return false,
        };
        self.play(t, None, now);
        if answer != SplitAnswer::Nothing {
            self.screen.window_changed(self.screen.now());
        }
        true
    }

    /// The window's `event` at the model's `t`, the box over the screen laid out first.
    fn event(&mut self, event: Event, t: u32, now: u64) {
        self.box_laid();
        if let Some(given) = self.input_of(event) {
            self.play(t, Some(given), now);
        }
    }

    /// What waited for the end of a switch or a show ([`Self::queued`]) given to the screen at `t`
    /// once it ended, up to the next one; a dialog that started since drops the rest
    /// (`modal_loop`'s `input_flush` 0x6025E0), as the screen's end does.
    fn unqueue(&mut self, t: u32, now: u64) {
        while !self.queued.is_empty() && !self.screen.holds() {
            if self.end.is_some() || self.screen.covered() {
                self.queued.clear();
                return;
            }
            match self.queued.pop_front() {
                // A move takes no millisecond of its own: many wait.
                Some((Event::Pointer(_), mouse)) => {
                    if let Err(why) = self.screen.late(Input::Pointer(mouse)) {
                        self.lines.push(why.to_string());
                    }
                }
                Some((event, mouse)) => {
                    let at = core::mem::replace(&mut self.mouse, mouse);
                    self.event(event, t, now);
                    self.mouse = at;
                    self.screen.mouse_now(at);
                }
                None => {}
            }
        }
    }

    /// The press samples the input just given started, taken from the models while what showed
    /// them still shows (E24 M7 T8b: a window closed by a later input keeps its press's): the
    /// screen's (`Screen::sounds`), the window's over it, the level-up's, the hire's, the
    /// portrait's hero screen's.
    fn hear(&mut self) {
        // The list's quick view colours the picture a map garrison's popup shows (E24 L3).
        if let Some(sequence::Shows::Quick(place)) = self.screen.popup.as_ref().map(|p| &p.shows)
            && let Some(town) = self.facts.towns.get(*place)
        {
            self.s.keep_quick_colours(town.quick.owner);
        }
        self.heard.extend(self.screen.sounds());
        if let Some(over) = &mut self.over {
            self.heard.extend(over.sounds());
        }
        if let Some((_, shown)) = &mut self.level_up {
            self.heard.extend(shown.sounds());
        }
        if let Some(hire) = &mut self.hire {
            self.heard.extend(hire.sounds());
        }
        if let Some(university) = &mut self.university {
            self.heard.extend(university.sounds());
        }
        if let Some(tavern) = &mut self.tavern {
            self.heard.extend(tavern.sounds());
        }
        if let Some(market) = &mut self.market {
            self.heard.extend(market.sounds());
        }
        if let Some(hero) = &mut self.hero {
            self.heard.extend(hero.sounds());
        }
    }

    /// The report's lines since they were last taken.
    pub fn take_lines(&mut self) -> Vec<String> {
        core::mem::take(&mut self.lines)
    }
}

/// The town screen's key of the window's `key`.
fn key_of(key: SdlKey) -> Option<Key> {
    match key {
        SdlKey::Up => Some(Key::Up),
        SdlKey::Down => Some(Key::Down),
        SdlKey::Space => Some(Key::Space),
        SdlKey::Return => Some(Key::Return),
        SdlKey::Escape => Some(Key::Escape),
        _ => None,
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    /// Not under its fades nor a town's switch: the original's load reads no network.
    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling> {
        let fades = self.end.is_some() || self.shown_ms() < sequence::SHOWN;
        if fades || self.screen.switching() {
            return None;
        }
        crate::leaving::over(&mut *self.s, painter)
    }

    fn taken(&mut self) {
        self.gifted = true;
    }

    /// Nothing once it ends (its fade out).
    fn shut(&mut self, why: &str, now: u64) {
        if self.end.is_none() {
            self.cancel(self.ms(now), why);
        }
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Given, now: u64) {
        self.given(input, now);
        self.hear();
    }

    /// Its show's wait for its sample ends with the focus (E24 M6 T9, `Screen::focus`).
    fn focus(&mut self, on: bool, now: u64) {
        let t = self.ms(now);
        self.screen.focus(t, on);
    }

    fn tick(&mut self, now: u64) {
        let t = self.ms(now);
        self.passed = self.passed.max(t);
        // A town screen's facts come late (E24 M7's T90 read-in: a server's).
        if self.end.is_none() {
            self.poll_screen(t);
        }
        self.play(t, None, now);
        self.unqueue(t, now);
        // The tavern dialog's pass (E24 M7 T6e2): its rumour and guild asked again, its clip's
        // frame followed.
        if self.end.is_none() && self.tavern.is_some() {
            self.tavern_input(t, None, now);
        }
        // A portrait's hero screen's pass (E24 M7 T6d4): its spell book's facts asked again, its
        // creature dialog's creature stepped.
        if self.end.is_none()
            && let Some(hero) = self.hero.as_mut()
        {
            hero.tick(&mut *self.s, now);
            let (lines, closed) = (hero.report(), hero.closed());
            let at = self.screen.now();
            self.lines
                .extend(lines.into_iter().map(|l| format!("at {at} ms: {l}")));
            if closed {
                self.hero_closed(at);
                self.read();
            }
        }
        // A town of the viewer's lost since (E24 M8 T9, R4-2): the screen holds its opening's
        // places.
        if self.end.is_none() && self.list_moved() {
            self.cancel(t, LIST_MOVED);
        }
        if self.end.is_some_and(|end| t >= end + CLOSE_END) {
            self.closed = true;
        }
    }

    fn changed(&self) -> bool {
        let t = self.shown_ms();
        let change = self.screen.changes().last().copied().unwrap_or(0);
        let fade = self.fade(t).unwrap_or(0);
        self.drawn
            .is_none_or(|(at, f)| change > at || f != fade || self.end.is_some_and(|e| at < e))
            || self.hire.as_ref().is_some_and(Recruit::changed)
            || self.university.as_ref().is_some_and(University::changed)
            || self.tavern.as_ref().is_some_and(Tavern::changed)
            || self.market.as_ref().is_some_and(Market::changed)
            || self.hero.as_ref().is_some_and(HeroScreen::changed)
    }

    fn draw(&mut self, screen: &mut Pixels) -> Result<(), String> {
        let t = self.shown_ms();
        let fade = self.fade(t);
        match (self.end, fade) {
            // The map faded out under the busy cursor.
            (None, Some(shift)) => {
                let shift = if self.black { BLACK } else { shift };
                if shift > 0 {
                    let from = screen.clone();
                    h3_view::shell::start::faded(&from, screen, shift);
                }
            }
            // The town faded out; after a cancel (E24 M8 T5b2c3c) composed again first, without
            // the windows over it.
            (Some(_), Some(shift)) => {
                if self.last.is_none() {
                    self.compose_shown()?;
                }
                if let Some(last) = &self.last {
                    *screen = last.clone();
                    if shift > 0 {
                        h3_view::shell::start::faded(last, screen, shift);
                    }
                }
            }
            (_, None) => {
                *screen = self.compose_shown()?;
                // A portrait's hero screen over it (E24 M7 T6d4).
                if let Some(hero) = &mut self.hero {
                    hero.draw(screen)?;
                }
                // The tavern dialog (E24 M7 T6e2), its clip's frame and its guild's window.
                if let Some(tavern) = &mut self.tavern {
                    tavern.draw(screen)?;
                }
                // The market's window (E24 M7 T6e3), its own assets decoded by it.
                if let Some(market) = &mut self.market {
                    market.draw(screen)?;
                }
            }
        }
        self.drawn = Some((t, fade.unwrap_or(0)));
        Ok(())
    }

    fn types(&self) -> bool {
        let split = |over: &Over| matches!(over, Over::Child(c) if matches!(**c, Child::Split(_)));
        self.hire.as_ref().is_some_and(Recruit::types)
            || self.hero.as_ref().is_some_and(HeroScreen::types)
            || self.over.as_ref().is_some_and(split)
    }

    fn waits(&self) -> bool {
        self.held.is_some()
            || self.hero.as_ref().is_some_and(HeroScreen::waits)
            || self.tavern.as_ref().is_some_and(Tavern::waits)
    }

    // The next of the map's fade out's steps at the opening, the model's own (its frame steps, its
    // fades, its windows' ticks: `Screen::next_due`) and the closing's fade out's steps (E24 M7
    // T8b, K2); none once closed.
    fn due(&self) -> Option<u64> {
        if self.closed {
            return None;
        }
        let t = self.shown_ms();
        let next = match self.end {
            Some(end) => [CLOSE_HALF, CLOSE_QUARTER, CLOSE_END]
                .into_iter()
                .map(|mark| end + mark)
                .find(|&mark| mark > t),
            None => [MAP_HALF, MAP_QUARTER]
                .into_iter()
                .find(|&mark| mark > t)
                .into_iter()
                .chain(self.screen.next_due())
                .min(),
        };
        let next = next.map(|ms| self.began.saturating_add(u64::from(ms)));
        // The tavern dialog's clip's next frame (E24 M7 T6e2), the host's millisecond; a hero
        // screen's creature dialog's next step (E24 M6 T8).
        let clip = self.tavern.as_ref().and_then(Tavern::due);
        let hero = self.hero.as_ref().and_then(HeroScreen::due);
        next.into_iter().chain(clip).chain(hero).min()
    }

    // A portrait's hero screen's cursor its own (E24 M7 T6d4: M6's, as over the map).
    fn boxed(&self) -> bool {
        match &self.hero {
            Some(hero) => hero.boxed(),
            None => self.screen.cursor.kind == sequence::DEFAULT,
        }
    }

    fn artifact(&self) -> Option<u32> {
        self.hero.as_ref().and_then(HeroScreen::artifact)
    }

    fn cursor_frame(&self) -> Option<u32> {
        // A hire's: the default cursor's (E24 M6 T9).
        let hire = self.hire.as_ref().map(Recruit::cursor);
        (self.hero.as_ref()).map_or(hire, HeroScreen::cursor_frame)
    }

    fn hides_cursor(&self) -> bool {
        if let Some(hero) = &self.hero {
            return hero.hides_cursor();
        }
        let t = self.screen.now();
        (MAP_HALF..sequence::SHOWN).contains(&t)
            || self.end.is_some()
            || (t >= sequence::SHOWN && self.kit.cursor(&self.screen).is_none())
            || self.hire.as_ref().is_some_and(Recruit::hides_cursor)
            || self
                .university
                .as_ref()
                .is_some_and(University::hides_cursor)
            || self.tavern.as_ref().is_some_and(Tavern::hides_cursor)
            || self.market.as_ref().is_some_and(Market::hides_cursor)
            || self.over.as_ref().is_some_and(Over::describes)
            || (self.level_up.as_ref()).is_some_and(|(_, shown)| shown.describes())
    }

    fn busy(&self) -> bool {
        self.screen.cursor.frame == sequence::BUSY && self.screen.cursor.kind == sequence::ADVENTURE
    }

    fn music(&mut self) -> Option<String> {
        self.music.take()
    }

    fn sounds(&mut self) -> Vec<String> {
        self.hear();
        core::mem::take(&mut self.heard)
    }

    fn ended(&mut self) -> Vec<String> {
        self.screen.ended()
    }

    fn report(&mut self) -> Vec<String> {
        self.take_lines()
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.then_some(Closed::Return)
    }
}
