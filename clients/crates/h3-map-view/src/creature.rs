//! The creature dialog on the adventure map (E24 M6 T1b1, `docs/epics/E24-design-m6.md` §6.1:
//! `creature_dialog_create` 0x5F3B50 over the procedure both dialogs share, which `h3_ui::stats`
//! draws): what it shows of a stack of an own hero's army ([`of`]), from the view (the hero's
//! facts, `HeroInfo::facts`: GAM-HER-004, GAM-HER-005; its army), the game's rules (the creature's
//! own numbers, town and flags), the battle's asset tables (the creature's DEF and original number)
//! and the catalogue; laid out where its caller puts it, in the colours the caller names (the
//! viewing player's, `viewing_player` 0x4CEA20 at 0x5F3D04; the hero screen's place
//! [`HERO_SCREEN`]): [`open`]; and the dialog's input with its Dismiss's question ([`Open`]: "dismiss
//! this army?", GENRLTXT 13, a yes/no box over it whose yes answers with the engine's dismissal).
//! No host opens it in play yet (`MCL-STUB-7`): T1c's army dialog, T3's hero screen and M7's town
//! screen will, each with its own offer of the Dismiss and the Upgrade.
//!
//! - **Each line** (0x5F3E11 to 0x5F3F7F): its own value the creature's record's (the battle
//!   part's attack, defense, shots and health; the core's speed), its stack's the hero's facts'
//!   (`StackFacts`: the record's copy through `hero_bonuses_to_stack` 0x4E6120); the damage the
//!   facts' (the copy's, with the hero); a shooter's shots its record's alone (the copy keeps
//!   them); no health left line ([`Form::Map`]); morale (unclamped) and luck (held to −3..3) the
//!   facts'; no spells.
//! - **The descriptions' sources** (`h3_ui::stats::Account`, filled from `h3_view::account` as the
//!   battle's are): no special field, no enemy, no siege, no spells (`stack_morale_description`
//!   0x44B960 and `stack_luck_description` 0x44C1C0 with the hero and no town, enemy or ground);
//!   the army's alignments (the Angelic Alliance's join when a hero of the viewer's wears it,
//!   `player_hero_wears_artifact` 0x4BACB0, as the engine's facts take it; war machines left out,
//!   `army_alignment_count` 0x44ABB0), undead, Angels and the minimums from the rules; the hero's
//!   morale and luck lists, the caps' artifacts among its effects and the owner's Grail building
//!   from its facts' effects (`HeroFacts::morale_luck`; the engine's facts name no Grail structure
//!   yet, `AI-STUB-17`, so none shows).
//! - **The Upgrade** (M7's seam): its caller says whether it is offered and enabled (`upgrade`,
//!   [`Form::Map`]). A town's caller answers its click ([`Answer::Closed`] with
//!   `h3_ui::stats::UPGRADE`) with `TownCommand::Upgrade { town, army, slot, target }` (protocol
//!   v101), whose legal listing names each affordable upgrade with its target; nothing here sends
//!   it.
//!
//! - **Recorded** (T1b1 part two, `h3map.py creature`: eight recordings over the original's hero
//!   screen, each exact): the name the plural for any count (the record's +0x18, 0x5F3D44; the
//!   battle's by the count: MCL-Q200), the creature's picture its battle DEF (the battle's asset
//!   tables), morale's and luck's frames the B DEFs' (CLT-Q36: the layout's `morale_frames` and
//!   `luck_frames`), the descriptions' boxes, the Dismiss's question, the held dialog.
//!   *The host's:* the creature's steps (`h3_ui::stats::Steps`, as the battle's `Open` holds them)
//!   and the buttons disabled for a current player not human at this computer (0x5F47F0).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_assets::fnt::Font;
use h3_content::{CreatureFlag, CreatureInfo};
use h3_game::GameRuleset;
use h3_game::facts::{ANGELIC_ALLIANCE, alliance_factions};
use h3_kernel::Handle;
use h3_protocol::wire::game::{
    ArmyCommand, ArmyRef, ArmySlot, ArmyStack, GameCommand, GameManifest, GameObservation,
    HeroFacts, Manage,
};
use h3_render::Bugs;
use h3_ui::message::{self, MessageBox, MessageLayout, Outcome, Style};
use h3_ui::stats::{
    Account, DISMISS, Described, Form, Hints, Memory, Modal, Pair, Stats, StatsLayout, Texts,
};
use h3_ui::text::{Args, Catalogue};
use h3_view::account::{self as shared, ANGELS, HALFLINGS, Kind, MINOTAURS, Member, Ruled};
use h3_view::tables::Tables;

/// The dialog's place on the hero screen (`hero_screen_proc` 0x4DDA3F: (119, 20)).
pub const HERO_SCREEN: [i32; 2] = [119, 20];

/// A count whose form is the plural (the name's fallback, [`of`]).
const PLURAL: i64 = 2;

/// The dismissal's question's key (GENRLTXT 13).
pub const QUESTION: &str = "stats.dismiss";

/// The catalogue's keys the dialog shows (`clients/text/keys.toml`; the map client's catalogue
/// takes them, with the families `creature` and `creature-ability`): the lines' labels, the hint
/// table's pairs, morale's and luck's descriptions, the buildings' lines and the dismissal's
/// question. The effects' (`stats.hint.effect`, `stats.until.*`) and the cast button's
/// (`battle.control.spell-book`) are the battle's alone: no stack on the map has spells or casts.
pub const KEYS: [&str; 76] = [
    "stats.attack",
    "stats.defense",
    "stats.shots",
    "stats.damage",
    "stats.health",
    "stats.health-left",
    "stats.speed",
    "stats.hint.name",
    "stats.hint.count",
    "stats.hint.attack",
    "stats.hint.defense",
    "stats.hint.shots",
    "stats.hint.damage",
    "stats.hint.health",
    "stats.hint.health-left",
    "stats.hint.speed",
    "stats.hint.morale",
    "stats.hint.luck",
    "stats.hint.effects",
    "stats.hint.dismiss",
    "stats.hint.upgrade",
    "stats.hint.ok",
    "stats.hint.cast-original",
    "stats.help.name",
    "stats.help.count",
    "stats.help.attack",
    "stats.help.defense",
    "stats.help.shots",
    "stats.help.damage",
    "stats.help.health",
    "stats.help.health-left",
    "stats.help.speed",
    "stats.help.morale",
    "stats.help.luck",
    "stats.help.effects",
    "stats.help.dismiss",
    "stats.help.upgrade",
    "stats.help.ok",
    "stats.help.cast-original",
    "stats.morale.header",
    "stats.morale.good",
    "stats.morale.neutral",
    "stats.morale.bad",
    "stats.morale.none",
    "stats.morale.cursed",
    "stats.morale.unaffected",
    "stats.morale.alignments",
    "stats.morale.one-alignment",
    "stats.morale.undead",
    "stats.morale.in-group",
    "stats.morale.facing",
    "stats.morale.oppression",
    "stats.morale.minimum",
    "stats.morale.spells",
    "stats.morale.holy-good",
    "stats.morale.holy-evil",
    "stats.morale.fog-evil",
    "stats.morale.fog-good",
    "stats.morale.artifact",
    "stats.morale.skill",
    "stats.morale.temporary",
    "stats.luck.header",
    "stats.luck.good",
    "stats.luck.neutral",
    "stats.luck.bad",
    "stats.luck.none",
    "stats.luck.cursed",
    "stats.luck.hourglass",
    "stats.luck.clover",
    "stats.luck.halflings",
    "stats.luck.artifact",
    "stats.luck.skill",
    "stats.luck.temporary",
    "stats.building.name",
    "stats.building.line",
    QUESTION,
];

/// What the dialog needs to name and number a stack: the game's manifest (the handles' keys, the
/// town records' buildings), the rules, the battle's asset tables and the catalogue.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    /// The game's manifest.
    pub manifest: &'a GameManifest,
    /// The rules the game is played by.
    pub rules: &'a GameRuleset,
    /// The battle's asset tables (the creatures' DEFs and original numbers by key).
    pub tables: &'a Tables,
    /// The catalogue (the map client's: a creature's names by its original number).
    pub catalogue: &'a Catalogue,
}

/// Own hero `hero`'s army in `view`: on the map, or in a town's garrison.
pub(crate) fn own_army(view: &GameObservation, hero: u16) -> Option<&[ArmyStack]> {
    let adventure = &view.adventure;
    let on_map = adventure
        .heroes
        .iter()
        .find(|h| h.id == hero)
        .and_then(|h| h.own.as_ref());
    let held = || {
        adventure
            .garrison_heroes
            .iter()
            .find(|g| g.id == hero)
            .map(|g| &g.own)
    };
    on_map.or_else(held).map(|own| &own.army[..])
}

/// Creature handle `creature` as the descriptions read it (`h3_view::account::Member`): its
/// original number by its key in the battle's asset tables, its plural by that number (the map
/// catalogue's `creature.<n>`), its faction and whether it is undead.
fn member(sources: &Sources<'_>, creature: u16) -> Member {
    let original = sources
        .manifest
        .keys
        .creatures
        .get(usize::from(creature))
        .and_then(|k| sources.tables.creatures.get(k))
        .map(|e| u32::from(e.original));
    Member {
        original,
        plural: original.map(|n| {
            sources
                .catalogue
                .text(&format!("creature.{n}"), &Args::new().count(2))
        }),
        ruled: sources
            .rules
            .core()
            .creature(Handle::from_raw(creature))
            .map(|i| Ruled {
                faction: i.faction.map(|f| f.index()),
                undead: i.flags.contains(CreatureFlag::Undead),
            }),
    }
}

/// The plural of the creature of original number `number` (the record's +0x18): the pack's own
/// form for a count of many when it has no `_other`.
pub(crate) fn plural(catalogue: &Catalogue, number: u16) -> String {
    catalogue
        .known(&format!("creature.{number}_other"), &Args::new())
        .unwrap_or_else(|| {
            catalogue.text(&format!("creature.{number}"), &Args::new().count(PLURAL))
        })
}

/// What morale's and luck's descriptions tell of a stack's sources on the map (the module's
/// documentation): `info` its creature's core record, `this` its creature as the descriptions read
/// it, `army` its hero's army, `facts` its hero's facts.
fn account(
    sources: &Sources<'_>,
    view: &GameObservation,
    (facts, army): (&HeroFacts, &[ArmyStack]),
    (info, this): (&CreatureInfo, &Member),
) -> Account {
    let rules = sources.rules;
    let core = rules.core();
    let all: Vec<Member> = army.iter().map(|s| member(sources, s.creature)).collect();
    let machine = |s: &ArmyStack| {
        core.creature(Handle::from_raw(s.creature))
            .is_some_and(|i| i.flags.contains(CreatureFlag::WarMachine))
    };
    let aligned: Vec<Member> = army
        .iter()
        .zip(&all)
        .filter(|(s, _)| !machine(s))
        .map(|(_, m)| m.clone())
        .collect();
    // The Alliance's flag: any hero of the viewer's (those with facts) wears it.
    let worn = view
        .heroes
        .iter()
        .filter(|h| h.facts.is_some())
        .filter_map(|h| h.details.as_ref())
        .any(|d| {
            d.worn
                .iter()
                .flatten()
                .any(|a| a.artifact == ANGELIC_ALLIANCE.raw())
        });
    let joined: Vec<usize> = if worn {
        alliance_factions(rules).iter().map(|f| f.index()).collect()
    } else {
        Vec::new()
    };
    let effects = &facts.morale_luck[..];
    let keys = &sources.manifest.keys;
    let buildings = &sources.manifest.game_keys.buildings;
    let building = |faction: u16, index: u8| {
        buildings
            .get(usize::from(faction))
            .and_then(|b| b.get(usize::from(index)))
            .map(String::as_str)
    };
    let list = |kind: Kind| {
        shared::with_grail(
            shared::hero_list(effects, keys, kind),
            effects,
            &building,
            kind,
        )
    };
    let own = [(effects, true)];
    Account {
        town: info.faction.and_then(|f| u8::try_from(f.index()).ok()),
        no_morale: info.flags.contains(CreatureFlag::NoMorale),
        alignments: shared::alignments(&aligned, &joined),
        undead: shared::undead(&all),
        angels: shared::first_of(&all, &ANGELS),
        morale_minimum: shared::minimum(this, &MINOTAURS),
        luck_minimum: shared::minimum(this, &HALFLINGS),
        hourglass: shared::cap_artifact(&own, keys, sources.catalogue, Kind::Luck),
        oppression: shared::cap_artifact(&own, keys, sources.catalogue, Kind::Morale),
        hero_morale: list(Kind::Morale),
        hero_luck: list(Kind::Luck),
        ..Account::default()
    }
}

/// What the map's creature dialog shows of slot `slot` of own hero `hero` in `view`
/// (`creature_dialog_create` 0x5F3B50; the module's documentation), `modal` for a left click's
/// (the right button's held one has no buttons), its Dismiss offered (`dismiss`) and its Upgrade
/// offered and enabled (`upgrade`) as its caller says; none when the view holds no facts or army
/// stack of the hero at the slot, or the rules or the tables lack its creature.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    (hero, slot): (u16, u8),
    modal: bool,
    (dismiss, upgrade): (bool, Option<bool>),
) -> Option<Stats> {
    let (facts, army) = view
        .heroes
        .iter()
        .find(|h| h.id == hero)
        .and_then(|h| h.facts.as_ref())
        .zip(own_army(view, hero))?;
    let (now, stack) = facts
        .stacks
        .iter()
        .find(|s| s.slot == slot)
        .zip(army.iter().find(|s| s.slot == slot))?;
    let handle = Handle::from_raw(stack.creature);
    let rules = sources.rules;
    let key = sources
        .manifest
        .keys
        .creatures
        .get(usize::from(stack.creature));
    let ((info, creature), entry) = rules
        .core()
        .creature(handle)
        .zip(rules.battle().creature(handle))
        .zip(key.and_then(|k| sources.tables.creatures.get(k)))?;
    let number = entry.original;
    let catalogue = sources.catalogue;
    let this = member(sources, stack.creature);
    let shots = i32::from(creature.shots);
    let health = i32::try_from(now.health).unwrap_or(i32::MAX);
    Some(Stats {
        // The plural whatever the count (the record's +0x18, `creature_dialog_create` 0x5F3D44;
        // the battle's by the count: MCL-Q200), the pack's own form for a count of many when it
        // has no `_other`.
        name: plural(catalogue, number),
        def: entry.def.clone(),
        town: info.faction.and_then(|f| u8::try_from(f.index()).ok()),
        count: stack.count,
        attack: Pair {
            own: i32::from(creature.attack),
            now: i32::from(now.attack),
        },
        defense: Pair {
            own: i32::from(creature.defense),
            now: i32::from(now.defense),
        },
        shots: info.flags.contains(CreatureFlag::Shooter).then_some(Pair {
            own: shots,
            now: shots,
        }),
        damage: now.damage.map(i32::from),
        health: Pair {
            own: i32::try_from(creature.hit_points).unwrap_or(i32::MAX),
            now: health,
        },
        // Not shown on the map (`Form::Map`): a stack's top creature is whole outside battle.
        health_left: health,
        speed: Pair {
            own: i32::from(info.speed),
            now: i32::from(now.speed),
        },
        morale: i32::from(now.morale),
        luck: i32::from(now.luck),
        effects: Vec::new(),
        account: account(sources, view, (facts, army), (info, &this)),
        ability: Some(catalogue.text(&format!("creature-ability.{number}"), &Args::new())),
        cast: false,
        modal,
        form: Form::Map { dismiss, upgrade },
    })
}

/// The dismissal's question (GENRLTXT 13; `creature_dialog_proc` 0x5F4850) laid out as a yes/no
/// box (style 2: its yes Enter, its no Escape) with the message box's `layout` and fonts
/// (`medium`, `small`), framed in the colours of `player` (the viewing player's), in the profile
/// `bugs`: [`open`]'s `question`.
#[must_use]
pub fn question(
    layout: &MessageLayout,
    fonts: (&Font, &Font),
    catalogue: &Catalogue,
    (player, bugs): (u8, Bugs),
) -> MessageBox {
    message::layout(
        layout,
        fonts,
        &catalogue.text(QUESTION, &Args::new()),
        Style::OkCancel,
        None,
        (player, bugs),
    )
}

/// The dialog [`of`] shows of `at` (its hero and slot; `modal`, `offered` the Dismiss and the
/// Upgrade as [`of`] takes them), laid out with `layout` at `place` in the colours of `player`
/// (the viewing player's; the hero screen's place [`HERO_SCREEN`]), its hints and morale's and
/// luck's descriptions with the pictures' sizes `sizes` (the layout's `morale_described` and
/// `luck_described`), drawn and hinted in `memory`'s profile, which its opening may make forget
/// the item last hovered; `question` the dismissal's box ([`question`]). None as [`of`].
#[must_use]
pub fn open(
    sources: &Sources<'_>,
    view: &GameObservation,
    (at, modal, offered): ((u16, u8), bool, (bool, Option<bool>)),
    (layout, place, player, sizes): (&StatsLayout, [i32; 2], u8, [[i32; 2]; 2]),
    question: MessageBox,
    memory: &mut Memory,
) -> Option<Open> {
    let stats = of(sources, view, at, modal, offered)?;
    let bugs = memory.bugs();
    let texts = Texts::of(sources.catalogue);
    let window = h3_ui::stats::layout(layout, &texts, &stats, (place, player), bugs);
    let pictures: Described = [
        (layout.morale_described.clone(), sizes[0]),
        (layout.luck_described.clone(), sizes[1]),
    ];
    let hints = Hints::of(sources.catalogue, &stats, &pictures, bugs);
    Some(Open::new(Modal::new(window, hints, memory), question, at))
}

/// What an input did to the open dialog, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed (a button down or up, the question asked or answered no): draw it
    /// again.
    Changed,
    /// The dialog closed by its button `id`: the OK (`h3_ui::stats::OK`) or the Upgrade
    /// (`h3_ui::stats::UPGRADE`, its caller's to answer: the module's documentation).
    Closed(u16),
    /// The dismissal's yes: the dialog closed (`creature_dialog` clears the slot on the result
    /// 0x7803), the engine's command the host sends (`Manage::Army`, `ArmyCommand::Dismiss` of
    /// the hero's slot).
    Dismissed(GameCommand),
}

/// The map's creature dialog open (`creature_dialog_run` 0x5F47F0 over its procedure 0x5F4850)
/// with its Dismiss's question: a state its host drives as the battle's [`Modal`] and the message
/// box (`h3_ui::message::Open`), each input answering what the host does next ([`Answer`]). The
/// press, the moves, the release and the keys go to the dialog until its Dismiss clicks, then to
/// the question over it ("dismiss this army?", a yes/no box) until its yes (the dismissal:
/// [`Answer::Dismissed`]) or its no (back to the dialog). The hints, the descriptions and their
/// popup are the dialog's own ([`Self::hover`], [`Modal::describe`], [`Modal::held_input`]): none
/// while the question is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The dialog and what its input did to it.
    pub modal: Modal,
    /// The question over it while asked.
    pub asked: Option<message::Open>,
    /// The question as its host laid it out.
    question: MessageBox,
    /// The stack: its hero and slot.
    at: (u16, u8),
}

impl Open {
    /// The dialog `modal` open on own hero `at.0`'s slot `at.1`, `question` its dismissal's box
    /// ([`question`]).
    #[must_use]
    pub const fn new(modal: Modal, question: MessageBox, at: (u16, u8)) -> Self {
        Self {
            modal,
            asked: None,
            question,
            at,
        }
    }

    /// The left button pressed at `point`: a button of the question's, else the dialog's (its
    /// OK, Dismiss or Upgrade; a disabled one takes no press), goes down.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        let outcome = match &mut self.asked {
            Some(asked) => asked.press(point),
            None => self.modal.press(point),
        };
        self.answer(outcome)
    }

    /// The mouse moved to `point`: the button held follows it on or off.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        let outcome = match &mut self.asked {
            Some(asked) => asked.moved(point),
            None => self.modal.moved(point),
        };
        self.answer(outcome)
    }

    /// The left button released: the button held clicks when the mouse is still over it.
    pub fn release(&mut self) -> Answer {
        let outcome = match &mut self.asked {
            Some(asked) => asked.release(),
            None => self.modal.release(),
        };
        self.answer(outcome)
    }

    /// A key down giving `key` (`by` the key whose release clicks): the question's yes (Enter)
    /// or no (Escape) while asked, else the dialog's OK (Enter and Escape alike, its
    /// `iOKAY.def`'s).
    pub fn key(&mut self, key: message::Key, by: &str) -> Answer {
        let outcome = match &mut self.asked {
            Some(asked) => asked.key(key, by),
            None => self.modal.key(by),
        };
        self.answer(outcome)
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let outcome = match &mut self.asked {
            Some(asked) => asked.key_up(by),
            None => self.modal.key_up(by),
        };
        self.answer(outcome)
    }

    /// The mouse moved to `point` over the dialog: its status line and cursor follow the item
    /// under it ([`Modal::hover`]); nothing while the question is asked. Whether anything changed.
    pub fn hover(&mut self, memory: &mut Memory, point: [i32; 2]) -> bool {
        self.asked.is_none() && self.modal.hover(memory, point)
    }

    /// The input's `outcome` as the host's answer: the Dismiss's click asks the question, its yes
    /// dismisses, its no takes it away; the dialog's other clicks close it.
    fn answer(&mut self, outcome: Outcome) -> Answer {
        let id = match outcome {
            Outcome::Nothing => return Answer::Nothing,
            Outcome::Changed => return Answer::Changed,
            Outcome::Closed(id) => id,
        };
        match (self.asked.take(), id) {
            (Some(_), message::YES) => Answer::Dismissed(self.command()),
            (Some(_), _) => Answer::Changed,
            (None, DISMISS) => {
                self.asked = Some(message::Open::new(self.question.clone()));
                Answer::Changed
            }
            (None, id) => Answer::Closed(id),
        }
    }

    /// The engine's dismissal of the dialog's stack (`Manage::Army`, `ArmyCommand::Dismiss`).
    const fn command(&self) -> GameCommand {
        let (hero, slot) = self.at;
        GameCommand::Manage {
            manage: Manage::Army {
                command: ArmyCommand::Dismiss {
                    at: ArmySlot {
                        army: ArmyRef::Hero { hero },
                        slot,
                    },
                },
            },
        }
    }
}
