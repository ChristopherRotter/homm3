//! The garrison bars (E24 M7 T2b; `docs/epics/E24-design-m7.md` §7.7, §7.15): a picture and seven
//! army slots that `garrison_interface_create` 0x5A9D20 puts on a dialog under fixed ids, drawn
//! by `garrison_bar_draw` 0x5A9DB0 (`garrison_bar_hero` 0x5AA060, `garrison_bar_slot` 0x5AA230).
//! The town screen has two (the garrison's and the visitor's); M6's army dialog
//! (`garrison_dialog_create` 0x5CE830) builds its own on the same functions and ids, so the bars'
//! rules live here, the places in each dialog's layout. A bar's selection ([`frames`]: the
//! selected place's frame, or Split's mode's frames) was built first by M6 T1c1's army dialog
//! (`map-client-sub1`), for the town screen's sequences too (M7 T2c). The town manager's garrison
//! logic both dialogs run ([`Hints`]: what a press on a slot would do and the status text that
//! says it, [`Mode`]; `town_garrison_hover_other` 0x5C8080 and `town_garrison_hover` 0x5C7400) was
//! built in M6 T1c1's army dialog and moved here at M7 T2c3 (design-m7 §7.19), each dialog's own
//! texts and last-stack rule its caller's. *Provisional* (M7's review list).

use alloc::string::String;

use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Shown, State};

/// A bar's army slots.
pub const SLOTS: u16 = 7;

/// The string catalogue's keys the bars show texts by (`clients/text/keys.toml`).
pub const KEYS: [&str; 1] = ["map.garrison.count"];

/// Which of a dialog's two bars: each has its fixed ids (§7.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bar {
    /// The upper bar (bar 0, its first id 0x64): a town's garrison, the army dialog's other army.
    Upper,
    /// The lower bar (bar 1, its first id 0x7C): a town's visitor, the army dialog's hero.
    Lower,
}

/// A bar's items' ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ids {
    /// The crest (`crest58.def`), the upper bar's alone.
    pub crest: Option<u16>,
    /// The portrait (a picture item).
    pub portrait: u16,
    /// The portrait's selection frame (`twcrport.def` frame 1).
    pub portrait_frame: u16,
    /// The first slot's picture (`twcrport.def`); the others follow.
    pub slots: u16,
    /// The first slot's count; the others follow.
    pub counts: u16,
    /// The first slot's selection frame; the others follow.
    pub frames: u16,
}

impl Bar {
    /// The bar's ids (`garrison_bar_hero`, `garrison_bar_slot`: the upper bar's from 0x64, the
    /// lower's from 0x7C).
    #[must_use]
    pub const fn ids(self) -> Ids {
        match self {
            Self::Upper => Ids {
                crest: Some(0x64),
                portrait: 0x7A,
                portrait_frame: 0x7B,
                slots: 0x65,
                counts: 0x6C,
                frames: 0x73,
            },
            Self::Lower => Ids {
                crest: None,
                portrait: 0x7C,
                portrait_frame: 0x7D,
                slots: 0x7E,
                counts: 0x85,
                frames: 0x8C,
            },
        }
    }
}

/// What a bar shows as its picture (`garrison_interface_create`'s kind and picture).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picture {
    /// None (−1): a neutral town's garrison, or no visitor.
    None,
    /// A town's crest (kind 0xA1): the owner's colour, its frame in `crest58.def`.
    Crest(u8),
    /// A hero's (kind 0xA2): its large portrait (`hero_info`'s +0x34 picture).
    Portrait(String),
}

/// What a bar is built with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts<'a> {
    /// Its picture.
    pub picture: &'a Picture,
    /// Its army's slots, [creature, count] each (none: no army, the lower bar without a visitor).
    pub army: Option<&'a [[i32; 2]]>,
}

/// An item hidden.
const HIDDEN: State = State {
    hidden: true,
    pressed: false,
    disabled: false,
    selected: false,
};

/// What `bar` shows of `facts` with no stack selected (`garrison_bar_draw` with −1 and the bar's
/// place none), written into `shown`: the picture by `garrison_bar_hero` (on the upper bar a
/// crest shows the crest at the owner's frame and hides the portrait, a portrait shows in the
/// portrait's item and hides the crest, none hides both; the lower bar shows its portrait or
/// hides it; a crest there shows none); each slot by `garrison_bar_slot` (an empty one, with no
/// army, a creature below 0 or a count of 0 or less, its picture and count hidden, else the
/// picture at the creature + `creature_frame` in `twcrport.def` and the count by
/// `map.garrison.count`, the executable's `%d`); every selection frame hidden.
pub fn show(bar: Bar, facts: Facts<'_>, creature_frame: u32, texts: &Catalogue, shown: &mut Shown) {
    let ids = bar.ids();
    let crest = match (facts.picture, ids.crest) {
        (Picture::Crest(colour), Some(crest)) => {
            shown.frames.insert(crest, u32::from(*colour));
            true
        }
        _ => false,
    };
    if let (Some(id), false) = (ids.crest, crest) {
        shown.states.insert(id, HIDDEN);
    }
    match facts.picture {
        Picture::Portrait(picture) => {
            shown.pictures.insert(ids.portrait, picture.clone());
        }
        Picture::None | Picture::Crest(_) => {
            shown.states.insert(ids.portrait, HIDDEN);
        }
    }
    shown.states.insert(ids.portrait_frame, HIDDEN);
    for slot in 0..SLOTS {
        let stack = facts
            .army
            .and_then(|army| army.get(usize::from(slot)))
            .and_then(|&[creature, count]| u32::try_from(creature).ok().zip(Some(count)))
            .filter(|&(_, count)| count > 0);
        match stack {
            Some((creature, count)) => {
                shown
                    .frames
                    .insert(ids.slots + slot, creature.saturating_add(creature_frame));
                let args = Args::new().number("count", i64::from(count));
                shown
                    .texts
                    .insert(ids.counts + slot, texts.text(KEYS[0], &args));
            }
            None => {
                shown.states.insert(ids.slots + slot, HIDDEN);
                shown.states.insert(ids.counts + slot, HIDDEN);
            }
        }
        shown.states.insert(ids.frames + slot, HIDDEN);
    }
}

/// The marks a template holds where a name goes.
const NAME: &str = "\u{1}";
const OTHER: &str = "\u{2}";

/// What a left press on a slot or the portrait does: the mode the hover set (the town
/// manager's +0x19C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Nothing (−2: no slot hovered, an empty one with nothing selected).
    None,
    /// Refused (−1: a hero's last stack).
    Refused,
    /// The hovered stack selected (0).
    Select,
    /// The selected stack's creature dialog (1).
    View,
    /// The selected stack merged into the target (2).
    Merge,
    /// The selected stack moved to an empty target or swapped with it (3).
    Move,
    /// The hero screen (4: the portrait).
    Hero,
    /// The split dialog (5).
    Split,
    /// The visitor into the garrison (7: `town_hero_in_click` 0x5D5150; E24 M7 T3b).
    In,
    /// The garrison hero out onto the entrance (8: `town_hero_out_click` 0x5D5220).
    Out,
    /// The two heroes swapped (9: `town_swap_heroes` 0x5BE450).
    Swap,
}

/// A stack as the garrison logic names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Named<'a> {
    /// The creature's original number.
    pub creature: i32,
    /// How many.
    pub count: i64,
    /// Its singular (the record's +0x14).
    pub singular: &'a str,
    /// Its plural (+0x18).
    pub plural: &'a str,
}

impl Named<'_> {
    /// Its name for its count: the singular for 1, else the plural.
    #[must_use]
    pub const fn name(&self) -> &str {
        if self.count == 1 {
            self.singular
        } else {
            self.plural
        }
    }
}

/// The garrison logic's status texts as templates (TCOMMAND's records; design-m6 §6.3), the names
/// marked: one set a dialog, its selects its own (`town_garrison_hover_other`'s flag).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hints {
    /// A stack of the upper bar with nothing selected (the army dialog's 33, the town's 12).
    select_upper: String,
    /// One of the lower (the army dialog's 34, the town's 32).
    select_lower: String,
    /// An empty slot (11).
    empty: String,
    /// The selected slot (4).
    view: String,
    /// The same creature (2).
    combine: String,
    /// The same creature, a hero's last stack (1).
    last_combine: String,
    /// The same creature with the split mode or Shift (0), Split's with a stack selected.
    split: String,
    /// An empty slot with the split mode or Shift (3), Split's with nothing selected.
    split_army: String,
    /// An empty slot, a hero's last stack (5).
    last_move: String,
    /// An empty slot (6).
    move_to: String,
    /// Another creature (7).
    exchange: String,
    /// A hero's portrait with nothing selected (13, "View Hero").
    hero: String,
    /// A hero's move refused by the owner tests (9, "Cannot move allied heroes to garrison."; E24
    /// M7 T4d2: an ally's town).
    allied: String,
}

/// `template` with its names put in.
fn filled(template: &str, name: &str, other: &str) -> String {
    template.replace(NAME, name).replace(OTHER, other)
}

impl Hints {
    /// The army dialog's texts from `catalogue` (its selects the discarded creatures' and the
    /// hero's army's: the dialog's flag +0x6C, 1).
    #[must_use]
    pub fn army(catalogue: &Catalogue) -> Self {
        Self::with(
            catalogue,
            "map.garrison.hint.select-discarded",
            "map.garrison.hint.select-army",
        )
    }

    /// The town screen's (the flag 0: "(in garrison)" above, "(visiting)" below).
    #[must_use]
    pub fn town(catalogue: &Catalogue) -> Self {
        Self::with(
            catalogue,
            "map.garrison.hint.select-garrison",
            "map.garrison.hint.select-visiting",
        )
    }

    /// A hero's portrait's (TCOMMAND 13): the army dialog's in play (E24 M6 T9, MCL-Q201 (b)).
    #[must_use]
    pub fn hero(&self) -> String {
        self.hero.clone()
    }

    fn with(catalogue: &Catalogue, upper: &str, lower: &str) -> Self {
        let plain = |key: &str| catalogue.text(key, &Args::new());
        let named = |key: &str| catalogue.text(key, &Args::new().text("creature", NAME));
        Self {
            select_upper: named(upper),
            select_lower: named(lower),
            empty: plain("map.garrison.hint.empty"),
            view: named("map.garrison.hint.view"),
            combine: named("map.garrison.hint.combine"),
            last_combine: plain("map.garrison.hint.last-combine"),
            split: named("map.garrison.hint.split"),
            split_army: plain("map.garrison.hint.split-army"),
            last_move: plain("map.garrison.hint.last-move"),
            move_to: named("map.garrison.hint.move"),
            exchange: catalogue.text(
                "map.garrison.hint.exchange",
                &Args::new().text("creature", NAME).text("other", OTHER),
            ),
            hero: plain("map.garrison.hint.hero"),
            allied: plain("map.garrison.hint.allied-heroes"),
        }
    }

    /// Split's text (`garrison_dialog_hover`, `town_screen_hover`'s 0x9A): "Split %s army" with
    /// the `selected` stack's plural, "Split army" with none.
    #[must_use]
    pub fn split(&self, selected: Option<&Named<'_>>) -> String {
        selected.map_or_else(
            || self.split_army.clone(),
            |s| filled(&self.split, s.plural, ""),
        )
    }

    /// `town_garrison_hover_other` 0x5C8080 (nothing selected) over a slot of `bar` holding
    /// `stack`: its select with its name, the mode 0; an empty slot "Empty", the mode −2.
    #[must_use]
    pub fn other(&self, bar: Bar, stack: Option<&Named<'_>>) -> (String, Mode) {
        match stack {
            Some(s) => {
                let template = match bar {
                    Bar::Upper => &self.select_upper,
                    Bar::Lower => &self.select_lower,
                };
                (filled(template, s.name(), ""), Mode::Select)
            }
            None => (self.empty.clone(), Mode::None),
        }
    }

    /// `town_garrison_hover` 0x5C7400 (the stack `source` selected) over a target slot: the
    /// selected slot itself (`same`) views it (TCOMMAND 4, the plural); a `target` stack of the
    /// same creature splits with `split` (the split mode or Shift: 0, the singular), is refused
    /// when `last` (the caller's rule of a hero's last stack moving to another bar: 1), else
    /// merges (2, the singular); an empty target splits (3), is refused when `last` (5) or moves
    /// (6, the plural); another creature swaps (7, both plurals). The owner tests the caller's.
    #[must_use]
    pub fn selected(
        &self,
        source: &Named<'_>,
        (same, target): (bool, Option<&Named<'_>>),
        split: bool,
        last: bool,
    ) -> (String, Mode) {
        if same {
            return (filled(&self.view, source.plural, ""), Mode::View);
        }
        match target {
            Some(t) if t.creature == source.creature => {
                if split {
                    (filled(&self.split, source.singular, ""), Mode::Split)
                } else if last {
                    (self.last_combine.clone(), Mode::Refused)
                } else {
                    (filled(&self.combine, source.singular, ""), Mode::Merge)
                }
            }
            None if split => (self.split_army.clone(), Mode::Split),
            None if last => (self.last_move.clone(), Mode::Refused),
            None => (filled(&self.move_to, source.plural, ""), Mode::Move),
            Some(t) => (filled(&self.exchange, source.plural, t.plural), Mode::Move),
        }
    }
}

impl Hints {
    /// `town_hero_hover` 0x5C7250 (E24 M7 T3b, `docs/epics/E24-design-m7.md` §7.22: read whole;
    /// the town screen's portraits with a portrait selected): the portrait of `selected` over
    /// `target`'s, the heroes `garrison` (the upper bar's) and `visitor` (the lower's) by their
    /// names. The same portrait views its hero (TCOMMAND 4, the mode 4); from the garrison hero
    /// "Move %s" (TCOMMAND 6, the mode 8) without a visitor, else "Exchange %s with %s" (TCOMMAND
    /// 7, the garrison hero first; the mode 9); from the visitor "Move %s" (the mode 7) without a
    /// garrison hero, else the exchange with the visitor first. Since E24 M7 T4d2 the owner tests
    /// (design-m7 §7.30): in a town of another player's (`ally`, an ally's at its visit: the
    /// visitor not the town's owner's, the two heroes not one owner's) every move but the garrison
    /// hero's out with no visitor is TCOMMAND 9 with no mode. None for a selected portrait without
    /// its hero (the selection needs one).
    #[must_use]
    pub fn heroes(
        &self,
        (selected, target): (Bar, Bar),
        (garrison, visitor): (Option<&str>, Option<&str>),
        ally: bool,
    ) -> Option<(String, Mode)> {
        let (own, other) = match selected {
            Bar::Upper => (garrison?, visitor),
            Bar::Lower => (visitor?, garrison),
        };
        if selected == target {
            return Some((filled(&self.view, own, ""), Mode::Hero));
        }
        Some(match (selected, other) {
            (Bar::Upper, None) => (filled(&self.move_to, own, ""), Mode::Out),
            _ if ally => (self.allied.clone(), Mode::None),
            (Bar::Lower, None) => (filled(&self.move_to, own, ""), Mode::In),
            (_, Some(other)) => (filled(&self.exchange, own, other), Mode::Swap),
        })
    }
}

/// The slot whose selection frame is item `id`, if one is.
#[must_use]
pub fn slot_of(id: u16) -> Option<(Bar, u8)> {
    [Bar::Upper, Bar::Lower].into_iter().find_map(|bar| {
        let first = bar.ids().frames;
        (first..first + SLOTS)
            .contains(&id)
            .then(|| (bar, u8::try_from(id - first).unwrap_or(0)))
    })
}

#[cfg(test)]
mod tests;

/// What a bar's selection frames show (`garrison_bar_draw`'s creature argument and the bar's
/// selected place +0x2C; E24 M6 T1c1, `docs/epics/E24-design-m6.md` §6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    /// The selected place's frame alone (the argument −1): a slot of this bar, its portrait, or
    /// none (the place −2: another bar's or nothing selected).
    Place(Option<Place>),
    /// Split's mode (the selected stack's creature, by its original number): the frame of every
    /// empty slot and of every slot of that creature but the bar's selected place.
    Split {
        /// The selected stack's creature.
        creature: i32,
        /// The bar's selected place, none for another bar's.
        place: Option<Place>,
    },
}

/// A bar's selected place (+0x2C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The portrait (−1).
    Portrait,
    /// A slot, 0 to 6.
    Slot(u16),
}

/// The selection frames of `bar` with `army` (its slots, [creature, count] each; none: no army)
/// as `garrison_bar_draw` sets them for `selection`, written into `shown`: each slot's frame and
/// the portrait's shown or hidden (an empty slot: no army, a creature below 0 or a count of 0 or
/// less, as [`show`]'s).
pub fn frames(bar: Bar, army: Option<&[[i32; 2]]>, selection: Selection, shown: &mut Shown) {
    let ids = bar.ids();
    let stack = |slot: u16| {
        army.and_then(|a| a.get(usize::from(slot)))
            .filter(|&&[creature, count]| creature >= 0 && count > 0)
            .map(|&[creature, _]| creature)
    };
    let mut set = |id: u16, on: bool| shown.states.entry(id).or_default().hidden = !on;
    for slot in 0..SLOTS {
        let on = match selection {
            Selection::Place(place) => place == Some(Place::Slot(slot)),
            Selection::Split { creature, place } => {
                place != Some(Place::Slot(slot)) && stack(slot).is_none_or(|c| c == creature)
            }
        };
        set(ids.frames + slot, on);
    }
    set(
        ids.portrait_frame,
        selection == Selection::Place(Some(Place::Portrait)),
    );
}
