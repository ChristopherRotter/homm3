//! A University's dialog (E24 M6 T6b, `docs/epics/E24-design-m6.md` §6.32: `university_dialog`
//! 0x5EF500, which `h3_ui::university` draws and runs): what it shows of the engine's open
//! University (`Decision::University`, GAM-DEC-006; [`of`]: its skills in the draw's order, each
//! slot's state for the hero, the price in gold and the viewer's gold, its texts through the
//! catalogue) and the dialog open ([`open`]: the map's centred, a town's Magic University at the
//! town's place with the Conflux's building, the viewing player's colours). One builder for both
//! places the engine names (`UniversitySeen`): a University on the map and a town's (the town
//! screen's, M7).
//!
//! The dialog's answers are the engine's: [`Open`] runs it with what shows over it ([`Child`]),
//! each input answering what its host does next ([`Answer`]):
//!
//! - **Buy:** the engine's `UniversityAnswer::Buy` of the chosen slot ([`Answer::Command`]); the
//!   host sends it and gives the dialog the engine's view after it ([`Open::after`]): the skills'
//!   page again with the slots' states and the treasury the view tells (the original's
//!   `university_learn` 0x5F0F60 evaluates the four again).
//! - **OK:** the engine's `UniversityAnswer::Leave`: the decision closed, the dialog with it.
//! - **A refused slot's press:** its text in an OK box over the dialog ([`Opening::Refused`]).
//! - **A right press:** its popup held over the dialog while the right button is
//!   ([`Opening::Popup`]; Buy's with the skill's picture, `secsk82.def`'s frame (skill + 1) × 3
//!   and its caption the level's name and the skill's).
//! - **The press sample** (E24 M7 T8b, `h3_ui::press`): the dialog's OK, Buy and Cancel and the
//!   refused slot's box's OK give theirs ([`Open::sounds`]); none for a disabled Buy, none for a
//!   slot's icon (a picture) nor for the held popup (no button).
//! - **The slots' states** are the engine's (`h3_heroes::university_slot`), in the original's
//!   order: a full hero's slot of a skill its class weighs 0 is barred, not without room
//!   (MCL-Q221, answered (a): the engine's order changed in E24 M6 T6b).
//! - **On another player's turn** (E24 M7 T6e2, `MCL-STUB-208` lifted; design-m7 §7.72): a town's
//!   Magic University opens with no engine's decision ([`waiting`]: the town part's skills and
//!   price, each slot's state for the student by `h3_heroes::university_slot` on the view's facts
//!   of the hero), laid out with no gold so that Buy stays disabled on every purchase's page
//!   (MCL-Q103 (a): the changing controls disabled), its OK and Cancel closing it with nothing
//!   sent.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_assets::fnt::Font;
use h3_game::GameRuleset;
use h3_kernel::Handle;
use h3_protocol::wire::game::{
    Amount, Answer as WireAnswer, Decision, GameCommand, GameObservation, SlotState,
    UniversityAnswer, UniversitySeen, UniversityVisit,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, Key, MessageBox, MessageLayout, Outcome, Style};
use h3_ui::text::{Args, Catalogue};
use h3_ui::university::{self as ui, Skill, Slot, Texts, University, UniversityLayout};

/// The string catalogue's keys the dialog shows texts by (`clients/text/keys.toml`).
pub const KEYS: [&str; 15] = [
    TITLE,
    CLERK,
    KNOWN,
    BARRED,
    NO_ROOM,
    COST,
    TUITION,
    PURCHASE,
    GOLD,
    RESOURCES,
    HINT_CANCEL,
    HELP_CANCEL,
    HINT_OK,
    HELP_OK,
    LEARN,
];
const TITLE: &str = "map.university.title";
const CLERK: &str = "map.university.clerk";
const KNOWN: &str = "map.university.known";
const BARRED: &str = "map.university.barred";
const NO_ROOM: &str = "map.university.no-room";
const COST: &str = "map.university.cost";
const TUITION: &str = "map.university.tuition";
const PURCHASE: &str = "map.university.purchase";
const GOLD: &str = "map.university.gold";
const RESOURCES: &str = "map.university.resources";
const HINT_CANCEL: &str = "map.university.hint.cancel";
const HELP_CANCEL: &str = "map.university.help.cancel";
const HINT_OK: &str = "map.university.hint.ok";
const HELP_OK: &str = "map.university.help.ok";
const LEARN: &str = "map.university.learn";
/// The level the dialog sells (Basic: `skill_level_names`' first, `skill-level.0`).
const BASIC: &str = "skill-level.0";

/// The engine's open University in `view`: its visit and each slot's state.
#[must_use]
pub fn university(view: &GameObservation) -> Option<(&UniversityVisit, &[SlotState])> {
    match &view.decision {
        Some(Decision::University { visit, slots }) => Some((visit, slots)),
        _ => None,
    }
}

/// The Magic University of the town `town` for its hero `student` as play lays it out on another
/// player's turn (E24 M7 T6e2, `MCL-STUB-208` lifted, design-m7 §7.72; MCL-Q103 (a)): no engine's
/// decision (a server refuses `TownCommand::University` off the player's turn), the town part's
/// skills and price (`h3_towns::check_university`'s, its parameters'; a school the scenario bans
/// is not left out: *provisional*), each slot's state for the student as the engine's
/// `h3_heroes::university_slot` gives it from the view's facts of the hero (its type and
/// secondary skills: HER-CHG-004's order). None without the part's parameters or the hero's facts.
#[must_use]
pub fn waiting(
    view: &GameObservation,
    rules: &GameRuleset,
    (town, student): (u16, u16),
) -> Option<(UniversityVisit, Vec<SlotState>)> {
    let (params, info) =
        (rules.towns().params()).zip(view.heroes.iter().find(|h| h.id == student))?;
    let facts = info.details.as_ref()?;
    let details = h3_heroes::HeroDetails {
        hero_type: Handle::from_raw(info.hero_type),
        level: facts.level,
        experience: facts.experience,
        offered: h3_heroes::OfferLevels::default(),
        primary: facts.primary,
        skills: (facts.skills.iter())
            .map(|s| (Handle::from_raw(s.skill), s.level))
            .collect(),
        worn: Vec::new(),
        backpack: Vec::new(),
        spells: Vec::new(),
        mana: facts.mana,
    };
    let core = rules.core();
    let slots = (params.university_skills.iter())
        .map(
            |&skill| match h3_heroes::university_slot(&details, core, skill) {
                h3_heroes::SlotState::Known => SlotState::Known,
                h3_heroes::SlotState::NoRoom => SlotState::NoRoom,
                h3_heroes::SlotState::Barred => SlotState::Barred,
                h3_heroes::SlotState::Open => SlotState::Open,
            },
        )
        .collect();
    let visit = UniversityVisit {
        hero: student,
        place: UniversitySeen::Town { town },
        skills: (params.university_skills.iter()).map(|s| s.raw()).collect(),
        price: (params.university_price.iter())
            .map(|&(resource, amount)| Amount {
                resource: resource.raw(),
                amount,
            })
            .collect(),
    };
    Some((visit, slots))
}

/// The dialog's state of the engine's `state`.
#[must_use]
pub const fn slot(state: SlotState) -> Slot {
    match state {
        SlotState::Known => Slot::Known,
        SlotState::NoRoom => Slot::NoRoom,
        SlotState::Barred => Slot::Barred,
        SlotState::Open => Slot::Open,
    }
}

/// The resource whose price the dialog shows and tests: the rules' gold (`TownParams::gold`, as
/// the Tavern's; E24 M6 T8, R5-5); none without the town part.
#[must_use]
pub fn gold_of(rules: &GameRuleset) -> Option<u16> {
    rules.towns().params().map(|p| p.gold.raw())
}

/// The price of `visit`'s skills in the resource `gold` (the original's 2 000; none 0).
#[must_use]
pub fn price(visit: &UniversityVisit, gold: Option<u16>) -> u32 {
    (visit.price.iter())
        .filter(|a| Some(a.resource) == gold)
        .map(|a| a.amount)
        .sum()
}

/// The viewer's amount of the resource `gold` in `view`.
#[must_use]
pub fn gold(view: &GameObservation, gold: Option<u16>) -> u32 {
    gold.and_then(|gold| view.treasury.get(usize::from(gold)))
        .copied()
        .unwrap_or(0)
}

/// What the dialog shows of `visit` with its `slots`, its `price` and the payer's `gold`, its
/// texts through `texts`: each skill by its handle (the original's number), its name and Basic description,
/// the cost, tuition, Buy's hint and right press formatted with Basic and the price.
#[must_use]
pub fn of(
    texts: &Catalogue,
    (visit, slots): (&UniversityVisit, &[SlotState]),
    [price, gold]: [u32; 2],
) -> (University, Texts) {
    let level = texts.text(BASIC, &Args::new());
    let skills = (visit.skills.iter())
        .zip(slots)
        .take(ui::SLOTS)
        .map(|(&number, &state)| {
            let name = texts.text(&format!("secondary-skill.{number}"), &Args::new());
            let priced = Args::new()
                .text("level", &level)
                .text("skill", &name)
                .number("price", i64::from(price));
            Skill {
                number,
                slot: slot(state),
                description: texts.text(
                    &format!("secondary-skill-text.{number}"),
                    &Args::new().context("basic"),
                ),
                cost: texts.text(COST, &priced),
                tuition: texts.text(TUITION, &priced),
                purchase: texts.text(PURCHASE, &Args::new().text("skill", &name)),
                learn: texts.text(LEARN, &priced),
                name,
            }
        })
        .collect();
    let plain = |key: &str| texts.text(key, &Args::new());
    let shown = Texts {
        title: plain(TITLE),
        clerk: plain(CLERK),
        known: plain(KNOWN),
        barred: plain(BARRED),
        no_room: plain(NO_ROOM),
        price: format!("{price}"),
        ok: [plain(HINT_OK), plain(HELP_OK)],
        cancel: [plain(HINT_CANCEL), plain(HELP_CANCEL)],
        gold: [plain(GOLD), plain(RESOURCES)],
        level,
    };
    let university = University {
        skills,
        price,
        gold,
        town: matches!(visit.place, UniversitySeen::Town { .. }),
    };
    (university, shown)
}

/// What the host lays out over the dialog and gives back with [`Open::give`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// A refused slot's text in a box of style 1 (an OK, no picture, centred).
    Refused(String),
    /// A right press's popup (style 4, held while the right button is): its text, and the slot
    /// whose skill's picture shows under it (Buy's).
    Popup {
        /// The text.
        text: String,
        /// The slot.
        skill: Option<usize>,
    },
}

/// What shows over the dialog while it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Child {
    /// A refused slot's box (its OK).
    Box(message::Open),
    /// A popup held by the right button.
    Held(MessageBox),
}

/// What an input did to the dialog, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The dialog changed: draw it again.
    Changed,
    /// Lay this out over the dialog and give it back ([`Open::give`]).
    Open(Opening),
    /// The engine's answer the host sends (a purchase, the leave), then gives the dialog the
    /// engine's view ([`Open::after`]).
    Command(GameCommand),
}

/// What the engine's view after a command left of the dialog ([`Open::after`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// Still open: the skills' page again.
    Shown,
    /// Closed (the engine's decision closed).
    Closed,
}

/// The University's dialog open: the dialog, the visit it answers and what shows over it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The dialog, its host's to drive (`h3_ui::university::Open`).
    pub dialog: ui::Open,
    /// The visit it shows.
    pub visit: UniversityVisit,
    child: Option<Child>,
    /// The mouse as the inputs left it.
    mouse: [i32; 2],
    /// Whether the last input was a key's: a key's close or answer moves no mouse, so the status
    /// line stays until it moves (E24 M6 T9, recorded: the Hill Fort's `creature-enter`, the
    /// Altar's `creature-described`, the University's `refused-enter`).
    keyed: bool,
    /// The resource it is paid in.
    paid: Option<u16>,
}

/// The dialog of the engine's open University in `view` laid out with `layout`, its texts
/// through `texts`, its price and the treasury's gold the rules' (`paid`: [`gold_of`]), at its
/// place (the map's centred, a town's at its own) in the colours of `player` (the viewing
/// player's). None without an open University.
#[must_use]
pub fn open(
    texts: &Catalogue,
    (view, paid): (&GameObservation, Option<u16>),
    (layout, player): (&UniversityLayout, u8),
) -> Option<Open> {
    let (visit, slots) = university(view)?;
    let paid = (paid, gold(view, paid));
    Some(open_visit(texts, (visit, slots), paid, (layout, player)))
}

/// The dialog of `visit` with its `slots`, paid in the resource `paid` of which the payer has
/// `gold`, laid out as [`open`] lays the engine's out (E24 M7 T6e2: [`waiting`]'s with no gold, its Buy disabled).
#[must_use]
pub fn open_visit(
    texts: &Catalogue,
    (visit, slots): (&UniversityVisit, &[SlotState]),
    (paid, gold): (Option<u16>, u32),
    (layout, player): (&UniversityLayout, u8),
) -> Open {
    let (university, shown) = of(texts, (visit, slots), [price(visit, paid), gold]);
    let place = if university.town {
        ui::TOWN_PLACE
    } else {
        ui::PLACE
    };
    let window = ui::layout(layout, &university, &shown, (place, player));
    Open {
        dialog: ui::Open::new(window, &university, &shown),
        visit: visit.clone(),
        child: None,
        mouse: [0, 0],
        keyed: false,
        paid,
    }
}

/// What a box over the dialog is laid out with: the message box's layout and fonts (`medium`,
/// `small`), the skills' pictures of Buy's popup (`secsk82.def`) and their size, the viewing
/// player (the frame's colours) and the profile.
#[derive(Debug, Clone, Copy)]
pub struct Kit<'a> {
    /// The message box's layout.
    pub message: &'a MessageLayout,
    /// Its fonts.
    pub fonts: (&'a Font, &'a Font),
    /// The skills' pictures' DEF and its size.
    pub picture: (&'a str, [i32; 2]),
    /// The viewing player.
    pub player: u8,
    /// The profile.
    pub bugs: Bugs,
}

/// The box of `opening` over `open` laid out with `kit`: a refused slot's OK box, a popup (Buy's
/// with the skill's picture, its frame the skill's at Basic and its caption the level's name and
/// the skill's).
#[must_use]
pub fn child(open: &Open, kit: &Kit<'_>, opening: &Opening) -> Child {
    let laid = |text: &str, style: Style, picture: Option<&message::Picture>| {
        message::layout(
            kit.message,
            kit.fonts,
            text,
            style,
            picture,
            (kit.player, kit.bugs),
        )
    };
    match opening {
        Opening::Refused(text) => Child::Box(message::Open::new(laid(text, Style::Ok, None))),
        Opening::Popup { text, skill } => {
            let level = (open.dialog.window.shown.texts.get(&ui::LEVEL)).map_or("", String::as_str);
            let picture =
                skill
                    .and_then(|s| open.dialog.skills().get(s))
                    .map(|s| message::Picture {
                        def: String::from(kit.picture.0),
                        frame: s.icon(),
                        size: kit.picture.1,
                        caption: format!("{level} {}", s.name),
                    });
            Child::Held(laid(text, Style::Popup, picture.as_ref()))
        }
    }
}

impl Open {
    /// What shows over the dialog, if anything.
    #[must_use]
    pub const fn child(&self) -> Option<&Child> {
        self.child.as_ref()
    }

    /// What shows topmost as the original's timelines name it (E24 M7 T6e1, design-m7 §7.65: the
    /// town screen's `top`, recorded): `message` for a box or a held popup over it,
    /// `university_buy` for the purchase's page (its item 117 shown), else `university`.
    #[must_use]
    pub const fn top(&self) -> &'static str {
        match (&self.child, self.dialog.chosen()) {
            (Some(_), _) => "message",
            (None, Some(_)) => "university_buy",
            (None, None) => "university",
        }
    }

    /// `child`, laid out by the host for the [`Answer::Open`] it was asked: shown over the dialog
    /// until it closes.
    pub fn give(&mut self, child: Child) -> Answer {
        self.child = Some(child);
        Answer::Changed
    }

    /// The engine's view `view` after the host sent the [`Answer::Command`] (taken or refused
    /// alike): the University still open shows the skills' page again with the view's slots and
    /// gold; closed, the dialog closes.
    pub fn after(&mut self, view: &GameObservation) -> After {
        let Some((visit, slots)) = university(view) else {
            return After::Closed;
        };
        let slots: Vec<Slot> = slots.iter().map(|&s| slot(s)).collect();
        self.dialog.learnt(&slots, gold(view, self.paid));
        self.visit = visit.clone();
        // Buy's click ends as a move at its point (recorded: `learn`'s line emptied).
        self.hover_again();
        After::Shown
    }

    /// The dialog's answer `answer` as the host's.
    fn answer(answer: ui::Answer) -> Answer {
        let command = |answer: UniversityAnswer| {
            Answer::Command(GameCommand::Answer {
                answer: WireAnswer::University { answer },
            })
        };
        match answer {
            ui::Answer::Nothing => Answer::Nothing,
            ui::Answer::Changed => Answer::Changed,
            ui::Answer::Refused(text) => Answer::Open(Opening::Refused(text)),
            ui::Answer::Popup { text, skill } => Answer::Open(Opening::Popup { text, skill }),
            ui::Answer::Learn(slot) => command(UniversityAnswer::Buy {
                slot: u8::try_from(slot).unwrap_or(u8::MAX),
            }),
            ui::Answer::Leave => command(UniversityAnswer::Leave {}),
        }
    }

    /// The status line written for the item under the mouse after a close or an answer the mouse
    /// gave ([`Self::keyed`]: none after a key's).
    fn hover_again(&mut self) {
        if !self.keyed {
            self.dialog.hover(self.mouse);
        }
    }

    /// The box's `outcome`: closed, it goes (the item the mouse last entered forgotten).
    fn box_outcome(&mut self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(_) => {
                self.child = None;
                self.dialog.forget_hover();
                self.hover_again();
                Answer::Changed
            }
        }
    }

    /// The mouse moved to `point`: the box's button follows it; else the dialog's status line
    /// names the item under it and its button held follows it. Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2]) -> bool {
        (self.mouse, self.keyed) = (point, false);
        match &mut self.child {
            Some(Child::Box(open)) => open.moved(point) != Outcome::Nothing,
            Some(Child::Held(_)) => false,
            None => {
                let hovered = self.dialog.hover(point);
                let answer = self.dialog.moved(point);
                hovered || answer != ui::Answer::Nothing
            }
        }
    }

    /// The left button pressed at `point`: the box's, else the dialog's, its event a move there
    /// too after it (recorded: `purchase`, an icon's press, the line emptied over the purchase's
    /// background).
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        (self.mouse, self.keyed) = (point, false);
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = open.press(point);
                self.box_outcome(outcome)
            }
            Some(Child::Held(_)) => self.right_release(),
            None => {
                let answer = Self::answer(self.dialog.press(point));
                let hovered = self.dialog.hover(point);
                Self::or_changed(answer, hovered)
            }
        }
    }

    /// The left button released: the box's, else the dialog's (Buy's purchase, OK's leave), its
    /// event a move at the mouse too after it (recorded: `cancel`, the line emptied).
    pub fn release(&mut self) -> Answer {
        self.keyed = false;
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = open.release();
                self.box_outcome(outcome)
            }
            Some(Child::Held(_)) => self.right_release(),
            None => {
                let answer = Self::answer(self.dialog.release());
                let hovered = self.dialog.hover(self.mouse);
                Self::or_changed(answer, hovered)
            }
        }
    }

    /// `answer`, or a change when it is nothing and the status line was written.
    fn or_changed(answer: Answer, hovered: bool) -> Answer {
        match answer {
            Answer::Nothing if hovered => Answer::Changed,
            other => other,
        }
    }

    /// The right button pressed at `point`: its item's popup (nothing while something shows over
    /// the dialog).
    pub fn right_press(&mut self, point: [i32; 2]) -> Answer {
        if self.child.is_some() {
            return Answer::Nothing;
        }
        Self::answer(self.dialog.right_press(point))
    }

    /// The right button released: the popup it held closes (so does a left press or release under
    /// it, the click dropped: `popup_run_held` 0x602A40, design §6.52); else a button the mouse
    /// holds ends its loop, the box's OK too (design §6.63).
    pub fn right_release(&mut self) -> Answer {
        match &self.child {
            Some(Child::Held(_)) => {
                self.child = None;
                Answer::Changed
            }
            Some(Child::Box(open)) if open.holds_mouse() => self.release(),
            Some(Child::Box(_)) => Answer::Nothing,
            None => Self::answer(self.dialog.right_release()),
        }
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): Enter the
    /// box's OK, Escape nothing over it (`message_box` of style 1, 0x5F0B2B: its OK's one hotkey;
    /// recorded, the Hill Fort's `told-none-escape`); else the dialog's (Enter and Escape OK's on
    /// the skills' page, Escape Cancel's on the purchase's).
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        self.keyed = true;
        let key = match scan.code {
            RETURN => Key::Ok,
            ESCAPE => Key::Cancel,
            _ => return Answer::Nothing,
        };
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = open.key(key, by);
                self.box_outcome(outcome)
            }
            Some(Child::Held(_)) => Answer::Nothing,
            None => Self::answer(self.dialog.key(key, by)),
        }
    }

    /// A key up (`by`): the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        self.keyed = true;
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = open.key_up(by);
                self.box_outcome(outcome)
            }
            // The key's button let go without its click (CLT-Q39 (b)).
            Some(Child::Held(_)) => Self::answer(self.dialog.let_go(by)),
            None => Self::answer(self.dialog.key_up(by)),
        }
    }

    /// The press samples its buttons started since they were last taken (E24 M7 T8b,
    /// `h3_ui::press`): the dialog's own (OK, Buy, Cancel; none for a disabled one), then the
    /// refused slot's box's OK, taken. Its host takes them after each input: the box goes at its
    /// button's release.
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.dialog.sounds();
        if let Some(Child::Box(open)) = &mut self.child {
            sounds.extend(open.sounds());
        }
        sounds
    }

    /// The draw list: the dialog's (in `players`' colours), then what shows over it.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<h3_ui::ui::Draw> {
        let mut draws = self.dialog.draws(players);
        let over = match &self.child {
            Some(Child::Box(open)) => Some(&open.message),
            Some(Child::Held(message)) => Some(message),
            None => None,
        };
        if let Some(message) = over {
            draws.extend(message.dialog.draws(&message.shown, players));
        }
        draws
    }

    /// The boxes shown, the dialog's first, then what shows over it.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let [x, y] = self.dialog.window.dialog.place;
        let [w, h] = ui::SIZE;
        let mut boxes = alloc::vec![[x, y, w, h]];
        let over = match &self.child {
            Some(Child::Box(open)) => Some(&open.message),
            Some(Child::Held(message)) => Some(message),
            None => None,
        };
        if let Some(message) = over {
            let [x, y] = message.dialog.place;
            let [w, h] = message.dialog.shadow.unwrap_or_default();
            boxes.push([x, y, w, h]);
        }
        boxes
    }
}
