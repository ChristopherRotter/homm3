//! The adventure screen's layout as data (E24 M1 T2; ADR-0020 point 3: the frame size and every
//! layout are data, never literals in code): `clients/map/layouts/adventure.toml` at the native
//! resolution (`docs/epics/E24-design.md` §1.1, §1.2, §1.9). An HD layout is another file of the
//! same format: the view's place, its clip and its loops are the immediates an HD layout
//! changes (§1.2). The panels come with M3: the dialog and the resource bar since T2a (§4.1, in
//! `h3_ui::ui`'s format), the status window's panels of a hero and a town since T5b1 (§4.8). The
//! format is *provisional* until the M3 review.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use h3_ui::message::MessageLayout;
use h3_ui::ui::{Dialog, Draw, Item};
use serde::Deserialize;

use crate::levels::LevelUpLayout;

/// The adventure screen's layout.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdventureLayout {
    /// The frame's width and height (800 × 600).
    pub frame: [u32; 2],
    /// The frame's picture (`AdvMap.pcx`), drawn opaque at (0, 0) before the view, its palette's
    /// entries 224–255 the viewing player's colours (adventure_full_update 0x417420, §1.9).
    pub picture: String,
    /// The palette of the players' colours (`PLAYERS.PAL`): the picture takes the viewing
    /// player's 32 entries from 32 × its colour (0x5FFE20).
    pub player_palette: String,
    /// The map's view.
    pub view: View,
    /// The view's scroll (E24 M2 T2, design §3.4).
    pub scroll: Scroll,
    /// The adventure cursor (E24 M2 T2, design §3.4).
    pub cursor: CursorArt,
    /// The adventure screen's dialog (E24 M3 T2a, design §4.1: `adventure_dialog_create`
    /// 0x401510), its items in the executable's order.
    pub dialog: Dialog,
    /// The resource bar's panel (`resource_bar_create` 0x558BA0).
    pub resource_bar: Dialog,
    /// The status window's panel of the date (E24 M3 T5b2, design §4.9: 0x450DD0).
    pub status_date: Dialog,
    /// The status window's panel of the kingdom (0x452B80).
    pub status_kingdom: Dialog,
    /// The status window's panel of a hero (E24 M3 T5b1, design §4.8: 0x451AB0).
    pub status_hero: Dialog,
    /// The status window's panel of a town (0x4521F0).
    pub status_town: Dialog,
    /// The status window's panel of another player's turn (E24 M4 T1b2, design §5.1, §5.2:
    /// 0x453250; its items 2190 to 2193, the original's ids).
    pub status_other: Dialog,
    /// The status window's panel of a resource found (E24 M4 T2a2, design §5.3:
    /// `status_resource_create` 0x451220; its items 2000, 2100, 2103 and 2102, the original's).
    pub status_found: Dialog,
    /// What the panels' logic needs of the dialog (E24 M3 T2a).
    pub panels: Panels,
    /// The message box's assets and fonts (E24 M4 T1a, design §5.1: End Turn's question, the
    /// week's and the month's message; E17 design §7.19), the battle's `[message]` less its
    /// pictures.
    pub message: MessageLayout,
    /// A level-up's dialog (E24 M4 T2c, design §5.5: `level_up_dialog` 0x4F8880): its items
    /// without an offer and those one or two add.
    pub level_up: LevelUpLayout,
    /// The loading screen a new game's artifact asks its combination's question over (E24 M6 T9,
    /// design §6.48).
    pub loading: Loading,
    /// The creature dialog's assets and fonts (E24 M6 T1b1, design §6.1: `creature_dialog_create`
    /// 0x5F3B50), the battle's `[stats]` with the map's Dismiss and Upgrade.
    pub stats: h3_ui::stats::StatsLayout,
    /// The split dialog's assets, fonts and bar (E24 M6 T1b2, design §6.2: `split_dialog_create`
    /// 0x449790).
    pub split: h3_ui::split::SplitLayout,
    /// The army dialog's assets and fonts (E24 M6 T1c1, design §6.3: `garrison_dialog_create`
    /// 0x5CE830, `army_full_dialog_create` 0x5D0B40).
    pub army: crate::army::ArmyLayout,
    /// The recruit dialog's assets, fonts and bar (E24 M6 T2a, design §6.4: the hire dialog's
    /// window 0x54E850).
    pub recruit: h3_ui::recruit::RecruitLayout,
    /// The hero screen's assets and fonts (E24 M6 T3b1, design §6.6: `sub_4DE710`, the window
    /// `hero_screen_show` 0x4E1800 builds).
    pub hero: crate::hero::HeroLayout,
    /// A hero's quick view (E24 M6 T3b2b2, design §6.9: `hero_displayed_army` 0x52EAD0 at level
    /// 2, held at (420, 370) by the hero screen's kingdom list): the status window's hero's parts
    /// at its own places ([`crate::status::hero_quick_view`]).
    pub hero_quick_view: Dialog,
    /// A wandering monster's popup's items over its frame (E24 M6 T9, design §6.58:
    /// `monster_quick_view_create` 0x52F8C0, [`crate::popup::monster`]).
    pub monster_quick_view: Dialog,
    /// A town's quick view, the town screen's layout's (E24 L3: a right press's popup of a town
    /// and, made of it, a map garrison's, [`crate::popup::towns`]); none where the caller read no
    /// town's layout.
    #[serde(skip)]
    pub town_quick_view: Option<Dialog>,
    /// The meeting's exchange screen's assets and fonts (E24 M6 T4b1, design §6.16:
    /// `swap_screen_create` 0x5AAA80).
    pub meeting: crate::meeting::MeetingLayout,
    /// The spell book (E24 M6 T5c1, design-m6 §6.21: `spell_book_dialog` 0x59BDF0, the battle's
    /// `[book]`), made ready by [`h3_ui::book::BookLayout::checked`].
    pub book: h3_ui::book::BookLayout,
    /// Town Portal's town list from Advanced (E24 M6 T5e part B, design-m6 §6.28:
    /// `town_gate_dialog_create` 0x5C1AB0, shared with the town screen's Castle Gate).
    pub town_gate: h3_ui::town_gate::GateLayout,
    /// The quest log (E24 L9, `docs/epics/E24-design-last.md` §9.90: `quest_log_create` 0x52D8C0).
    pub quest_log: h3_ui::quest_log::QuestLogLayout,
    /// A Shipyard's boat dialog (E24 M6 T6a, design-m6 §6.31: `shipyard_dialog_create` 0x5D1EF0,
    /// shared with the town screen's Shipyard).
    pub shipyard: h3_ui::shipyard::ShipyardLayout,
    /// A University's dialog (E24 M6 T6b, design-m6 §6.32: `university_dialog` 0x5EF500, shared
    /// with the town screen's Magic University).
    pub university: h3_ui::university::UniversityLayout,
    /// The tavern dialog (E24 M6 T6c1b, design-m6 §6.34: `tavern_dialog_create` 0x5D70B0, shared
    /// with the town screen's Tavern).
    pub tavern: h3_ui::tavern::TavernLayout,
    /// The market window (E24 M6 T6d1, design-m6 §6.37: `market_window_run` 0x5EA130, its screens
    /// 0 and 1, since E24 M6 T6d2 screen 4, §6.38; shared with the town screen's Marketplace and
    /// Freelancer's Guild).
    pub market: h3_ui::market::MarketLayout,
    /// A Hill Fort's window (E24 M6 T6e, design-m6 §6.41: `hill_fort_dialog_create` 0x4E75F0).
    pub hill_fort: h3_ui::hill_fort::HillFortLayout,
    /// The Kingdom Overview (E24 L10, design-last §9.101: `kingdom_overview_open` 0x51E8D0).
    pub overview: crate::overview::OverviewLayout,
    /// The Altar of Sacrifice's window (E24 M6 T6f, design-m6 §6.43: `altar_dialog_create`
    /// 0x55FDD0).
    pub altar: crate::altar::AltarLayout,
    /// The view of the world (E24 M6 T6g, design-m6 §6.46: `view_world_run` 0x5FBF90).
    pub world: crate::world::WorldLayout,
    /// The Adventure Options window (E24 L8, design-last §9.80: `adventure_options_run` 0x41AB00).
    pub adventure_options: crate::adventure_options::OptionsLayout,
    /// The dig's sounds (E24 L8, design-last §9.81: `hero_dig` 0x40EC90).
    pub dig: crate::adventure_options::DigSounds,
    /// The puzzle map (E24 L8, design-last §9.82: `puzzle_map_show` 0x41A7F0).
    pub puzzle: crate::puzzle::PuzzleLayout,
    /// The chat edit over the status bar (E24 M8 T5b2c4b, design-m8 §8.30: `chat_edit_create`
    /// 0x5541A0 at 0x401FEA, the adventure dialog's item 38): its box, font, colour and alignment;
    /// its picture the status bar's (`AdRollvr.pcx`). None: no edit drawn.
    #[serde(default)]
    pub chat_edit: Option<h3_ui::ui::Label>,
    /// Every archive entry name the file holds, upper-cased ([`files`]).
    #[serde(skip)]
    files: BTreeSet<String>,
}

/// The loading screen as a new game's artifact bonus completes a combination (`loading_screen_open`
/// 0x4ED350, `load_progress_step` 0x4ED2A0; the shell's own look, `h3_view::shell::play`): the
/// question of `new_game_heroes` 0x4C03AC stands over it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loading {
    /// The picture copied whole to (0, 0): `loadbar.pcx`.
    pub picture: String,
    /// The bar's pieces: `loadprog.def`, frame *i* the *i*-th piece.
    pub bar: String,
    /// The first piece's corner: (395, 548).
    pub at: [i32; 2],
    /// From a piece to the next: 18.
    pub step: i32,
    /// The pieces drawn as the bonus is given: 9 on every map (two steps of `new_game_start`, one
    /// after the tiles, six of `map_objects_check` 0x504470; recorded).
    pub asked: u32,
    /// The bar's most: 20.
    pub full: u32,
}

impl Loading {
    /// The bar's first `count` pieces.
    #[must_use]
    pub fn pieces(&self, count: u32) -> Vec<Draw> {
        let [x, y] = self.at;
        (0..count.min(self.full))
            .zip((x..).step_by(usize::try_from(self.step.max(1)).unwrap_or(1)))
            .map(|(frame, x)| Draw::Button {
                def: self.bar.clone(),
                frame,
                x,
                y,
                mirrored: false,
                player: None,
            })
            .collect()
    }
}

/// What the panels' logic needs of the dialog's items (E24 M3 T2a, design §4.1).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Panels {
    /// The items drawn in the viewer's colours (0x403F60: the buttons 3 to 12; the resource
    /// bar's picture, 0x558C99, is the resource bar's own).
    pub coloured: Vec<u16>,
    /// The underground button's DEF on the surface and underground (0x65F22C).
    pub underground: [String; 2],
    /// Sleep's DEF while the hero is awake and asleep (0x65F238).
    pub sleep: [String; 2],
    /// The buttons a computer player's turn disables (E24 M4 T1b2, design §5.2:
    /// `covered_view_redraw` 0x4CA5B0, sleep, move hero, cast a spell and End Turn).
    pub computer: Vec<u16>,
    /// The shield a computer player's turn draws in the minimap's area from its corner
    /// (`aishield.pcx`, `ai_shield_draw` 0x4CA780; E24 M4 T1b2).
    pub shield: String,
}

/// The view's scroll (`view_scroll` 0x4195C0, `edge_scroll` 0x419820; design §3.4).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scroll {
    /// The view's tile the map's first and last column and row stop at (9, 8, the view's middle
    /// of 19 by 17): the view's corner stays within −9 to the map's width less 10 and −8 to its
    /// height less 9.
    pub middle: [i32; 2],
    /// The edge zones: the view scrolls while the pointer lies within this many pixels of a side
    /// of the frame (16, MCL-Q6's answer; the original's are 16, 14, 16 and 15 pixels wide,
    /// reproduced under `Bugs::Original` only).
    pub edge: i32,
}

/// The adventure cursor (the mouse manager's type 1: `cursor_defs` 0x67FF38; design §3.4).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CursorArt {
    /// Its DEF (`cradvntr.def`).
    pub def: String,
    /// The pointer's frame (0).
    pub arrow: u32,
    /// The first edge cursor's frame (32): the scroll's eight directions from north clockwise.
    pub edges: u32,
    /// Its frames' hot spots (`cursor_hot_spots` 0x67FF50 + (144 + frame) × 8): the canvas's
    /// corner is the mouse less its frame's.
    pub hot: Vec<[i32; 2]>,
    /// The default cursor's DEF (the mouse manager's type 0, `crdeflt.def`: a message box's,
    /// `mouse_set_cursor(0, 0)` at 0x4F74AC; E24 M4 T1a).
    pub default_def: String,
    /// Its frame 0's hot spot (0x67FF50's first entry).
    pub default_hot: [i32; 2],
    /// The default cursor's frame a computer player's turn sets at its start (E24 M4 T1b2,
    /// design §5.1: `mouse_set_cursor(2, 0)` at 0x4C74FE).
    pub busy: u32,
    /// The default cursor's frame the spell book leaves at its close (E24 M4 T2d3, design §5.8:
    /// 1, over its place; *provisional*, the book is M5's), until the cast ends.
    pub book: u32,
    /// The combat cursor's DEF (the mouse manager's type 2, `crcombat.def`; E24 M4 T5b2, design
    /// §5.21): a battle's switch sets it at the black before the battle's fade in.
    pub battle_def: String,
    /// The frame `battle_start` 0x462A20 sets (6).
    pub battle_frame: u32,
    /// Its hot spot (0x67FF50's).
    pub battle_hot: [i32; 2],
    /// The DEF of an artifact held on the cursor (the mouse manager's type 4, `artifact.def`;
    /// E24 M6 T3c2b2): its frame the artifact's number.
    pub artifact_def: String,
    /// Every frame's hot spot (0x67FF50 + (4 × 144 + frame) × 8: (22, 22) each, read): the
    /// 44-pixel picture centred on the mouse.
    pub artifact_hot: [i32; 2],
}

/// The scroll's directions, one edge cursor each.
pub const DIRECTIONS: u32 = 8;

/// The map's view (§1.1, §1.2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// Where the view's tile (vx, vy) has its top-left corner (0, 8): the tile (vx + i, vy + j)
    /// has it at this plus (tile i, tile j).
    pub origin: [i32; 2],
    /// A tile's side (32).
    pub tile: i32,
    /// The columns i the passes draw, first and last (−1, 19).
    pub columns: [i32; 2],
    /// The rows j the passes draw, first and last (−1, 17).
    pub rows: [i32; 2],
    /// Every pass clips its pieces to this rectangle: left, top, right, bottom, the last two
    /// exclusive (8, 8, 600, 552).
    pub clip: [i32; 4],
    /// The corner gems, over everything else (0x40F2F0): group 0's frame of the viewing player,
    /// runs skipped, not mirrored.
    pub gems: Vec<Gem>,
}

/// One corner gem.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gem {
    /// Its DEF.
    pub def: String,
    /// Its canvas's top-left corner.
    pub at: [i32; 2],
}

/// The frames of a gem's DEF the view draws: one per player colour.
pub const GEM_FRAMES: usize = 8;

impl View {
    /// The top-left corner of the view's tile (vx + i, vy + j).
    #[must_use]
    pub fn place(&self, i: i32, j: i32) -> [i32; 2] {
        [
            self.origin[0].saturating_add(self.tile.saturating_mul(i)),
            self.origin[1].saturating_add(self.tile.saturating_mul(j)),
        ]
    }
}

impl AdventureLayout {
    /// Parses and checks a layout: the names with their extensions (every table's, by its keys:
    /// [`files`]), the loops and the clip in order, the clip inside the frame, a tile of at least
    /// one pixel.
    ///
    /// # Errors
    /// The parser's message, or the rule the layout breaks.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut layout: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        layout.dialog = layout.dialog.expanded();
        layout.resource_bar = layout.resource_bar.expanded();
        layout.status_date = layout.status_date.expanded();
        layout.status_kingdom = layout.status_kingdom.expanded();
        layout.status_hero = layout.status_hero.expanded();
        layout.status_town = layout.status_town.expanded();
        layout.status_other = layout.status_other.expanded();
        layout.status_found = layout.status_found.expanded();
        layout.hero_quick_view = layout.hero_quick_view.expanded();
        layout.monster_quick_view = layout.monster_quick_view.expanded();
        layout.world = layout.world.expanded();
        layout.book = layout.book.checked()?;
        layout.check()?;
        // The text parsed above: it is a table.
        let table = text.parse::<toml::Table>().unwrap_or_default();
        for (key, value) in &table {
            files(key, value, &mut layout.files)?;
        }
        Ok(layout)
    }

    fn check(&self) -> Result<(), String> {
        name(&self.picture, ".PCX")?;
        name(&self.player_palette, ".PAL")?;
        for gem in &self.view.gems {
            name(&gem.def, ".DEF")?;
        }
        self.world.check()?;
        name(&self.world.symbols, ".DEF")?;
        self.puzzle.check()?;
        let view = &self.view;
        let [left, top, right, bottom] = view.clip;
        let [width, height] = self.frame.map(i64::from);
        let inside = 0 <= left
            && left < right
            && i64::from(right) <= width
            && 0 <= top
            && top < bottom
            && i64::from(bottom) <= height;
        if !inside {
            return Err(format!(
                "the view's clip {:?} is not inside the frame",
                view.clip
            ));
        }
        if view.columns[0] > view.columns[1] || view.rows[0] > view.rows[1] {
            return Err("the view's columns or rows run backwards".to_string());
        }
        if view.tile < 1 {
            return Err(format!("a tile of {} pixels", view.tile));
        }
        name(&self.cursor.def, ".DEF")?;
        name(&self.cursor.default_def, ".DEF")?;
        let frames = u32::try_from(self.cursor.hot.len()).unwrap_or(u32::MAX);
        let edges = self.cursor.edges.saturating_add(DIRECTIONS);
        if self.cursor.arrow >= frames || edges > frames {
            return Err(format!(
                "the cursor's hot spots end at frame {frames}: the arrow {} or the edges {} to {} \
                 lie past them",
                self.cursor.arrow,
                self.cursor.edges,
                edges.saturating_sub(1)
            ));
        }
        let edge = i64::from(self.scroll.edge);
        if edge < 1 || 2 * edge > width.min(height) {
            return Err(format!(
                "edge zones of {} pixels in a frame of {:?}",
                self.scroll.edge, self.frame
            ));
        }
        for (named, ext) in self.dialog_names() {
            name(named, ext)?;
        }
        Ok(())
    }

    /// Every name the dialog, the resource bar, the status window's panels, the panels' data, the
    /// message box and the level-up's dialog mention, with the extension each must have.
    fn dialog_names(&self) -> Vec<(&str, &'static str)> {
        let items = self
            .dialog
            .items
            .iter()
            .chain(&self.resource_bar.items)
            .chain(&self.status_date.items)
            .chain(&self.status_kingdom.items)
            .chain(&self.status_hero.items)
            .chain(&self.status_town.items)
            .chain(&self.status_other.items)
            .chain(&self.status_found.items)
            .chain(&self.level_up.dialog.items)
            .chain(&self.level_up.two)
            .chain(&self.level_up.one)
            .chain(&self.world.dialog.items)
            .chain(&self.adventure_options.dialog.items)
            .chain(&self.puzzle.dialog.items);
        let mut out = Vec::new();
        for item in items {
            match item {
                Item::Picture(p) => out.push((p.picture.as_str(), ".PCX")),
                Item::Button(b) => out.push((b.def.as_str(), ".DEF")),
                Item::Text(t) => {
                    out.extend([(t.picture.as_str(), ".PCX"), (t.font.as_str(), ".FNT")]);
                    out.push((t.font_palette.as_str(), ".PAL"));
                }
                Item::Def(d) => out.extend(d.def.as_deref().map(|d| (d, ".DEF"))),
                Item::Label(l) => {
                    out.extend([(l.font.as_str(), ".FNT"), (l.font_palette.as_str(), ".PAL")]);
                }
                Item::Area(_) => {}
            }
        }
        let panels = &self.panels;
        out.extend(
            panels
                .underground
                .iter()
                .chain(&panels.sleep)
                .map(|d| (d.as_str(), ".DEF")),
        );
        out.push((panels.shield.as_str(), ".PCX"));
        // Town Portal's town list (E24 M6 T5e part B).
        let g = &self.town_gate;
        out.extend([
            (g.picture.as_str(), ".PCX"),
            (g.selection.as_str(), ".PCX"),
            (g.title_font.as_str(), ".FNT"),
            (g.font.as_str(), ".FNT"),
            (g.font_palette.as_str(), ".PAL"),
            (g.spell.as_str(), ".DEF"),
            (g.building.as_str(), ".DEF"),
            (g.bar.def.as_str(), ".DEF"),
            (g.bar.track.as_str(), ".PCX"),
            (g.ok.as_str(), ".DEF"),
            (g.cancel.as_str(), ".DEF"),
        ]);
        // The quest log (E24 L9).
        let q = &self.quest_log;
        out.extend([
            (q.picture.as_str(), ".PCX"),
            (q.font.as_str(), ".FNT"),
            (q.font_palette.as_str(), ".PAL"),
            (q.bar.def.as_str(), ".DEF"),
            (q.bar.track.as_str(), ".PCX"),
            (q.ok.as_str(), ".DEF"),
        ]);
        // A Shipyard's boat dialog (E24 M6 T6a), its boats by faction.
        let s = &self.shipyard;
        out.extend([
            (s.picture.as_str(), ".PCX"),
            (s.backdrop.as_str(), ".PCX"),
            (s.title_font.as_str(), ".FNT"),
            (s.cost_font.as_str(), ".FNT"),
            (s.font.as_str(), ".FNT"),
            (s.font_palette.as_str(), ".PAL"),
            (s.resources.as_str(), ".DEF"),
            (s.status.as_str(), ".PCX"),
            (s.build.as_str(), ".DEF"),
            (s.cancel.as_str(), ".DEF"),
        ]);
        out.extend(
            (s.boats.iter())
                .filter(|b| !b.is_empty())
                .map(|b| (b.as_str(), ".DEF")),
        );
        // A University's dialog (E24 M6 T6b).
        let u = &self.university;
        out.extend([
            (u.background.as_str(), ".PCX"),
            (u.purchase.as_str(), ".PCX"),
            (u.building.as_str(), ".PCX"),
            (u.town_building.as_str(), ".DEF"),
            (u.title_font.as_str(), ".FNT"),
            (u.font.as_str(), ".FNT"),
            (u.font_palette.as_str(), ".PAL"),
            (u.skills.as_str(), ".DEF"),
            (u.bars.as_str(), ".DEF"),
            (u.resources.as_str(), ".DEF"),
            (u.ok_box.as_str(), ".PCX"),
            (u.buy_box.as_str(), ".PCX"),
            (u.ok.as_str(), ".DEF"),
            (u.buy.as_str(), ".DEF"),
            (u.cancel.as_str(), ".DEF"),
            (u.pictures.as_str(), ".DEF"),
        ]);
        // The tavern dialog (E24 M6 T6c1b); its clip is the host's (a video archive's).
        let t = &self.tavern;
        out.extend([
            (t.background.as_str(), ".PCX"),
            (t.description.as_str(), ".PCX"),
            (t.status.as_str(), ".PCX"),
            (t.frame.as_str(), ".PCX"),
            (t.title_font.as_str(), ".FNT"),
            (t.font.as_str(), ".FNT"),
            (t.font_palette.as_str(), ".PAL"),
            (t.recruit.as_str(), ".DEF"),
            (t.thieves.as_str(), ".DEF"),
            (t.cancel.as_str(), ".DEF"),
        ]);
        // The market window (E24 M6 T6d1): its screens 0 and 1; since T6d2 screen 4's; since
        // T6d3a screen 2's, T6d3b screen 3's.
        let k = &self.market;
        out.extend([
            (k.resources_background.as_str(), ".PCX"),
            (k.transfer_background.as_str(), ".PCX"),
            (k.title_font.as_str(), ".FNT"),
            (k.font.as_str(), ".FNT"),
            (k.font_palette.as_str(), ".PAL"),
            (k.resources.as_str(), ".DEF"),
            (k.flags.as_str(), ".DEF"),
            (k.frame.as_str(), ".PCX"),
            (k.recipient_frame.as_str(), ".PCX"),
            (k.trade.as_str(), ".DEF"),
            (k.max.as_str(), ".DEF"),
            (k.to_resources.as_str(), ".DEF"),
            (k.to_transfer.as_str(), ".DEF"),
            (k.to_artifacts.as_str(), ".DEF"),
            (k.to_creatures.as_str(), ".DEF"),
            (k.creatures_background.as_str(), ".PCX"),
            (k.portraits.as_str(), ".DEF"),
            (k.slot_frame.as_str(), ".PCX"),
            (k.artifacts_background.as_str(), ".PCX"),
            (k.artifacts.as_str(), ".DEF"),
            (k.to_sale.as_str(), ".DEF"),
            (k.sale_background.as_str(), ".PCX"),
            (k.sale_frame.as_str(), ".PCX"),
            (k.backpack_left.as_str(), ".DEF"),
            (k.backpack_right.as_str(), ".DEF"),
            (k.ok.as_str(), ".DEF"),
            (k.status.as_str(), ".PCX"),
            (k.bar.def.as_str(), ".DEF"),
            (k.bar.track.as_str(), ".PCX"),
        ]);
        // A Hill Fort's window (E24 M6 T6e).
        let h = &self.hill_fort;
        out.extend([
            (h.background.as_str(), ".PCX"),
            (h.status.as_str(), ".PCX"),
            (h.title_font.as_str(), ".FNT"),
            (h.count_font.as_str(), ".FNT"),
            (h.font.as_str(), ".FNT"),
            (h.font_palette.as_str(), ".PAL"),
            (h.creatures.as_str(), ".DEF"),
            (h.resources.as_str(), ".DEF"),
            (h.ok_box.as_str(), ".PCX"),
            (h.ok.as_str(), ".DEF"),
        ]);
        out.extend((h.rows.iter().chain(&h.all)).map(|b| (b.as_str(), ".DEF")));
        out.extend(self.overview.assets()); // The Kingdom Overview (E24 L10).
        // The Altar of Sacrifice's window (E24 M6 T6f).
        let a = &self.altar;
        out.extend([
            (a.artifacts_background.as_str(), ".PCX"),
            (a.artifacts_background_before.as_str(), ".PCX"),
            (a.creatures_background.as_str(), ".PCX"),
            (a.artifacts.as_str(), ".DEF"),
            (a.portraits.as_str(), ".DEF"),
            (a.left.as_str(), ".DEF"),
            (a.right.as_str(), ".DEF"),
            (a.from_backpack.as_str(), ".DEF"),
            (a.all.as_str(), ".DEF"),
            (a.to_creatures.as_str(), ".DEF"),
            (a.max.as_str(), ".DEF"),
            (a.all_creatures.as_str(), ".DEF"),
            (a.to_artifacts.as_str(), ".DEF"),
            (a.sacrifice.as_str(), ".DEF"),
            (a.done.as_str(), ".DEF"),
            (a.label_font.as_str(), ".FNT"),
            (a.font.as_str(), ".FNT"),
            (a.font_palette.as_str(), ".PAL"),
            (a.bar.def.as_str(), ".DEF"),
            (a.bar.track.as_str(), ".PCX"),
        ]);
        // The message box's (E24 M4 T1a).
        let m = &self.message;
        out.extend([
            (m.background.as_str(), ".PCX"),
            (m.frame.as_str(), ".DEF"),
            (m.button_back.as_str(), ".PCX"),
            (m.ok.as_str(), ".DEF"),
            (m.cancel.as_str(), ".DEF"),
            (m.font.as_str(), ".FNT"),
            (m.font_palette.as_str(), ".PAL"),
        ]);
        out
    }

    /// Every archive entry name the layout mentions, upper-cased, each once: the file's own (E24
    /// M6 T8, R7-7: the asset gate read a list by hand that T1's to T5's windows were left out
    /// of), so a new table's too.
    #[must_use]
    pub const fn names(&self) -> &BTreeSet<String> {
        &self.files
    }
}

/// The keys whose strings with a dot name no archive entry: a hint's text (a catalogue's key), the
/// tavern's clip (a video archive's), a window's and the dig's sounds (the sound archives': E24 L8,
/// [`WAVS`]).
const NOT_FILES: [&str; 4] = ["hint", "clip", WAVS[0], WAVS[1]];

/// The keys of the sounds, a WAV's name each.
const WAVS: [&str; 2] = ["sound", "found"];

/// The archive entry names of the layout's `value` under `key`, in every table and list below it,
/// upper-cased into `out`: a font's or a palette's by its key's end, any other string with a dot
/// (E24 M6 T8, R7-7).
///
/// # Errors
/// A font without its `.FNT`, a palette without its `.PAL`, another name neither a picture's nor
/// a DEF's.
fn files(key: &str, value: &toml::Value, out: &mut BTreeSet<String>) -> Result<(), String> {
    match value {
        toml::Value::Table(table) => table.iter().try_for_each(|(k, v)| files(k, v, out)),
        toml::Value::Array(list) => list.iter().try_for_each(|v| files(key, v, out)),
        toml::Value::String(file) => {
            if key.ends_with("font") {
                name(file, ".FNT")?;
            } else if key.ends_with("palette") {
                name(file, ".PAL")?;
            } else if NOT_FILES.contains(&key) || !file.contains('.') {
                return if WAVS.contains(&key) {
                    name(file, ".WAV")
                } else {
                    Ok(())
                };
            } else {
                name(file, ".PCX")
                    .or_else(|_| name(file, ".DEF"))
                    .map_err(|_| format!("`{file}` under `{key}` is not a .PCX or .DEF name"))?;
            }
            out.insert(file.to_ascii_uppercase());
            Ok(())
        }
        _ => Ok(()),
    }
}

/// A name with its extension (`ext` upper case, with the dot) and something before it.
fn name(name: &str, ext: &str) -> Result<(), String> {
    let upper = name.to_ascii_uppercase();
    if upper.len() <= ext.len() || !upper.ends_with(ext) {
        return Err(format!("`{name}` is not a {ext} name"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
