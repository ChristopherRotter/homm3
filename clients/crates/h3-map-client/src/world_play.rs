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
//! - **The puzzle map's button** and P (E24 L8, `docs/epics/E24-design-last.md` §9.83,
//!   `MCL-STUB-121` lifted; `view_world_proc` 0x5FCC69): the window faded out in three steps
//!   ([`Over`]), the viewer's puzzle map ([`crate::puzzle_play`]) in its place, that faded out in
//!   turn, then the window again round the part's middle. The map's sounds hear of it by the map's
//!   loop ([`Dialog::puzzled`]).
//! - **The palettes** step on while it is open (`adventure_tick` in its modal loop), seen when the
//!   map is drawn again: here from the window's opening moment, a step each `cycle_ms`.

use h3_content::WORLD_VIEW_HERO_HIDES_OBJECT;
use h3_formats::lod::LodArchive;
use h3_game::GameRuleset;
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
use h3_protocol::wire::game::{Puzzle, WorldView};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{ESCAPE, RETURN};
use h3_view::shell::start::{FADE_STEP, faded};

use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::files;
use crate::paint::Painter;
use crate::puzzle_play;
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
/// factions' keys by their numbers (the puzzle map's pictures; none: no puzzle map), the profile.
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub factions: &'a [String],
    pub bugs: Bugs,
}

/// A fade out's steps, each `FADE_STEP` ms: the channels shifted down 0, 1 and 2 bits, then black.
const FADES: u64 = 3;

/// The puzzle map over the window: what of it goes on, from a host's millisecond.
enum Over<'a> {
    /// The window fades out from.
    Leaving(u64),
    /// The screen is black, the puzzle asked of the session.
    Asked,
    /// The puzzle map shows.
    Shown(Box<puzzle_play::Window<'a>>),
    /// The puzzle map fades out from.
    Returning(u64, Box<puzzle_play::Window<'a>>),
}

/// The shift of a fade out begun at `since`, at the host's `now`; none once it is black.
fn fade(since: u64, now: u64) -> Option<u8> {
    let step = now.saturating_sub(since) / u64::from(FADE_STEP);
    u8::try_from(step).ok().filter(|_| step < FADES)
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
    /// The adventure screen under it, whose resource bar the puzzle map shows.
    under: Screen,
    /// The puzzle map over it, the fade's shift last shown, whether it opened or closed since the
    /// map's loop was last told.
    over: Option<Over<'a>>,
    shift: Option<u8>,
    puzzled: Option<bool>,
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
            under: under.clone(),
            over: None,
            shift: None,
            puzzled: None,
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

    /// The assets of the window's items decoded.
    fn decode_items(&mut self) -> Result<(), String> {
        for draw in self.items() {
            for name in h3_ui::paint::names(&draw) {
                decode(&mut self.kept.batch, self.fixed.archives, name)?;
            }
        }
        Ok(())
    }

    /// The window's items.
    fn items(&self) -> Vec<h3_ui::ui::Draw> {
        self.open.draws(&self.fixed.layout.player_palette)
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
                self.over = Some(Over::Leaving(now));
                self.shift = Some(0);
                self.changed = true;
            }
            Answer::Closed => {
                self.lines.push("the view of the world closed".into());
                self.closed = Some(Closed::Return);
            }
        }
        Ok(())
    }

    /// The puzzle map over the window at the host's `now`: a fade's next step or its end, OK's
    /// close.
    fn over(&mut self, now: u64) -> Result<(), String> {
        let shift = match &mut self.over {
            Some(Over::Leaving(since) | Over::Returning(since, _)) => fade(*since, now),
            Some(Over::Shown(window)) => {
                window.tick(now);
                self.changed |= window.changed();
                Some(0)
            }
            Some(Over::Asked) | None => return Ok(()),
        };
        self.changed |= shift != self.shift;
        self.shift = shift;
        self.over = match self.over.take() {
            Some(Over::Leaving(_)) if shift.is_none() => Some(Over::Asked),
            Some(Over::Shown(window)) if window.closed() => {
                self.puzzled = Some(false);
                self.changed = true;
                Some(Over::Returning(now, window))
            }
            Some(Over::Returning(..)) if shift.is_none() => {
                self.drawn(Showing::All, now)?;
                None
            }
            over => over,
        };
        Ok(())
    }

    /// The session's answer `puzzle` to the puzzle asked, by the game's `rules`: its map opened at
    /// the host's `now`; none, or one that does not draw, the window again (told).
    fn answered(&mut self, rules: &GameRuleset, puzzle: Option<&Puzzle>, now: u64) {
        let fixed = puzzle_play::Fixed {
            layout: self.fixed.layout,
            archives: self.fixed.archives,
            tables: self.fixed.tables,
            factions: self.fixed.factions,
            player: self.kept.live.viewer,
            bugs: self.fixed.bugs,
        };
        let over = (self.kept.batch.clone(), &self.under);
        let at = (self.kept.live.moment, now);
        let opened = puzzle.ok_or_else(|| "the session tells none".to_owned());
        let opened = opened.and_then(|p| puzzle_play::Window::open(fixed, rules, p, over, at));
        self.changed = true;
        match opened {
            Ok(window) => {
                self.lines.push("the puzzle map opened over it".into());
                self.puzzled = Some(true);
                self.over = Some(Over::Shown(Box::new(window)));
            }
            Err(why) => {
                self.lines.push(format!("no puzzle map over it: {why}"));
                self.over = None;
            }
        }
        self.shift = Some(0);
    }

    /// `input` given to the window at the host's `now`.
    fn take(&mut self, input: &Input, now: u64) -> Result<(), String> {
        if let Some(over) = &mut self.over {
            // The mouse's point is kept for the window's own (`mouse_position_now` at its return).
            if let Input::Event(Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. }, _) =
                *input
            {
                self.mouse = [x, y];
            }
            if let Over::Shown(window) = over {
                window.input(input, now);
                self.heard.extend(window.sounds());
            }
            return self.over(now);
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
    /// Closed by an error or by what the session told, `why` (a line), its notice with it, and the
    /// puzzle map over it: the map's loop told so where it was told of its opening, so that the
    /// puzzle map's sound ends and the music comes back.
    fn shut(&mut self, why: &str) {
        if matches!(self.over, Some(Over::Shown(_))) {
            self.puzzled = self.puzzled.xor(Some(false));
        }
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

    /// Its screen and its items drawn over `screen`, or the puzzle map over it; a fade's step of
    /// either.
    ///
    /// # Errors
    /// A draw's asset does not decode.
    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        match &mut self.over {
            Some(Over::Shown(window) | Over::Returning(_, window)) => window.draw(screen)?,
            Some(Over::Asked) => {}
            Some(Over::Leaving(_)) | None => {
                screen.clone_from(self.canvas.screen());
                let draws = self.items();
                let from = (&mut self.kept.batch, self.fixed.archives);
                decoded::paint(screen, &draws, from, self.fixed.bugs)?;
            }
        }
        match self.shift.filter(|_| self.over.is_some()) {
            _ if matches!(self.over, Some(Over::Asked)) => screen.fill(0),
            Some(shift) if shift > 0 => {
                let from = screen.clone();
                faded(&from, screen, shift);
            }
            _ => {}
        }
        Ok(())
    }

    /// The host's millisecond of its next change by the clock.
    fn due(&self) -> Option<u64> {
        match &self.over {
            Some(Over::Leaving(since) | Over::Returning(since, _)) => {
                let next = u64::from(self.shift.unwrap_or(0)) + 1;
                Some(since + next * u64::from(FADE_STEP))
            }
            Some(Over::Shown(window)) => window.due(),
            Some(Over::Asked) | None => None,
        }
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

    fn tick(&mut self, now: u64) {
        if self.world.closed.is_some() {
            return;
        }
        if let Err(why) = self.world.over(now) {
            self.world.shut(&why);
        }
        if matches!(self.world.over, Some(Over::Asked)) {
            match self.s.puzzle() {
                // A server's not answered yet: asked again at the next pass.
                Ok(None) => {}
                Ok(Some(puzzle)) => self.world.answered(self.s.rules(), puzzle.as_ref(), now),
                Err(why) => self.world.shut(&why),
            }
        }
    }

    fn waits(&self) -> bool {
        matches!(self.world.over, Some(Over::Asked))
    }

    fn due(&self) -> Option<u64> {
        self.world.due()
    }

    fn puzzled(&mut self) -> Option<bool> {
        self.world.puzzled.take()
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

    fn sounds(&mut self) -> Vec<String> {
        self.world.heard.drain(..).collect()
    }

    fn closed(&self) -> Option<Closed> {
        self.world.closed.clone()
    }
}

#[cfg(test)]
pub(crate) mod tests;
