//! The view of the world hosted in play (E24 M6 T6g, `docs/epics/E24-design-m6.md` §6.47,
//! *provisional*): View Earth and View Air cast from the map's spell book open it over the map
//! (`crate::dialogs::host`, the map still under it) at the book's close, on what the engine told of
//! the cast (`AdventureEvent::WorldViewed`, `crate::cast_play`): the window's model and its drawing
//! are `h3_map_view::world`'s, its screen the whole frame.
//!
//! - **What it draws from** ([`Kept`]): the painter's map as it stands under the book (its art,
//!   which holds what the viewer was told, its live part, shapes, indexes and decoded assets),
//!   copied as the window opens: the painter goes on drawing the map under it.
//! - **The spell a parameter** ([`Cast`], none the plain view of V and the adventure options'
//!   first button, which play does not place yet).
//! - **Input:** the pointer, the left button, Escape, Enter, 1, 2, 4 and P (the original's hotkeys
//!   by their scan codes); the right button does nothing (no item has a help), its release ends a
//!   held button's press as the left's does.
//! - **The puzzle map's button** shows its notice over the window (`MCL-STUB-121`).
//! - **The palettes** step on while it is open (`adventure_tick` in its modal loop), seen when the
//!   map is drawn again: here from the window's opening moment, a step each `cycle_ms`.

use h3_content::WORLD_VIEW_HERO_HIDES_OBJECT;
use h3_formats::lod::LodArchive;
use h3_map_view::art::MapArt;
use h3_map_view::batch::Batch;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::live::{Live, Moment};
use h3_map_view::objects::Shapes;
use h3_map_view::scene::{TileIndex, ViewAt};
use h3_map_view::tables::Tables;
use h3_map_view::world::{
    self, Answer, Canvas, Open, Reveals, Showing, Source, Told,
    told::{self, Ground},
};
use h3_protocol::wire::game::WorldView;
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::message::{self, Key as BoxKey, MessageBox, Outcome};

use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::files;
use crate::paint::Painter;
use crate::window::Session;

/// The map as the painter draws it, copied for the window.
#[derive(Debug, Clone)]
pub(crate) struct Kept {
    pub art: MapArt,
    pub live: Live,
    pub shapes: Shapes,
    pub index: Vec<TileIndex>,
    pub batch: Batch,
}

/// What the window is laid out and drawn with: the map client's layout, archives and tables, the
/// puzzle map's notice, the profile.
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub puzzle: Option<&'a MessageBox>,
    pub bugs: Bugs,
}

/// A cast's view of the world: the original's spell, the mastery, what the engine told of what
/// the viewer has not explored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cast {
    pub spell: u8,
    pub mastery: u8,
    pub view: WorldView,
}

/// The window hosted over play's map: the session that goes on under it (E24 M6 T8, design-m6
/// §6.50) and the window ([`World`]), which answers nothing of the session's.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    world: World<'a>,
}

/// The window over the map.
pub(crate) struct World<'a> {
    fixed: Fixed<'a>,
    kept: Kept,
    told: Told,
    beneath: bool,
    reveals: Reveals,
    open: Open,
    canvas: Canvas,
    /// The puzzle map's notice over it.
    boxed: Option<message::Open>,
    /// The host's millisecond it opened at, for the palettes' steps, and the moment then.
    since: (u64, Moment),
    mouse: [i32; 2],
    changed: bool,
    closed: Option<Closed>,
    lines: Vec<String>,
    heard: Vec<String>,
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The window of `cast` opened over the session `s` ([`World::open`]).
    ///
    /// # Errors
    /// As [`World::open`]'s.
    pub(crate) fn open(
        s: &'s mut dyn Session,
        fixed: Fixed<'a>,
        kept: Kept,
        cast: Option<&Cast>,
        at: (ViewAt, &Screen),
        now: u64,
    ) -> Result<Self, String> {
        // The game's profile (`strict-fixed`: MCL-Q249 (b)), the session's rules' as compiled by it.
        let quirks = s.rules().core().quirks();
        let beneath = !quirks.is_enabled(WORLD_VIEW_HERO_HIDES_OBJECT);
        let world = World::open(fixed, kept, (cast, beneath), at, now)?;
        Ok(Self { s, world })
    }
}

impl<'a> World<'a> {
    /// The window opened for `cast` (none: the plain view) on the map `kept` over the adventure
    /// screen `under`, whose view's corner is `view`, at the host's `now` (ms); `beneath`: an
    /// explored tile's object under a hero shown too ([`Source::beneath`]).
    ///
    /// # Errors
    /// What the engine told does not draw (a picture or an object off its map), or an asset does
    /// not decode.
    pub(crate) fn open(
        fixed: Fixed<'a>,
        mut kept: Kept,
        (cast, beneath): (Option<&Cast>, bool),
        (view, under): (ViewAt, &Screen),
        now: u64,
    ) -> Result<Self, String> {
        kept.live = world::standing(&kept.live);
        let map = (kept.art.size, kept.art.levels);
        let mut known = Told::default();
        if let Some(cast) = cast {
            known.sights = told::sights(&cast.view, &fixed.layout.world);
            known.marks = told::marks(&cast.view);
            if let Some(art) = told::art(&cast.view, map).map_err(|e| e.to_string())? {
                let defs: Vec<String> = art.art.templates.iter().map(|t| t.def.clone()).collect();
                let shapes = files::load_shapes(fixed.archives, &defs)?;
                let ground = Ground::new(art, shapes, (fixed.tables, fixed.layout), fixed.bugs);
                known.ground = Some(ground.map_err(|e| e.to_string())?);
            }
        }
        let open = Open::new(
            fixed.layout,
            fixed.tables,
            &kept.art,
            (view, kept.live.viewer),
            &fixed.tables.texts,
            fixed.bugs,
        );
        let since = (now, kept.live.moment);
        let mut hosted = Self {
            reveals: Reveals::of(cast.map(|c| (c.spell, c.mastery))),
            canvas: Canvas::new(under),
            told: known,
            beneath,
            boxed: None,
            mouse: [0, 0],
            changed: true,
            closed: None,
            lines: Vec::new(),
            heard: Vec::new(),
            fixed,
            kept,
            open,
            since,
        };
        hosted.decode_items()?;
        hosted.drawn(Showing::All, now)?;
        Ok(hosted)
    }

    /// The assets of the window's items (and its box's) decoded.
    fn decode_items(&mut self) -> Result<(), String> {
        for draw in self.items() {
            for name in h3_ui::paint::names(&draw) {
                decode(&mut self.kept.batch, self.fixed.archives, name)?;
            }
        }
        Ok(())
    }

    /// The window's items and the box over them.
    fn items(&self) -> Vec<h3_ui::ui::Draw> {
        let players = &self.fixed.layout.player_palette;
        let mut draws = self.open.draws(players);
        if let Some(boxed) = &self.boxed {
            let message = &boxed.message;
            draws.extend(message.dialog.draws(&message.shown, players));
        }
        draws
    }

    /// The map and the minimap drawn again at the host's `now`, shown as `showing` says.
    fn drawn(&mut self, showing: Showing, now: u64) -> Result<(), String> {
        let Some(zoom) = self.open.zoom() else {
            return Ok(());
        };
        let (at, base) = self.since;
        let cycle = u64::from(self.fixed.tables.map.cycle_ms).max(1);
        let steps = u32::try_from(now.saturating_sub(at) / cycle).unwrap_or(0);
        self.kept.live.moment = Moment {
            cycles: base.cycles.wrapping_add(steps),
            river_cycles: base.river_cycles.wrapping_add(steps),
            ..base
        };
        let source = Source {
            art: &self.kept.art,
            live: &self.kept.live,
            shapes: &self.kept.shapes,
            index: &self.kept.index,
            tables: self.fixed.tables,
            layout: self.fixed.layout,
            told: Some(&self.told),
            beneath: self.beneath,
            bugs: self.fixed.bugs,
        };
        let picture =
            (source.picture(self.open.part(), zoom, self.reveals)).map_err(|e| e.to_string())?;
        for name in picture.names() {
            decode(&mut self.kept.batch, self.fixed.archives, &name)?;
        }
        let minimap = world::minimap_area(self.fixed.layout);
        (self
            .canvas
            .draw(&picture, &self.kept.batch, (showing, minimap)))
        .map_err(|e| e.to_string())?;
        self.changed = true;
        Ok(())
    }

    /// `answer` of the window's model played through at the host's `now`.
    fn play(&mut self, answer: Answer, now: u64) -> Result<(), String> {
        match answer {
            Answer::Nothing => {}
            Answer::Changed => self.changed = true,
            Answer::Drawn(showing) => {
                self.drawn(showing, now)?;
                self.decode_items()?;
                let part = self.open.part();
                self.lines.push(format!(
                    "the view of the world shows {} x {} tiles from ({}, {}, {})",
                    part.tiles[0], part.tiles[1], part.corner.x, part.corner.y, part.corner.z
                ));
            }
            Answer::Puzzle => {
                // stub: MCL-STUB-121 (the view of the world's puzzle map a notice)
                self.lines
                    .push("the puzzle map is not built, its notice".into());
                self.boxed = self.fixed.puzzle.cloned().map(message::Open::new);
                self.changed = true;
                self.decode_items()?;
            }
            Answer::Closed => {
                self.lines.push("the view of the world closed".into());
                self.closed = Some(Closed::Return);
            }
        }
        Ok(())
    }

    /// `input` given to the box over the window, if one shows; whether one did.
    fn boxed(&mut self, input: &Input) -> bool {
        let Some(boxed) = &mut self.boxed else {
            return false;
        };
        let outcome = match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => boxed.moved([x, y]),
            Input::Event(Event::Click { down: true, at }, _) => boxed.press([at.0, at.1]),
            Input::Event(Event::Click { down: false, .. }, _) => boxed.release(),
            Input::Event(Event::KeyUp(Key::RightButton), _) if boxed.holds_mouse() => {
                boxed.release()
            }
            Input::Event(Event::Key(Key::Return), _) => boxed.key(BoxKey::Ok, Key::Return.name()),
            Input::Event(Event::Key(Key::Escape), _) => {
                boxed.key(BoxKey::Cancel, Key::Escape.name())
            }
            Input::Event(Event::KeyUp(k), _) => boxed.key_up(k.name()),
            Input::Typed(_) | Input::Event(..) => Outcome::Nothing,
        };
        self.heard.extend(boxed.sounds());
        match outcome {
            Outcome::Nothing => {}
            Outcome::Changed => self.changed = true,
            Outcome::Closed(_) => {
                self.boxed = None;
                self.changed = true;
            }
        }
        true
    }

    /// `input` given to the window at the host's `now`.
    fn take(&mut self, input: &Input, now: u64) -> Result<(), String> {
        if self.boxed(input) {
            return Ok(());
        }
        let answer = match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => {
                let moved = self.mouse != [x, y];
                self.mouse = [x, y];
                if moved {
                    self.open.moved(self.mouse)
                } else {
                    Answer::Nothing
                }
            }
            Input::Event(Event::Click { down: true, at }, _) => {
                self.mouse = [at.0, at.1];
                self.open.press(self.mouse)
            }
            Input::Event(Event::Click { down: false, .. }, _) => self.open.release(),
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(),
            Input::Event(Event::Key(k), _) => match scan(k) {
                Some(code) => self.open.key(code, k.name()),
                None => Answer::Nothing,
            },
            Input::Event(Event::KeyUp(k), _) => self.open.key_up(k.name()),
            Input::Typed(_) | Input::Event(..) => Answer::Nothing,
        };
        self.play(answer, now)
    }
}

/// The original's scan code of the window's key `k`: its hotkeys'.
const fn scan(k: Key) -> Option<u8> {
    Some(match k {
        Key::Escape => ESCAPE,
        Key::Return => RETURN,
        Key::Digit1 => 2,
        Key::Digit2 => 3,
        Key::Digit4 => 5,
        Key::P => 0x19,
        _ => return None,
    })
}

impl World<'_> {
    /// Closed by an error or by what the session told, `why` (a line), its notice with it.
    fn shut(&mut self, why: &str) {
        self.lines
            .push(format!("the view of the world closed: {why}"));
        self.closed = Some(Closed::Return);
    }

    /// `input` at the host's `now` (an error told, the window closed); nothing once closed.
    fn input(&mut self, input: &Input, now: u64) {
        if self.closed.is_some() {
            return;
        }
        if let Err(why) = self.take(input, now) {
            self.shut(&why);
        }
        self.heard.extend(self.open.sounds());
    }

    /// Its screen and its items drawn over `screen`.
    ///
    /// # Errors
    /// A draw's asset does not decode.
    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        screen.clone_from(self.canvas.screen());
        let draws = self.items();
        let from = (&mut self.kept.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling> {
        crate::leaving::over(&mut *self.s, painter)
    }

    fn shut(&mut self, why: &str, _now: u64) {
        self.world.shut(why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.world.input(input, now);
    }

    fn changed(&self) -> bool {
        self.world.changed
    }

    fn report(&mut self) -> Vec<String> {
        self.world.lines.drain(..).collect()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.world.draw(screen)
    }

    fn boxed(&self) -> bool {
        self.world.boxed.is_some()
    }

    fn sounds(&mut self) -> Vec<String> {
        self.world.heard.drain(..).collect()
    }

    fn closed(&self) -> Option<Closed> {
        self.world.closed.clone()
    }
}

#[cfg(test)]
pub(crate) mod tests;
