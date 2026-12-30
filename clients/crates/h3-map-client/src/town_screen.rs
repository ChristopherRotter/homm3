//! The town screen drawn whole (E24 M7 T3a; `docs/epics/E24-design-m7.md` §7.20), shared by the
//! recordings' replay (`town-frames`, [`crate::town_frames`]) and play's hosted town screen
//! ([`crate::town_play`]): what both draw from ([`Kit`]: the town tables, the layouts, the
//! catalogue, the archives' parts decoded as they are needed, the cursors), a town's view and click
//! map from its facts ([`Kit::view`]), and a screen of `h3_map_view::town::sequence` composed over
//! the facts of the town it shows ([`Kit::compose`]: the view's last draw, the panel with the
//! screen's state over it, the resource bar, a box) with its cursor ([`Kit::cursor`]).
//! *Provisional* (the agent's): the split between the kit and its callers.

use std::collections::BTreeMap;

use h3_assets::pcx::Pcx;
use h3_formats::lod::LodArchive;
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::{FORMAT, compose};
use h3_map_view::finds;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::tables::ViewArt;
use h3_map_view::town::describe;
use h3_map_view::town::dwelling;
use h3_map_view::town::hover::{self, ClickMap, Zone};
use h3_map_view::town::panel::{self, TownLayout};
use h3_map_view::town::quick::{self, QuickView};
use h3_map_view::town::sequence::{
    self, BoxButton, Display, Picture as Shown, Popup, Screen, Shows,
};
use h3_map_view::town::shown::TownShown;
use h3_map_view::town::{self as town_view, Table, View};
use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_ui::cursor::Cursor;
use h3_ui::message::{self, MessageBox, Picture, Style};
use h3_ui::text::Catalogue;
use h3_ui::ui::{Dialog, Item, State};

use crate::files;

/// The screen's size.
pub(crate) const SCREEN: [u32; 2] = [800, 600];

/// What the town screen is drawn from.
pub(crate) struct Kit<'a> {
    /// The town tables (`<map>/town`).
    pub table: Table,
    /// The town screen's layout (`<map>/layouts/town.toml`).
    pub town: TownLayout,
    /// The map's layout (the resource bar's, the message boxes', the cursors').
    pub layout: &'a AdventureLayout,
    /// The view's tables (the creatures' portraits, the status window's art).
    pub tables: &'a ViewArt,
    /// The catalogue.
    pub texts: &'a Catalogue,
    /// The archives the parts are decoded from.
    pub archives: &'a [LodArchive<'a>],
    /// The parts decoded so far.
    pub batch: Batch,
    /// The cursor's arrow and busy frames (`cradvntr.def`).
    cursors: [Cursor; 2],
    /// A message box's cursor (`crdeflt.def`'s frame 0) and the one the creature dialog leaves
    /// (its frame 1: E24 M7 T3b, recorded; the hot spots 0x67FF50's, both (0, 0)).
    boxed: [Cursor; 2],
    /// The screen as a build's show found it (E24 M7 T4c2: its dissolve's old picture), none
    /// outside a show.
    saved: Option<Pixels>,
}

impl<'a> Kit<'a> {
    /// The kit of the map folder's town tables and layout, the map's `layout`, `tables` and
    /// `texts`, decoding from `archives`: the cursors and the boxes' fonts decoded at once.
    ///
    /// # Errors
    /// A table or a layout does not load, a part is in no archive or does not decode.
    pub fn new(
        (table, town): (Table, TownLayout),
        (layout, tables, texts): (&'a AdventureLayout, &'a ViewArt, &'a Catalogue),
        archives: &'a [LodArchive<'a>],
    ) -> Result<Self, String> {
        let mut batch = Batch::default();
        let cursor_art = &layout.cursor;
        let mut kit_load = |name: &str| load(&mut batch, archives, name);
        kit_load(&cursor_art.def)?;
        kit_load(&cursor_art.default_def)?;
        for name in [
            &layout.message.font,
            &layout.message.caption_font,
            &tables.finds.creatures,
        ] {
            kit_load(name)?;
        }
        let cursor = |frame: u32| -> Result<Cursor, String> {
            let hot = cursor_art
                .hot
                .get(usize::try_from(frame).unwrap_or(usize::MAX))
                .copied()
                .unwrap_or_default()
                .map(|h| u32::try_from(h).unwrap_or(0));
            batch
                .sprite(&cursor_art.def.to_ascii_uppercase())
                .and_then(|s| Cursor::read(s, frame, (hot[0], hot[1]), FORMAT))
                .ok_or_else(|| format!("{}: no frame {frame}", cursor_art.def))
        };
        let cursors = [cursor(sequence::ARROW)?, cursor(sequence::BUSY)?];
        let hot = cursor_art
            .default_hot
            .map(|h| u32::try_from(h).unwrap_or(0));
        let boxed_frame = |frame: u32| {
            batch
                .sprite(&cursor_art.default_def.to_ascii_uppercase())
                .and_then(|s| Cursor::read(s, frame, (hot[0], hot[1]), FORMAT))
                .ok_or_else(|| format!("{}: no frame {frame}", cursor_art.default_def))
        };
        let boxed = [boxed_frame(0)?, boxed_frame(1)?];
        Ok(Self {
            table,
            town,
            layout,
            tables,
            texts,
            archives,
            batch,
            cursors,
            boxed,
            saved: None,
        })
    }

    /// The archives the parts are decoded from (E24 M7 T5d2: a hire's recruit dialog decodes its
    /// own from them).
    pub const fn archives(&self) -> &'a [LodArchive<'a>] {
        self.archives
    }

    /// The part `name` decoded, if it is not yet.
    ///
    /// # Errors
    /// It is in no archive or does not decode.
    pub fn load(&mut self, name: &str) -> Result<(), String> {
        load(&mut self.batch, self.archives, name)
    }

    /// The view and the click map of a town of `faction` with `buildings` as loaded (its counters
    /// 0): its pieces' DEFs, its outlines' zones and its faction's hall icons decoded first.
    ///
    /// # Errors
    /// No town table holds the faction, a part does not load.
    pub fn view(&mut self, shown: &TownShown) -> Result<(View, ClickMap), String> {
        let faction = self
            .table
            .faction(shown.faction)
            .ok_or_else(|| format!("no town table holds the faction {}", shown.faction))?;
        let defs: Vec<String> = faction
            .pieces
            .iter()
            .map(|p| format!("{}.def", p.def))
            .collect();
        for def in &defs {
            self.load(def)?;
        }
        if let Some(icons) = self
            .town
            .hall_icons
            .get(usize::from(shown.faction))
            .cloned()
        {
            self.load(&icons)?;
        }
        let view = {
            let frames = |def: &str| {
                let sprite = self.batch.sprite(&format!("{def}.def"))?;
                let group = sprite.def.groups.iter().find(|g| g.id == 0)?;
                u32::try_from(group.frames.len()).ok()
            };
            View::load(&self.table, shown.faction, shown.buildings(), &frames)
                .map_err(|e| e.to_string())?
        };
        for piece in view
            .pieces
            .iter()
            .filter(|p| p.shown && !p.outline.is_empty())
        {
            self.load(&hover::zone_name(&piece.outline))?;
        }
        let zones = |name: &str| match self.batch.picture(&name.to_ascii_uppercase())? {
            Pcx::Indexed(image) => Some(Zone {
                width: image.width,
                height: image.height,
                pixels: &image.pixels,
            }),
            Pcx::Rgb(_) => None,
        };
        let map = ClickMap::build(&view, &zones)?;
        Ok((view, map))
    }

    /// The canvas of each piece's DEF of the town of `faction` (E24 M7 T4c2: a build's show's
    /// rectangle), by the DEF's name without the extension, the DEFs decoded first.
    ///
    /// # Errors
    /// No town table holds the faction, a DEF does not load.
    pub fn sizes(&mut self, faction: u8) -> Result<BTreeMap<String, [i32; 2]>, String> {
        let defs: Vec<String> = self
            .table
            .faction(faction)
            .ok_or_else(|| format!("no town table holds the faction {faction}"))?
            .pieces
            .iter()
            .map(|p| p.def.clone())
            .collect();
        let mut sizes = BTreeMap::new();
        for def in defs {
            let name = format!("{def}.def");
            self.load(&name)?;
            let sprite = self
                .batch
                .sprite(&name.to_ascii_uppercase())
                .ok_or_else(|| format!("{name}: not decoded"))?;
            let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
            sizes.insert(def, [side(sprite.def.width), side(sprite.def.height)]);
        }
        Ok(sizes)
    }

    /// The hall over the screen and a building's dialog over it (E24 M7 T4c2), with the kingdom's
    /// resource bar's draws `kingdom` and since E24 M7's leftovers (design-m7 §7.82) the bar's box
    /// over them (the town `shown`'s: it has no picture), without the cursor; none while the hall
    /// is closed. `last` is kept for the next call.
    ///
    /// # Errors
    /// A part does not load.
    pub fn compose_hall(
        &mut self,
        screen: &Screen<'_>,
        (shown, kingdom): (&TownShown, &[h3_ui::ui::Draw]),
        last: &mut Option<Pixels>,
    ) -> Result<Option<Pixels>, String> {
        let Some((hall, build)) = screen.hall_open() else {
            return Ok(None);
        };
        let boxed = self.boxes(screen, shown, &|_| None)?;
        let players = &self.town.player_palette;
        let draws = hall
            .dialog
            .draws(&hall.shown, players)
            .into_iter()
            .chain(kingdom.iter().cloned())
            .chain(build.iter().flat_map(|b| b.dialog.draws(&b.shown, players)))
            .chain(
                boxed
                    .iter()
                    .flat_map(|(dialog, state)| dialog.draws(state, &self.layout.player_palette)),
            );
        let scene = Scene {
            draws: draws.map(Draw::Dialog).collect(),
            view: None,
            cycles: Vec::new(),
            flags: String::new(),
            bugs: Bugs::Original,
        };
        for name in batch::names(&scene) {
            self.load(&name)?;
        }
        let pixels = compose(&scene, &self.batch, SCREEN).map_err(|e| e.to_string())?;
        *last = Some(pixels.clone());
        Ok(Some(pixels))
    }

    /// The fort's window or the guild over the screen (E24 M7 T5c2), with the kingdom's resource
    /// bar's draws `kingdom`, the guild's box over them (its picture's town `shown`'s) and the
    /// host's window `over` (a hire's recruit dialog), without the cursor; none while neither is
    /// open. `last` is kept for the next call.
    ///
    /// # Errors
    /// A part does not load.
    pub fn compose_window(
        &mut self,
        screen: &Screen<'_>,
        (shown, kingdom, over): (&TownShown, &[h3_ui::ui::Draw], &[h3_ui::ui::Draw]),
        last: &mut Option<Pixels>,
    ) -> Result<Option<Pixels>, String> {
        let Some(window) = screen.window_open().filter(|w| w.whole) else {
            return Ok(None);
        };
        let boxed = self.boxes(screen, shown, &|_| None)?;
        let draws = window
            .dialog
            .draws(window.shown, &self.town.player_palette)
            .into_iter()
            .chain(kingdom.iter().cloned())
            .chain(
                boxed
                    .iter()
                    .flat_map(|(dialog, state)| dialog.draws(state, &self.layout.player_palette)),
            )
            .chain(over.iter().cloned());
        let scene = Scene {
            draws: draws.map(Draw::Dialog).collect(),
            view: None,
            cycles: Vec::new(),
            flags: String::new(),
            bugs: Bugs::Original,
        };
        for name in batch::names(&scene) {
            self.load(&name)?;
        }
        let pixels = compose(&scene, &self.batch, SCREEN).map_err(|e| e.to_string())?;
        *last = Some(pixels.clone());
        Ok(Some(pixels))
    }

    /// The buttons of the OK box or the question over `screen` (E24 M7 T9: its OK, or its Yes and
    /// No, for [`Screen::give_box`]) and its picture's frame (E24 L12, [`Screen::give_help`]), laid out
    /// as it draws over the facts `shown`; none without a box.
    ///
    /// # Errors
    /// The box does not lay out.
    pub fn popup_buttons(
        &mut self,
        screen: &Screen<'_>,
        shown: &TownShown,
    ) -> Result<(Vec<BoxButton>, Option<[i32; 4]>), String> {
        let Some(popup) = &screen.popup else {
            return Ok((Vec::new(), None));
        };
        let (dialog, state) = self.popup(popup, shown, &|_| None)?;
        let laid = MessageBox {
            dialog,
            shown: state,
        };
        let picture = laid.frames().next().map(|(_, frame)| frame);
        let dialog = laid.dialog;
        let [left, top] = dialog.place;
        let placed = |item: &Item| match item {
            Item::Button(button) => item.area().map(|([x, y], [w, h])| {
                let at = [left + x, top + y];
                (button.id, [at[0], at[1], at[0] + w, at[1] + h])
            }),
            _ => None,
        };
        Ok((dialog.items.iter().filter_map(placed).collect(), picture))
    }

    /// The frame count of each group of the DEF `def` (a creature's: E24 M7 T5c2, the fort's
    /// rows' and a hire's cards' steps), decoded first.
    ///
    /// # Errors
    /// The DEF does not load.
    pub fn groups(&mut self, def: &str) -> Result<BTreeMap<u32, u32>, String> {
        self.load(def)?;
        let sprite = self
            .batch
            .sprite(&def.to_ascii_uppercase())
            .ok_or_else(|| format!("{def}: not decoded"))?;
        Ok(sprite
            .def
            .groups
            .iter()
            .map(|g| (g.id, u32::try_from(g.frames.len()).unwrap_or(0)))
            .collect())
    }

    /// The faction's music (`town_music_names` 0x6436BC), empty for a faction the tables lack.
    #[must_use]
    pub fn music(&self, faction: u8) -> &str {
        self.table.faction(faction).map_or("", |f| f.music.as_str())
    }

    /// `screen` composed over the facts of the town it shows (`shown`, its quick views by the
    /// list's place `quick`), the resource bar's `bar` draws over the panel, without the cursor: a
    /// switch's fade out the screen `last` composed before it faded; else the view's last draw, the
    /// panel of the town (the list as the screen shows it) with the screen's state over it, the
    /// resource bar, a box over them, the fade in. `last` is kept for the next call.
    ///
    /// # Errors
    /// A part does not load, a popup's parts are not in the facts.
    pub fn compose(
        &mut self,
        screen: &Screen<'_>,
        (shown, quick): (&TownShown, &dyn Fn(usize) -> Option<QuickView>),
        (bar, window): (&[h3_ui::ui::Draw], &[h3_ui::ui::Draw]),
        last: &mut Option<Pixels>,
    ) -> Result<Pixels, String> {
        if let (Some(shift), Some(old)) = (screen.fading_out(), last.as_ref()) {
            let mut pixels = old.clone();
            h3_view::shell::start::faded(old, &mut pixels, shift);
            return Ok(pixels);
        }
        // The panel of the town the screen shows, the list as it stands
        // (`town_screen_list_update`), then the screen's state over it (the status bar's text, a
        // pressed button, the bars' selection, a switch's arrows).
        let mut now = shown.panel.facts();
        (now.list.top, now.list.place) = screen.list();
        let (dialog, mut state) = panel::panel(&self.town, &now, self.texts);
        screen.over(&mut state);
        let boxed = self.boxes(screen, shown, quick)?;
        // The model's window over the town screen (E24 M7 T6a3: the Blacksmith's), under its box.
        let over = screen.window_open().filter(|w| !w.whole);
        let draws = screen
            .view()
            .iter()
            .cloned()
            .chain(dialog.draws(&state, &self.town.player_palette))
            .chain(bar.iter().cloned())
            .chain(
                over.iter()
                    .flat_map(|w| w.dialog.draws(w.shown, &self.town.player_palette)),
            )
            .chain(
                boxed
                    .iter()
                    .flat_map(|(dialog, state)| dialog.draws(state, &self.layout.player_palette)),
            )
            // The window over the screen (E24 M7 T3b: the split and creature dialogs), the host's.
            .chain(window.iter().cloned());
        let scene = Scene {
            draws: draws.map(Draw::Dialog).collect(),
            view: None,
            cycles: Vec::new(),
            flags: String::new(),
            bugs: Bugs::Original,
        };
        for name in batch::names(&scene) {
            self.load(&name)?;
        }
        let mut pixels = compose(&scene, &self.batch, SCREEN).map_err(|e| e.to_string())?;
        // A build's show (E24 M7 T4c2): its rectangle blended over the screen as the show found it.
        match screen.display() {
            Display::Whole => self.saved = None,
            Display::Blend { rect, eighths } => {
                let saved = match self.saved.take().or_else(|| last.clone()) {
                    Some(saved) => saved,
                    None => pixels.clone(),
                };
                let mut shown = saved.clone();
                shown.dissolve_rect(&pixels, rect.map(i64::from), eighths);
                self.saved = Some(saved);
                pixels = shown;
            }
        }
        *last = Some(pixels.clone());
        if let Some(shift) = screen.fade().filter(|&s| s > 0) {
            let from = pixels.clone();
            h3_view::shell::start::faded(&from, &mut pixels, shift);
        }
        Ok(pixels)
    }

    /// The cursor `screen` shows and where (its x as the original draws it): none during a fade,
    /// a switch, a held box (`popup_run_held` hides the mouse), a held creature dialog (E24 M7
    /// T6a3: a creature type's over the Transformer; T6d3: a bar's stack's) or a bar's hero's held
    /// quick view (T6d3), the hall's slot's popup (E24 M7 T8, R2-2); a message box's own over an
    /// OK box; else the busy or the arrow frame of
    /// `cradvntr.def`.
    #[must_use]
    pub fn cursor(&self, screen: &Screen<'_>) -> Option<(&Cursor, [i32; 2])> {
        let at = screen.cursor.at;
        if screen.fade().is_some_and(|s| s > 0)
            || screen.fading_out().is_some()
            || screen.switching()
            || screen.popup.as_ref().is_some_and(|p| p.held)
            || screen.described().is_some()
            || screen.hall_held()
            || matches!(
                screen.window(),
                Some(sequence::Window::Held | sequence::Window::Quick)
            )
        {
            return None;
        }
        if screen.cursor.kind == sequence::DEFAULT {
            return Some((&self.boxed[usize::from(screen.cursor.frame == 1)], at));
        }
        let frame = usize::from(screen.cursor.frame == sequence::BUSY);
        Some((&self.cursors[frame], at))
    }

    /// The box over `screen` laid out ([`Self::popup`]), then its picture's text held over it (E24 L12,
    /// `Screen::described`).
    fn boxes(
        &mut self,
        screen: &Screen<'_>,
        shown: &TownShown,
        quick: &dyn Fn(usize) -> Option<QuickView>,
    ) -> Result<Vec<(Dialog, h3_ui::ui::Shown)>, String> {
        let popups = screen.popup.iter().chain(screen.described());
        popups
            .map(|popup| self.popup(popup, shown, quick))
            .collect()
    }

    /// The popup `popup` laid out over the town of `shown` (a message box of style 4 while held,
    /// else 1: its text, its picture with the DEF's size (a creature's portrait or since E24 M7
    /// T3a2 another type's, `finds::picture`, or a building's hall icon captioned with its name),
    /// framed in the viewer's colours, placed as its press asks, its OK pressed while Enter is
    /// down; a town's quick view by its place
    /// (`quick`); a dwelling's popup of the town's creature with its count available.
    fn popup(
        &mut self,
        popup: &Popup,
        shown: &TownShown,
        quick: &dyn Fn(usize) -> Option<QuickView>,
    ) -> Result<(Dialog, h3_ui::ui::Shown), String> {
        match &popup.shows {
            Shows::Message { text, picture, at } => {
                let boxed = self.message(popup, text, (*picture, shown.faction), *at)?;
                Ok((boxed.dialog, boxed.shown))
            }
            // A question (E24 M7 T5c2, the spell book's offer): Yes and No, centred.
            Shows::Ask { text, picture, no } => {
                let mut boxed = self.message(popup, text, (*picture, shown.faction), [-1, -1])?;
                let mut press = |id: u16| {
                    let state = boxed.shown.state(id);
                    boxed.shown.states.insert(
                        id,
                        State {
                            pressed: true,
                            ..state
                        },
                    );
                };
                if popup.ok {
                    press(message::YES);
                }
                if *no {
                    press(message::NO);
                }
                Ok((boxed.dialog, boxed.shown))
            }
            Shows::Quick(place) => {
                let view = quick(*place)
                    .ok_or_else(|| format!("no quick view of the list's town {place}"))?;
                let state = quick::shown(&self.tables.status, &view, self.texts);
                Ok((self.town.quick_view.clone(), state))
            }
            Shows::Dwelling(index) => {
                let creature = shown
                    .creatures
                    .at(*index)
                    .ok_or_else(|| format!("no creature at the index {index}"))?;
                let available = shown.recruits.get(usize::from(*index)).copied();
                let available = available.ok_or("no creatures available kept")?;
                Ok(dwelling::popup(
                    &self.town.dwelling,
                    creature,
                    available,
                    0,
                    self.texts,
                ))
            }
        }
    }

    /// The message box of `popup`, its picture in the town of `faction`.
    fn message(
        &mut self,
        popup: &Popup,
        text: &str,
        (picture, faction): (Option<Shown>, u8),
        at: [i32; 2],
    ) -> Result<MessageBox, String> {
        let picture = match picture {
            Some(Shown::Creature(creature)) => {
                let subtype = i32::try_from(creature).unwrap_or(i32::MAX);
                let shown =
                    finds::picture(&self.tables.finds, self.texts, finds::CREATURE, subtype)
                        .ok_or("no creature's picture")?;
                Some(self.sized(shown.def, shown.frame, shown.caption)?)
            }
            // The visit's boxes' (E24 M7 T3a2): a primary skill's, the experience's.
            Some(Shown::Of(kind, subtype)) => {
                let shown = finds::picture(&self.tables.finds, self.texts, kind, subtype)
                    .ok_or_else(|| format!("no picture of type {kind}"))?;
                Some(self.sized(shown.def, shown.frame, shown.caption)?)
            }
            Some(Shown::Building(building)) => {
                let def = self
                    .town
                    .hall_icons
                    .get(usize::from(faction))
                    .ok_or("no hall icons of the faction")?
                    .clone();
                let name = describe::name(faction, building, self.texts);
                Some(self.sized(def, u32::from(building), name)?)
            }
            None => None,
        };
        let layout = self.layout;
        let font = |name: &str| {
            self.batch
                .font(&name.to_ascii_uppercase())
                .ok_or_else(|| format!("{name}: not decoded"))
        };
        let fonts = (
            font(&layout.message.font)?,
            font(&layout.message.caption_font)?,
        );
        let style = match (&popup.shows, popup.held) {
            (Shows::Ask { .. }, _) => Style::OkCancel,
            (_, true) => Style::Popup,
            (_, false) => Style::Ok,
        };
        let mut boxed = message::layout(
            &layout.message,
            fonts,
            text,
            style,
            picture.as_ref(),
            (0, Bugs::Original),
        );
        boxed.place_at(at);
        if popup.ok && !matches!(popup.shows, Shows::Ask { .. }) {
            let state = boxed.shown.state(message::OK);
            boxed.shown.states.insert(
                message::OK,
                State {
                    pressed: true,
                    ..state
                },
            );
        }
        Ok(boxed)
    }

    /// A box's picture `def` at `frame` captioned `caption`, its size the DEF's.
    fn sized(&mut self, def: String, frame: u32, caption: String) -> Result<Picture, String> {
        self.load(&def)?;
        let sprite = self
            .batch
            .sprite(&def.to_ascii_uppercase())
            .ok_or_else(|| format!("{def}: not decoded"))?;
        let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
        Ok(Picture {
            size: [side(sprite.def.width), side(sprite.def.height)],
            def,
            frame,
            caption,
        })
    }
}

/// The palette a flashed outline takes its colour from (E24 M7 T4c2).
const GAME_PALETTE: &str = "GAME.PAL";

/// The part `name` decoded into `batch` from `archives`, if it is not yet; a flashed outline
/// (E24 M7 T4c2, `town::flashed`) made of its outline and `game.pal`.
fn load(batch: &mut Batch, archives: &[LodArchive<'_>], name: &str) -> Result<(), String> {
    let name = name.to_ascii_uppercase();
    if batch.sprite(&name).is_some()
        || batch.picture(&name).is_some()
        || batch.font(&name).is_some()
        || batch.palette(&name).is_some()
    {
        return Ok(());
    }
    if let Some((outline, entry)) = town_view::flashed_of(&name) {
        load(batch, archives, &outline)?;
        load(batch, archives, GAME_PALETTE)?;
        let flashed = batch
            .picture(&outline)
            .zip(batch.palette(GAME_PALETTE))
            .and_then(|(picture, game)| town_view::flash_picture(picture, game, entry))
            .ok_or_else(|| format!("{outline}: no palette to flash"))?;
        batch.add_picture(&name, flashed);
        return Ok(());
    }
    let (_, data) = files::find(archives, &name)?.ok_or(format!("{name}: in no archive"))?;
    batch.add(&name, &data).map_err(|e| e.to_string())
}
