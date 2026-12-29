//! The texts of a right press's popups on the adventure screen (E24 L3;
//! `docs/epics/E24-design-last.md` §9.30): a tile's (`object_popup_text` 0x4137C0, read whole), the
//! panels' items' (`panel_right_click` 0x402E70 with `panel_hint_index` 0x402C50) and the status
//! window's (`adventure_click` 0x4097E0's end), each a box of style 4 (`message_box` 0x4F6570).
//!
//! - **A tile's** tells what its hint tells (the same tile, `hint_tile` 0x40AFB0, and the same
//!   facts, [`Hint`]) in lines of their own: an object's name, its bonus on the next line, then
//!   after a blank one its mark, its owner or its quest; a mine's parts and a bank's guards each
//!   on a line, every kind of the guards named with the size word of its count
//!   (`army_description_text` 0x40ABE0 with its argument set), without the hint's brackets. Land
//!   without an object gives its special ground's or its terrain's name and, where it can be dug,
//!   GENRLTXT 331; one not explored 62. A tile past the map's edge tells nothing: the click is dropped
//!   before (0x40A610), so the text's own case of it (GENRLTXT 111) never shows (recorded).
//! - **The place:** a tile's box has its corner on the pressed cell's, at (8, 8) or beyond, kept
//!   left of 600 and above 552 (0x415B25 to 0x415B70); a panel's item's ends at 592, its middle
//!   10 above the screen's (0x402F95 to 0x402FC7; recorded); the status window's is centred on the screen.
//!
//! Not modelled: the line of the tile's coordinates (0x415AAA), shown while the global 0x6989C8 is
//! set, which nothing in the executable sets.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::message::MessageBox;
use h3_ui::text::{Args, Catalogue};

use super::Stand;
use crate::hover::contents::{BANKS, SEER, creature, entry, named, quest_text};
use crate::hover::{BankMark, CLASSES, Hint, SIZES, Teach};

/// The catalogue's keys the popups' texts take beside the hints' (the families `map-help` and
/// `terrain-name` besides).
pub const KEYS: [&str; 6] = [
    "map.popup.unexplored",
    "map.popup.diggable",
    "map.popup.line",
    "map.popup.paragraph",
    "map.popup.and",
    "map.popup.status-window",
];

/// The terrains TerrName.txt names.
const TERRAINS: u32 = 10;
/// The Lean To, whose mark follows its name on the same line (0x414768: the hint's " %s" where
/// every other case has "\n\n%s"; MCL-Q517).
const LEAN_TO: u32 = 39;
/// The kinds of banks of the class 16 (0x413EC3: "\n" before their guards, the other banks'
/// classes "\n\n").
const CLASS_BANKS: u8 = 7;

/// What a tile's popup tells, its facts known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TileText {
    /// A tile the viewer has not explored.
    Unexplored,
    /// Land without an object (the classes 0, 3, 26 and 36).
    Land {
        /// Its special ground's class (0: none, its terrain's name).
        ground: u32,
        /// Its terrain (0 dirt to 9 rock).
        terrain: u8,
        /// It can be dug (`tile_diggable` 0x4FCCF0).
        diggable: bool,
    },
    /// An object.
    Object {
        /// Its hint, a town's, a garrison's and a monster's its name alone.
        hint: Hint,
        /// The kinds of its guards where the hint names guards, in their order: the creature's
        /// original number and its count (play's: the first of its size word's).
        guards: Vec<(u32, u32)>,
    },
}

/// An item of the adventure screen's panels whose right press shows a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Help {
    /// The pair `map-help.<n>`'s (0 the minimap's to 26 the status bar's).
    Item(u8),
    /// The status window's (GENRLTXT 110).
    StatusWindow,
}

/// The text of the help `help`.
#[must_use]
pub fn help(texts: &Catalogue, help: Help) -> String {
    match help {
        Help::Item(n) => named(texts, &alloc::format!("map-help.{n}")),
        Help::StatusWindow => plain(texts, "map.popup.status-window"),
    }
}

/// The help's laid out box `popup` where its item's stands: a panel's item's right edge at 592, its middle 10
/// above the screen's, the status window's as laid out, centred on the screen.
#[must_use]
pub fn help_at(mut popup: MessageBox, help: Help) -> MessageBox {
    if let (Help::Item(_), Some([w, h])) = (help, popup.dialog.shadow) {
        popup.place_at([592 - w, (600 - h) / 2 - 10]);
    }
    popup
}

/// A tile's laid out box `popup` at the pressed cell of `stand`: its corner on the cell's, no
/// nearer the edges than 8, kept left of 600 and above 552.
#[must_use]
pub fn tile_at(mut popup: MessageBox, stand: Stand) -> MessageBox {
    if let Some([w, h]) = popup.dialog.shadow {
        let [x, y] = stand.point().map(|v| v.max(8));
        popup.place_at([x.min(600 - w), y.min(552 - h)]);
    }
    popup
}

fn plain(texts: &Catalogue, key: &str) -> String {
    texts.text(key, &Args::new())
}

/// `text` on the next line ("\n%s").
fn line(texts: &Catalogue, text: &str) -> String {
    texts.text("map.popup.line", &Args::new().text("text", text))
}

/// `text` after a blank line ("\n\n%s").
fn paragraph(texts: &Catalogue, text: &str) -> String {
    texts.text("map.popup.paragraph", &Args::new().text("text", text))
}

/// A mark's text.
fn mark(texts: &Catalogue, visited: bool) -> String {
    plain(
        texts,
        if visited {
            "map.hint.visited"
        } else {
            "map.hint.not-visited"
        },
    )
}

fn object(texts: &Catalogue, class: u32) -> String {
    entry(texts, "object", class, CLASSES)
}

/// An army named kind by kind (`army_description_text` 0x40ABE0 with its argument set): GENRLTXT
/// 203, then each kind's size word (form 2) and plural name, every kind after the first behind ", "
/// and GENRLTXT 238 (0x40ACA7 to 0x40ACE4).
fn army(texts: &Catalogue, kinds: &[(u32, u32)]) -> String {
    let more = |text: &str| texts.text("map.hint.more", &Args::new().text("text", text));
    let mut out = plain(texts, "map.hint.guarded");
    for (i, &(kind, count)) in kinds.iter().enumerate() {
        let size = SIZES.iter().take_while(|&&s| count >= s).count();
        let word = plain(texts, &alloc::format!("map.guards.{size}"));
        if i == 0 {
            out.push_str(&more(&word));
        } else {
            out.push_str(&plain(texts, "map.hint.comma"));
            out.push_str(&plain(texts, "map.popup.and"));
            out.push_str(&word);
        }
        out.push_str(&more(&creature(texts, kind, 2)));
    }
    out
}

/// The text of a tile's popup, the map's own hero names `names`.
#[must_use]
pub fn tile(names: &BTreeMap<u8, String>, texts: &Catalogue, told: &TileText) -> String {
    match told {
        TileText::Unexplored => plain(texts, "map.popup.unexplored"),
        TileText::Land {
            ground,
            terrain,
            diggable,
        } => {
            let mut text = match ground {
                0 => entry(texts, "terrain-name", u32::from(*terrain), TERRAINS),
                &ground => object(texts, ground),
            };
            if *diggable {
                text.push_str(&line(texts, &plain(texts, "map.popup.diggable")));
            }
            text
        }
        TileText::Object { hint, guards } => of_hint(names, texts, hint, guards),
    }
}

/// An object's text by its hint's facts.
fn of_hint(
    names: &BTreeMap<u8, String>,
    texts: &Catalogue,
    hint: &Hint,
    guards: &[(u32, u32)],
) -> String {
    let owned = |owner: u8| entry(texts, "player-owned", u32::from(owner), 8);
    let bonus = |n: u8| line(texts, &plain(texts, &alloc::format!("map-bonus.{n}")));
    match hint {
        Hint::Visits {
            class,
            bonus: known,
            visited,
        } => {
            let mut text = object(texts, *class);
            if let Some(n) = *known {
                text.push_str(&bonus(n));
            }
            if let Some(visited) = *visited {
                let mark = mark(texts, visited);
                text.push_str(&if *class == LEAN_TO {
                    texts.text("map.hint.more", &Args::new().text("text", &mark))
                } else {
                    paragraph(texts, &mark)
                });
            }
            text
        }
        Hint::Keymaster {
            class,
            colour,
            visited,
        } => {
            let name = Hint::Keymaster {
                class: *class,
                colour: *colour,
                visited: None,
            };
            let mut text = name.text(names, texts);
            if let Some(visited) = *visited {
                text.push_str(&paragraph(texts, &mark(texts, visited)));
            }
            text
        }
        Hint::Dwelling { class, kind, owner } => {
            let name = Hint::Dwelling {
                class: *class,
                kind: *kind,
                owner: None,
            };
            let mut text = name.text(names, texts);
            if let Some(owner) = *owner {
                text.push_str(&paragraph(texts, &owned(owner)));
            }
            text
        }
        Hint::Lighthouse { owner } => {
            let mut text = Hint::Lighthouse { owner: None }.text(names, texts);
            if let Some(owner) = *owner {
                text.push_str(&paragraph(texts, &owned(owner)));
            }
            text
        }
        Hint::Mine {
            name,
            owner,
            produces,
            guards: _,
        } => {
            let mut text = entry(texts, "mine", u32::from(*name), 8);
            if let Some(owner) = *owner {
                text.push_str(&line(texts, &owned(owner)));
            }
            if let Some(resource) = *produces {
                let mut part = plain(texts, "map.hint.open");
                part.push_str(&entry(texts, "resource", u32::from(resource), 8));
                part.push_str(&plain(texts, "map.hint.close"));
                text.push_str(&line(texts, &part));
            }
            if !guards.is_empty() {
                text.push_str(&line(texts, &army(texts, guards)));
            }
            text
        }
        Hint::Bank { bank, mark: shown } => {
            let mut text = entry(texts, "bank", u32::from(*bank), BANKS);
            let tail = match shown {
                BankMark::NotVisited => mark(texts, false),
                // Guards the host told (a view's hint of a bank may name none).
                _ if !guards.is_empty() => army(texts, guards),
                _ => mark(texts, true),
            };
            text.push_str(&if *bank < CLASS_BANKS {
                line(texts, &tail)
            } else {
                paragraph(texts, &tail)
            });
            text
        }
        Hint::Teaches {
            class,
            bonus: known,
            teach,
            visited,
        } => {
            let mut text = object(texts, *class);
            let learn = |key: &str, name: &str| {
                let args = Args::new().text("name", name);
                line(texts, &texts.text(key, &args))
            };
            match *teach {
                Some(Teach::Spell(spell, known)) => {
                    let name = named(texts, &alloc::format!("spell.{spell}"));
                    text.push_str(&learn("map.hint.learn-spell", &name));
                    if known {
                        text.push_str(&paragraph(texts, &plain(texts, "map.hint.spell-known")));
                    }
                }
                Some(Teach::Skill(skill, known)) => {
                    let name = named(texts, &alloc::format!("secondary-skill.{skill}"));
                    text.push_str(&learn("map.hint.learn-skill", &name));
                    if known {
                        text.push_str(&paragraph(texts, &plain(texts, "map.hint.skill-known")));
                    }
                }
                Some(Teach::Price(price)) => {
                    let price = entry(texts, "tree-price", u32::from(price), 3);
                    text.push_str(&line(texts, &price));
                }
                None => text.push_str(&known.map(bonus).unwrap_or_default()),
            }
            if let Some(visited) = *visited {
                text.push_str(&paragraph(texts, &mark(texts, visited)));
            }
            text
        }
        Hint::Quest { class, seer, quest } => {
            let name = Hint::Quest {
                class: *class,
                seer: *seer,
                quest: None,
            };
            let mut text = name.text(names, texts);
            if let Some(quest) = quest {
                let seer = *class == SEER;
                text.push_str(&paragraph(texts, &quest_text(names, texts, quest, seer)));
            }
            text
        }
        // The rest as the hint has it: a class's name, a hero's, a resource's.
        hint => hint.text(names, texts),
    }
}

#[cfg(test)]
mod tests;
