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
//! - **The inputs:** the window's left button's press on the town list's arrows, a slot or the
//!   resource bar the model's press; any other press taken at its release as a click (Exit, Split,
//!   a bar's slot: the original acts there at the release); a press while an OK box shows its
//!   OK (Enter); the keys Up, Down, Space, Enter and Escape. The window has no right button: the
//!   held boxes are not reached in play (*provisional*). A left click on a building of the view:
//!   its window's notice (`MCL-STUB-7`). An input the model refuses is told in the report.
//! - **A switch** (a slot's press, Up, Down): the target's facts given first, by its place
//!   (`Screen::give`), each town of the list built from the view at the opening (its view and
//!   click map at the switch: their DEFs decoded then, during the fade out); no `Open` (the
//!   switch's `town_screen_load` visits nothing, `town_screen_proc` 0x5D4319, 0x5D4996,
//!   0x5D4A45; its learning MCL-Q304).
//! - **The closing** (Exit's click, Enter's or Escape's release): the town faded out (½ at +50,
//!   ¼ at +100), then the host's [`Dialog::closed`] at +150, the map faded in by play.
//!
//! An adapter: it decodes the archives' parts.

use h3_game::GameRuleset;
use h3_map_view::art::MapArt;
use h3_map_view::engine::Creatures;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::live::Date;
use h3_map_view::notice::Notice;
use h3_map_view::panels;
use h3_map_view::reach::TownOpened;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::hover::{self, Under};
use h3_map_view::town::panel::{self, LIST_SLOTS, TownLayout, id};
use h3_map_view::town::played::{self, Listed};
use h3_map_view::town::sequence::{self, Input, Key, Opening, Picture, Screen, Timed, Town};
use h3_map_view::town::shown::TownShown;
use h3_map_view::town::visit::Visited;
use h3_map_view::town::{Table, View};
use h3_protocol::wire::game::GameObservation;
use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_sdl::{Event, Key as SdlKey};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog as Panel, Draw};

use crate::dialogs::{Closed, Dialog, Input as Given};
use crate::town_screen::Kit;

/// The map's fade out at the opening (§7.13): ½ from here…
const MAP_HALF: u32 = 50;
/// …¼ from here to the town's load.
const MAP_QUARTER: u32 = 100;
/// The closing's fade out of the town (`town_screen_done`'s `window_manager_state` 1, 4, 1): ½
/// at +50, ¼ at +100, the map's fade in from +150.
const CLOSE_HALF: u32 = 50;
const CLOSE_QUARTER: u32 = 100;
const CLOSE_END: u32 = 150;
/// The resource bar's items the town screen's press takes (amounts, the date, the areas).
const BAR_ITEMS: core::ops::RangeInclusive<u16> = 1001..=1015;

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
}

/// The facts of one opening, owned (the hosted screen lends them): each town of the screen
/// player's list as the view shows it, their names and music, the panel's dialog (its items'
/// areas), the resource bar's draws and the town opened.
pub(crate) struct Facts {
    pub list: Vec<Listed>,
    pub towns: Vec<TownShown>,
    pub names: Vec<String>,
    pub musics: Vec<String>,
    pub panel: Panel,
    pub bar: Vec<Draw>,
    pub place: usize,
    /// The opened town's garrison hero and visitor (E24 M7 T3a2: the visit's boxes' heroes).
    pub heroes: [Option<u16>; 2],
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
        let played = played::Sources {
            rules: sources.rules,
            art: sources.tables,
            map: sources.map,
            tables: sources.battle,
            creatures: &creatures,
            texts: sources.texts,
            picks: sources.picks,
            town: &sources.town.0,
        };
        let list = played::list(view, &played);
        let place = place_of(view, &list, opened, sources.map)
            .ok_or("the town opened is not in the viewer's list")?;
        let top = played::top(place, list.len());
        let towns = (0..list.len())
            .map(|p| played::of(view, (&list, p, top), &played))
            .collect::<Result<Vec<_>, _>>()?;
        let names = list.iter().map(|l| l.name.clone()).collect();
        let musics = towns
            .iter()
            .map(|t| {
                (sources.town.0.faction(t.faction)).map_or_else(String::new, |f| f.music.clone())
            })
            .collect();
        let (panel, _) = panel::panel(&sources.town.1, &towns[place].panel.facts(), sources.texts);
        let calendar = sources.rules.adventure().params().calendar();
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
        let heroes = played::heroes(view, &list[place]);
        Ok(Self {
            list,
            towns,
            names,
            musics,
            panel,
            bar,
            place,
            heroes,
        })
    }

    /// The tile of the shown town's visitor, the viewer's (`town_screen_open`'s `hero_select`
    /// after the close), none without one.
    pub fn visitor(&self, place: usize) -> Option<[i32; 3]> {
        let town = self.towns.get(place)?;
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
            place: Some(place),
            facts: shown.hover(&self.names),
            growths: &shown.growths,
            pond: shown.pond,
            music: &self.musics[place],
        })
    }
}

/// The id of the town `opened` opened in the view `view` (its object's anchor a town's of the
/// viewer's list), none where none is.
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
    };
    let list = played::list(view, &played);
    place_of(view, &list, opened, sources.map).and_then(|p| list.get(p).map(|l| l.town))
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
pub(crate) fn boxes(visited: &[Visited], texts: &Catalogue) -> Vec<(String, Option<Picture>)> {
    visited
        .iter()
        .map(|v| {
            let picture = v
                .picture()
                .map(|(kind, subtype)| Picture::Of(kind, subtype));
            (texts.text(v.key(), &Args::new()), picture)
        })
        .collect()
}

/// The town screen hosted over play's map.
pub(crate) struct Hosted<'f> {
    facts: &'f Facts,
    kit: Kit<'f>,
    screen: Screen<'f>,
    /// The host's millisecond of the opening (the model's 0).
    began: u64,
    /// The model's millisecond last drawn, and the fade last drawn.
    drawn: Option<(u32, u8)>,
    /// The town's screen last composed (the closing's fade out shows it).
    last: Option<Pixels>,
    /// The model's lines read so far (its `music` asked for).
    read: usize,
    /// The music asked for, not yet given to the host.
    music: Option<String>,
    /// A left press the model takes at the release (a click).
    press: Option<[i32; 2]>,
    /// The model's close's millisecond, then the host's close.
    end: Option<u32>,
    closed: bool,
    lines: Vec<String>,
}

impl<'f> Hosted<'f> {
    /// The screen of the facts' town opened at the host's `now` (ms), the mouse at `pointer`,
    /// drawn from `kit`, with Town Outlines `outlines` and the profile `bugs`; since E24 M7 T3a2
    /// the visit's boxes `visited` after the load's fade in ([`Screen::visit`]).
    ///
    /// # Errors
    /// The town's view does not load.
    pub fn open(
        facts: &'f Facts,
        mut kit: Kit<'f>,
        (now, pointer): (u64, [i32; 2]),
        (outlines, bugs): (bool, Bugs),
        visited: &[Visited],
    ) -> Result<Self, String> {
        let town = facts.town(&mut kit, facts.place)?;
        let mut screen = Screen::open(Opening {
            town,
            after: Vec::new(),
            outlines,
            pointer,
            poll_ms: kit.tables.poll_ms,
            bugs,
            panel: &facts.panel,
            bar: &kit.layout.resource_bar,
            towns: facts.list.len(),
            music: true,
            texts: kit.texts,
        });
        let mut lines = vec![format!(
            "the town screen opened: {} (place {})",
            facts.names[facts.place], facts.place
        )];
        if !visited.is_empty() {
            lines.push(format!("the visit's boxes: {visited:?}"));
        }
        screen.visit(boxes(visited, kit.texts));
        Ok(Self {
            facts,
            kit,
            screen,
            began: now,
            drawn: None,
            last: None,
            read: 0,
            music: None,
            press: None,
            end: None,
            closed: false,
            lines,
        })
    }

    /// The model's millisecond at the host's `now`.
    fn ms(&self, now: u64) -> u32 {
        u32::try_from(now.saturating_sub(self.began)).unwrap_or(u32::MAX)
    }

    /// The model played to `t` with `input` there (none: its time alone): a switch's town given
    /// first, the music asked for kept, a refusal told; its close kept.
    fn play(&mut self, t: u32, input: Option<Input>) {
        if self.end.is_some() {
            return;
        }
        let at = t.max(self.screen.now() + u32::from(input.is_some()));
        if let Some(input) = input {
            if let Err(why) = self.screen.play(&[], at - 1) {
                self.lines.push(why.to_string());
            }
            if let Some(place) = self.screen.switch_place(input) {
                match self.facts.town(&mut self.kit, place) {
                    Ok(town) => {
                        self.screen.give(town);
                        self.lines.push(format!(
                            "at {at} ms: switched to {} (place {place})",
                            self.facts.names[place]
                        ));
                    }
                    Err(why) => self.lines.push(format!("at {at} ms: {why}")),
                }
            }
        }
        let inputs: Vec<Timed> = input.map(|input| Timed { at, input }).into_iter().collect();
        // The building under the mouse as the last move's hover found it (a press clears it).
        let building = self.screen.hovered;
        if let Err(why) = self.screen.play(&inputs, at) {
            // A building's window not built yet: its notice over the screen.
            // stub: MCL-STUB-7 (the town screen's buildings' windows a notice in play)
            if matches!(input, Some(Input::Click(_))) && building.is_some() {
                let text = self.kit.texts.text(Notice::TownWindow.key(), &Args::new());
                self.screen.tell(text);
                self.lines
                    .push(format!("at {at} ms: a building's window, its notice"));
            } else {
                self.lines.push(why.to_string());
            }
        }
        for (_, kind, value) in &self.screen.lines()[self.read..] {
            if kind == "music" {
                self.music = value.split(' ').next().map(str::to_owned);
            }
        }
        self.read = self.screen.lines().len();
        if let Some(closed) = self.screen.closed {
            self.end = Some(closed);
            self.lines
                .push(format!("at {closed} ms: the town screen closed"));
        }
    }

    /// The place of the town the panel shows.
    fn shown(&self) -> usize {
        self.screen.list().1.unwrap_or(self.facts.place)
    }

    /// The place of the town shown last (its visitor chosen after the close).
    pub fn place(&self) -> usize {
        self.shown()
    }

    /// The fade the host's frame takes at the model's `t`: the map's at the opening, the town's at
    /// the closing; none else.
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

    /// The model's input of the window's event, the press kept for its release.
    fn input_of(&mut self, event: Event) -> Option<Input> {
        let boxed = self.screen.popup.as_ref().is_some_and(|p| !p.held);
        match event {
            Event::Pointer(Some((x, y))) => Some(Input::Pointer([x, y])),
            Event::Click { down: true, .. } if boxed => Some(Input::KeyDown(Key::Return)),
            Event::Click { down: false, .. } if boxed => Some(Input::KeyUp(Key::Return)),
            Event::Click {
                down: true,
                at: (x, y),
            } => {
                let pressed = match hover::under(
                    &self.facts.panel,
                    &self.kit.layout.resource_bar,
                    self.facts.list.len(),
                    [x, y],
                ) {
                    Under::Item(id::UP | id::DOWN) => true,
                    Under::Item(item) => {
                        (id::SLOTS..id::SLOTS + LIST_SLOTS).contains(&item)
                            || BAR_ITEMS.contains(&item)
                    }
                    _ => false,
                };
                if pressed {
                    Some(Input::Press([x, y]))
                } else {
                    self.press = Some([x, y]);
                    None
                }
            }
            Event::Click {
                down: false,
                at: (x, y),
            } => match self.press.take() {
                Some(_) => Some(Input::Click([x, y])),
                None => self.screen.pressed.map(|_| Input::Release([x, y])),
            },
            Event::Key(key) => key_of(key).map(Input::KeyDown),
            Event::KeyUp(key) => key_of(key).map(Input::KeyUp),
            _ => None,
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

impl Dialog for Hosted<'_> {
    fn input(&mut self, input: &Given, now: u64) {
        let t = self.ms(now);
        let Given::Event(event, _) = *input else {
            return;
        };
        // The load's inputs flushed, a switch's and the closing's dropped (§7.9).
        if t < sequence::SHOWN || self.screen.switching() || self.end.is_some() {
            if let Event::Pointer(Some((x, y))) = event {
                self.play(t.max(1), Some(Input::Pointer([x, y])));
            }
            return;
        }
        if let Some(given) = self.input_of(event) {
            self.play(t, Some(given));
        }
    }

    fn tick(&mut self, now: u64) {
        let t = self.ms(now);
        self.play(t, None);
        if self.end.is_some_and(|end| t >= end + CLOSE_END) {
            self.closed = true;
        }
    }

    fn changed(&self) -> bool {
        let t = self.screen.now();
        let change = self.screen.changes().last().copied().unwrap_or(0);
        let fade = self.fade(t).unwrap_or(0);
        self.drawn
            .is_none_or(|(at, f)| change > at || f != fade || self.end.is_some_and(|e| at < e))
    }

    fn draw(&mut self, screen: &mut Pixels) -> Result<(), String> {
        let t = self.screen.now();
        let fade = self.fade(t);
        match (self.end, fade) {
            // The map faded out under the busy cursor.
            (None, Some(shift)) => {
                if shift > 0 {
                    let from = screen.clone();
                    h3_view::shell::start::faded(&from, screen, shift);
                }
            }
            // The town faded out.
            (Some(_), Some(shift)) => {
                if let Some(last) = &self.last {
                    *screen = last.clone();
                    if shift > 0 {
                        h3_view::shell::start::faded(last, screen, shift);
                    }
                }
            }
            (_, None) => {
                let shown = &self.facts.towns[self.shown()];
                let towns = &self.facts.towns;
                let quick = |place: usize| towns.get(place).map(|t| t.quick.clone());
                let mut kept = self.last.take();
                let pixels =
                    self.kit
                        .compose(&self.screen, (shown, &quick), &self.facts.bar, &mut kept)?;
                self.last = kept;
                *screen = pixels;
            }
        }
        self.drawn = Some((t, fade.unwrap_or(0)));
        Ok(())
    }

    fn boxed(&self) -> bool {
        self.screen.cursor.kind == sequence::DEFAULT
    }

    fn hides_cursor(&self) -> bool {
        let t = self.screen.now();
        (MAP_HALF..sequence::SHOWN).contains(&t)
            || self.end.is_some()
            || (t >= sequence::SHOWN && self.kit.cursor(&self.screen).is_none())
    }

    fn busy(&self) -> bool {
        self.screen.cursor.frame == sequence::BUSY && self.screen.cursor.kind == sequence::ADVENTURE
    }

    fn music(&mut self) -> Option<String> {
        self.music.take()
    }

    fn report(&mut self) -> Vec<String> {
        self.take_lines()
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.then_some(Closed::Return)
    }
}
