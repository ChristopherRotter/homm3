//! The creature dialog on the adventure map (E24 M6 T1b1, `docs/epics/E24-design-m6.md` §6.1:
//! `creature_dialog_create` 0x5F3B50 over the procedure both dialogs share, which `h3_ui::stats`
//! draws): what it shows of a stack of an own hero's army ([`of`]), from the view (the hero's
//! facts, `HeroInfo::facts`: GAM-HER-004, GAM-HER-005; its army), the game's rules (the creature's
//! own numbers, town and flags), the battle's asset tables (the creature's DEF and original number)
//! and the catalogue; laid out where its caller puts it, in the colours the caller names (the
//! viewing player's, `viewing_player` 0x4CEA20 at 0x5F3D04; the hero screen's place
//! [`HERO_SCREEN`]): [`open`]; and the dialog's input with its Dismiss's question ([`Open`]: "dismiss
//! this army?", GENRLTXT 13, a yes/no box over it whose yes answers with the engine's dismissal).
//! Since E24 M6 T1c2 the army dialog opens it in play (`crate::army`: a stack of the hero's, or of
//! the dialog's group, [`Whose::Group`], with no hero), as T3's hero screen, T4's meeting and M7's
//! town screen do, each with its own offer of the Dismiss and the Upgrade.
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
//!   from its facts' effects (`HeroFacts::morale_luck`; the engine names it there since E09 T83b,
//!   TWN-GRB-002).
//! - **The Upgrade** ([`Upgrade`], its question laid out by the host; [`open`]): its click asks the
//!   question, whose Yes closes the dialog with the engine's command ([`Answer::Command`]). On a
//!   town's bars the engine's own offer, asked with the town screen's facts ([`upgrade`]; E24 M7
//!   R6), and `TownCommand::Upgrade { town, army, slot, target }`; since E24 M6 (design-m6 §6.71)
//!   away from a town too, where an own hero's specialty raises the stack ([`specialty`]: Gelu's
//!   and Dracon's), and `Manage::Upgrade` (GAM-MAN-004): the hero screen, the meeting, the army
//!   dialog and a garrison's exchange.
//!
//! - **Recorded** (T1b1 part two, `h3map.py creature`: eight recordings over the original's hero
//!   screen, each exact): the name the plural for any count (the record's +0x18, 0x5F3D44; in
//!   the client's profile by the count as the battle's, the singular for one: MCL-Q200; a
//!   creature type's, no count shown, stays the plural), the creature's picture its battle DEF
//!   (the battle's asset tables), morale's and luck's frames the B DEFs' (CLT-Q36: the layout's
//!   `morale_frames` and `luck_frames`), the descriptions' boxes, the Dismiss's question, the held
//!   dialog.
//!   *The host's:* the creature's steps (`h3_ui::stats::Steps`, as the battle's `Open` holds them)
//!   and the buttons disabled for a current player not human at this computer (0x5F47F0).
//!
//! - **A creature type's** (E24 M6 T2b, design §6.4: `creature_type_dialog_create` 0x5F4210,
//!   read; the recruit dialog's cards at [`TYPE_AT`]): [`of_type`] and [`open_type`], no stack:
//!   the creature's own numbers twice, its plural, no count, no morale and luck, no Dismiss nor
//!   Upgrade (`h3_ui::stats::Form::Type`); run modally with its OK or held by the right button.
//!   The four elementals' neutral frame of a game of RoE's version (0x5F4421) is an RoE campaign's
//!   alone, which no client plays: an RoE map is played by SoD's version (E24 M6 T9, §6.59).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_assets::fnt::Font;
use h3_content::{CreatureFlag, CreatureInfo, FactionId};
use h3_game::GameRuleset;
use h3_game::facts::{
    SPIRIT_OF_OPPRESSION, alliance_factions, base_morale, stack_luck, stack_morale,
};
use h3_kernel::Handle;
use h3_protocol::wire::MoraleLuck;
use h3_protocol::wire::game::{
    ArmyCommand, ArmyRef, ArmySlot, ArmyStack, Decision, GameCommand, GameManifest,
    GameObservation, HeroFacts, Manage, StackFacts, TownArmy, TownCommand, UpgradeOffer,
};
use h3_render::Bugs;
use h3_ui::message::{self, MessageBox, MessageLayout, Outcome, Picture, Style};
use h3_ui::stats::{
    Account, Building, DISMISS, Described, Form, HeroList, Hints, Memory, Modal, Pair, Stats,
    StatsLayout, Texts, UPGRADE,
};
use h3_ui::text::{Args, Catalogue};
use h3_view::account::{self as shared, ANGELS, HALFLINGS, Kind, MINOTAURS, Member, Ruled};
use h3_view::tables::Tables;

use crate::finds;
use crate::popup::pictures;

/// The dialog's place on the hero screen (`hero_screen_proc` 0x4DDA3F: (119, 20)).
pub const HERO_SCREEN: [i32; 2] = [119, 20];

/// A creature type's dialog's place over the recruit dialog (`recruit_dialog_proc` 0x550FB3:
/// (119, 32)).
pub const TYPE_AT: [i32; 2] = [119, 32];

/// A count whose form is the plural (the name's fallback, [`of`]).
const PLURAL: i64 = 2;

/// The dismissal's question's key (GENRLTXT 13).
pub const QUESTION: &str = "stats.dismiss";

/// The Upgrade's question's key (GENRLTXT 208, no format; E24 M7 T6d3).
pub const UPGRADE_QUESTION: &str = "stats.upgrade";

/// Gold's resource (the treasury's last; `message_box_picture`'s type 6).
const GOLD: u16 = 6;

/// The catalogue's keys the dialog shows (`clients/text/keys.toml`; the map client's catalogue
/// takes them, with the families `creature` and `creature-ability`): the lines' labels, the hint
/// table's pairs, morale's and luck's descriptions, the buildings' lines, the dismissal's question
/// and since E24 M7 T6d3 the Upgrade's. The effects' (`stats.hint.effect`, `stats.until.*`) and
/// the cast button's (`battle.control.spell-book`) are the battle's alone: no stack on the map has
/// spells or casts.
pub const KEYS: [&str; 77] = [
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
    UPGRADE_QUESTION,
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

/// Own hero `hero`'s army in `view`: on the map, or in a town's garrison; since E24 M6 T4b3b an
/// ally's hero's the view gives (`HeroInfo::army`: GAM-TEM-004, the meeting's other hero's).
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
    let allied = || {
        view.heroes
            .iter()
            .find(|h| h.id == hero)
            .and_then(|h| h.quick.as_ref())
            .and_then(|quick| quick.army.as_deref())
    };
    on_map
        .or_else(held)
        .map(|own| &own.army[..])
        .or_else(allied)
}

/// Whose stack the dialog shows (E24 M6 T1c2): an own hero's army's, or the group of the
/// viewer's open army dialog (`Decision::ArmyDialog`'s: the army dialog's upper bar, which has no
/// hero, design §6.3); since E24 M6 T4a an open exchange's map garrison's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    /// Own hero `0`'s army.
    Hero(u16),
    /// The open army dialog's group.
    Group,
    /// Town `0`'s own garrison (E24 M7 T3b, the town screen's upper bar without a garrison hero:
    /// `creature_dialog` with no hero, its numbers the creature's own as the group's).
    Garrison(u16),
    /// The map garrison whose exchange is open (E24 M6 T4a, `Decision::Exchange`'s army: the
    /// exchange's upper bar, `creature_dialog` with neither a hero nor a town, its numbers the
    /// creature's own as the group's; without its object index since E12 T44).
    MapGarrison,
    /// The army the Thieves' Guild copied for its own best creature (E24 M7 T6b3,
    /// `thieves_guild_proc` 0x5C9930: `creature_dialog` with neither a hero nor a town, its
    /// numbers the creature's own as the group's): own hero `0`'s.
    CopiedHero(u16),
    /// The same of own town `0`'s garrison (a town's shown army without a garrison hero).
    CopiedGarrison(u16),
    /// Own hero `0`'s army on town `1`'s bars (E24 M7 T6d3, design-m7 §7.52: the town screen's
    /// garrison hero's or visitor's, `creature_dialog` 0x4C6C50 with the hero and the town): the
    /// hero's facts with the town's morale and luck.
    InTown(u16, u16),
    /// Hero `0`'s army on town `1`'s bars without its hero (E24 L10, design-last §9.102: the
    /// Kingdom Overview's towns page, `creature_dialog` 0x4C6C50 with no hero and the town
    /// whatever hero leads the stacks, 0x51F629, 0x51F683): its numbers the creature's own with
    /// the town's morale and luck, as a town's own garrison's.
    Unled(u16, u16),
}

/// A stack's place: whose army and its slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct At {
    /// Whose army.
    pub whose: Whose,
    /// The slot, from 0.
    pub slot: u8,
}

impl From<(u16, u8)> for At {
    /// Own hero `hero`'s slot `slot`.
    fn from((hero, slot): (u16, u8)) -> Self {
        Self {
            whose: Whose::Hero(hero),
            slot,
        }
    }
}

impl At {
    /// The slot as the engine's commands name it.
    #[must_use]
    pub const fn slot(self) -> ArmySlot {
        let army = match self.whose {
            Whose::Hero(hero)
            | Whose::CopiedHero(hero)
            | Whose::InTown(hero, _)
            | Whose::Unled(hero, _) => ArmyRef::Hero { hero },
            Whose::Group => ArmyRef::Group {},
            Whose::Garrison(town) | Whose::CopiedGarrison(town) => ArmyRef::Garrison { town },
            Whose::MapGarrison => ArmyRef::MapGarrison {},
        };
        ArmySlot {
            army,
            slot: self.slot,
        }
    }
}

/// The group of the viewer's open army dialog in `view` (`Decision::ArmyDialog`), none without
/// one.
pub(crate) fn group(view: &GameObservation) -> Option<&[ArmyStack]> {
    match &view.decision {
        Some(Decision::ArmyDialog { group, .. }) => Some(group),
        _ => None,
    }
}

/// The army `whose` names in `view`: an own hero's ([`own_army`]), the open army dialog's group
/// ([`group`]), a town's garrison, or the map garrison of the open exchange.
pub(crate) fn army_of(view: &GameObservation, whose: Whose) -> Option<&[ArmyStack]> {
    match whose {
        Whose::Hero(hero)
        | Whose::CopiedHero(hero)
        | Whose::InTown(hero, _)
        | Whose::Unled(hero, _) => own_army(view, hero),
        Whose::Group => group(view),
        Whose::Garrison(town) | Whose::CopiedGarrison(town) => view
            .towns
            .iter()
            .find(|t| t.town == town)
            .and_then(|t| t.garrison.army.as_deref()),
        Whose::MapGarrison => match &view.decision {
            Some(Decision::Exchange { army, .. }) => Some(army),
            _ => None,
        },
    }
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

/// The singular of the creature of original number `number`: the client's name of a stack whose
/// count, shown beside it, is one (MCL-Q200, the user: the singular only where the number is
/// known; everywhere else [`plural`]).
pub(crate) fn singular(catalogue: &Catalogue, number: u16) -> String {
    catalogue.text(&format!("creature.{number}"), &Args::new().count(1))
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

/// Whether one of the viewer's heroes in `view` wears the Angelic Alliance (its own heroes' facts:
/// `HeroFacts::alliance`, any hero of their owner): the flag `creature_dialog` 0x4C6C50 passes with
/// a town and no hero (0x4C6DF5: its owner's, `player_hero_wears_artifact` 0x4BACB0). With a hero
/// it is that hero's facts' own, an ally's met hero's too (E24 M6 T9, GAM-HER-005, GAM-TEM-003);
/// with neither a hero nor a town it passes none (the army dialog's group, 0x4C6E1D).
fn alliance_worn(view: &GameObservation) -> bool {
    let adventure = &view.adventure;
    // A hero not on the map (a town's garrison hero with facts) is its town's owner's: the
    // viewer's, an ally's at its town's visit (E24 M7 T9); one on the map another's in an open
    // meeting.
    let held = |id: u16| {
        let mut garrisoned = adventure.garrison_heroes.iter().filter(|g| g.id == id);
        let at = garrisoned.next().map(|g| g.town);
        let town = view.towns.iter().find(|t| Some(t.town) == at);
        town.and_then(|t| t.owner)
    };
    let allys = |id: u16| {
        let on_map = adventure.heroes.iter().find(|h| h.id == id);
        let owner = on_map.map(|h| h.owner).or_else(|| held(id));
        owner.is_some_and(|owner| owner != adventure.viewer)
    };
    (view.heroes.iter())
        .filter(|h| !allys(h.id))
        .filter_map(|h| h.facts.as_ref())
        .any(|facts| facts.alliance)
}

/// A hero's morale or luck list (`kind`) from its facts' `effects` (`HeroFacts::morale_luck`):
/// its changes, the listed artifacts and the skill they name by the manifest's keys, and the
/// owner's Grail building by its key in its faction's town record (E17 M6 T3c3); the creature
/// dialog's hero part and, since E24 M6 T3b2b1, the hero screen's morale and luck boxes.
pub(crate) fn hero_list(sources: &Sources<'_>, effects: &[MoraleLuck], kind: Kind) -> HeroList {
    let buildings = &sources.manifest.game_keys.buildings;
    let building = |faction: u16, index: u8| {
        buildings
            .get(usize::from(faction))
            .and_then(|b| b.get(usize::from(index)))
            .map(String::as_str)
    };
    shared::with_grail(
        shared::hero_list(effects, &sources.manifest.keys, kind),
        effects,
        &building,
        kind,
    )
}

/// What morale's and luck's descriptions tell of a stack's sources on the map (the module's
/// documentation): `info` its creature's core record, `this` its creature as the descriptions read
/// it, `army` its army, `effects` its hero's morale and luck effects (none without a hero),
/// `worn` the Alliance's flag ([`alliance_worn`]).
fn account(
    sources: &Sources<'_>,
    (effects, army, worn): (&[MoraleLuck], &[ArmyStack], bool),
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
    let joined: Vec<usize> = if worn {
        alliance_factions(rules).iter().map(|f| f.index()).collect()
    } else {
        Vec::new()
    };
    let keys = &sources.manifest.keys;
    let list = |kind: Kind| hero_list(sources, effects, kind);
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

/// What the map's creature dialog shows of stack `at` in `view` (`creature_dialog_create`
/// 0x5F3B50; the module's documentation): an own hero's (its slot `(hero, slot)`) with the hero's
/// facts, or since E24 M6 T1c2 the open army dialog's group's ([`Whose::Group`]: no hero, so its
/// numbers the creature's own, its morale the group's base with no hero and no Alliance, its luck
/// none, `creature_dialog` 0x4C6C50 with neither a hero nor a town); `modal` for a left click's
/// (the right button's held one has no buttons), its Dismiss offered (`dismiss`) and its Upgrade
/// offered and enabled (`upgrade`) as its caller says; its name in the profile `bugs`; none when
/// the view holds no facts or army stack there, or the rules or the tables lack its creature.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    At { whose, slot }: At,
    modal: bool,
    (dismiss, upgrade): (bool, Option<bool>),
    bugs: Bugs,
) -> Option<Stats> {
    let army = army_of(view, whose)?;
    let stack = army.iter().find(|s| s.slot == slot)?;
    let town = match whose {
        Whose::InTown(_, town) | Whose::Garrison(town) | Whose::Unled(_, town) => {
            town_siege(sources.rules, view, town)
        }
        _ => None,
    };
    let (now, effects, worn) = match whose {
        Whose::Hero(hero) | Whose::InTown(hero, _) => {
            let facts = view
                .heroes
                .iter()
                .find(|h| h.id == hero)
                .and_then(|h| h.facts.as_ref())?;
            let now = facts.stacks.iter().find(|s| s.slot == slot)?;
            // An ally's visitor's (E24 M7 T9): the town screen's answer's, the town in them; its
            // details not told.
            let answered = matches!(whose, Whose::InTown(..))
                && (view.heroes.iter()).any(|h| h.id == hero && h.details.is_none());
            let worn = facts.alliance;
            let now = match whose {
                Whose::InTown(..) if !answered => {
                    let spirit = wears(view, hero, SPIRIT_OF_OPPRESSION.raw());
                    in_town(
                        sources,
                        (army, stack, facts),
                        (*now, bonus(town.as_ref()), worn, spirit),
                    )
                }
                _ => *now,
            };
            (now, &facts.morale_luck[..], worn)
        }
        Whose::Group | Whose::MapGarrison | Whose::CopiedHero(_) | Whose::CopiedGarrison(_) => {
            let facts = group_facts(sources, army, stack, (&[], (0, 0)))?;
            (facts, &[][..], false)
        }
        // A town's own garrison (E24 M7 T3b): no hero passed, but the town and its owner's
        // Alliance (0x4C6DF5): the town's morale and luck and the Alliance's factions joined.
        Whose::Garrison(_) | Whose::Unled(..) => {
            let worn = alliance_worn(view);
            let join: Vec<FactionId> = alliance_factions(sources.rules)
                .into_iter()
                .filter(|_| worn)
                .collect();
            let facts = group_facts(sources, army, stack, (&join, bonus(town.as_ref())))?;
            (facts, &[][..], worn)
        }
    };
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
        name: if bugs == Bugs::Fixed && stack.count == 1 {
            singular(catalogue, number)
        } else {
            plural(catalogue, number)
        },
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
        account: Account {
            siege_morale: siege_buildings(sources, town.as_ref(), Kind::Morale),
            siege_luck: siege_buildings(sources, town.as_ref(), Kind::Luck),
            ..account(sources, (effects, army, worn), (info, &this))
        },
        ability: Some(catalogue.text(&format!("creature-ability.{number}"), &Args::new())),
        cast: false,
        modal,
        form: Form::Map { dismiss, upgrade },
    })
}

/// What a creature type's dialog shows of creature `creature` (a content handle; E24 M6 T2b,
/// `creature_type_dialog_create` 0x5F4210, read: the module's documentation): its own numbers
/// as each line's two (the battle part's attack, defense, shots and health, the core's speed;
/// its damage), its plural, no count, no morale and luck, its ability text; `modal` for a left
/// click's (its OK), not for the right button's held one. None when the rules or the battle's
/// asset tables lack it.
#[must_use]
pub fn of_type(sources: &Sources<'_>, creature: u16, modal: bool) -> Option<Stats> {
    let handle = Handle::from_raw(creature);
    let rules = sources.rules;
    let key = sources.manifest.keys.creatures.get(usize::from(creature));
    let ((info, battle), entry) = rules
        .core()
        .creature(handle)
        .zip(rules.battle().creature(handle))
        .zip(key.and_then(|k| sources.tables.creatures.get(k)))?;
    let own = |v: i32| Pair { own: v, now: v };
    let shots = i32::from(battle.shots);
    let health = i32::try_from(battle.hit_points).unwrap_or(i32::MAX);
    let number = entry.original;
    Some(Stats {
        name: plural(sources.catalogue, number),
        def: entry.def.clone(),
        town: info.faction.and_then(|f| u8::try_from(f.index()).ok()),
        count: 0,
        attack: own(i32::from(battle.attack)),
        defense: own(i32::from(battle.defense)),
        shots: info
            .flags
            .contains(CreatureFlag::Shooter)
            .then_some(own(shots)),
        damage: [battle.damage_min, battle.damage_max].map(i32::from),
        health: own(health),
        health_left: health,
        speed: own(i32::from(info.speed)),
        morale: 0,
        luck: 0,
        effects: Vec::new(),
        account: Account::default(),
        ability: Some(
            sources
                .catalogue
                .text(&format!("creature-ability.{number}"), &Args::new()),
        ),
        cast: false,
        modal,
        form: Form::Type,
    })
}

/// A creature type's dialog of `creature` ([`of_type`]; `modal` its OK) laid out with `layout`
/// at `place` ([`TYPE_AT`] over the recruit dialog) in the colours of `player` (the viewing
/// player's, 0x5F439D), its hints with the descriptions' pictures' sizes `sizes`, drawn and
/// hinted in `memory`'s profile: the dialog its host drives (`h3_ui::stats::Modal`; held, the
/// host shows it while the right button is). None as [`of_type`].
#[must_use]
pub fn open_type(
    sources: &Sources<'_>,
    (creature, modal): (u16, bool),
    (layout, place, player, sizes): (&StatsLayout, [i32; 2], u8, [[i32; 2]; 2]),
    memory: &mut Memory,
) -> Option<Modal> {
    let stats = of_type(sources, creature, modal)?;
    let bugs = memory.bugs();
    let texts = Texts::of(sources.catalogue);
    let window = h3_ui::stats::layout(layout, &texts, &stats, (place, player), bugs);
    let pictures: Described = [
        (layout.morale_described.clone(), sizes[0]),
        (layout.luck_described.clone(), sizes[1]),
    ];
    let hints = Hints::of(sources.catalogue, &stats, &pictures, bugs);
    Some(Modal::new(window, hints, memory))
}

/// The facts of stack `stack` of the open army dialog's group `group` (E24 M6 T1c2; design
/// §6.3): `creature_dialog` 0x4C6C50 passes no hero, no town and no Alliance (0x4C6E1D), so its
/// numbers are the creature's own (no `hero_bonuses_to_stack`), its morale the engine's
/// `stack_morale` of the group's base (`base_morale`, no faction joined), its luck `stack_luck` of
/// none: the engine's derivations (`h3_game::facts`, GAM-HER-005), not a copy. None when the rules
/// lack its creature.
///
/// Since E24 M7 T3b a town's own garrison too: `join` the factions its owner's Angelic Alliance
/// joins, `town` the town's morale (`stack_base_morale` 0x44AE60 with the town) added to the base
/// and since E24 M7 T9 its luck (`stack_base_luck` 0x44B2D0 with the town, no hero): [`bonus`].
fn group_facts(
    sources: &Sources<'_>,
    group: &[ArmyStack],
    stack: &ArmyStack,
    (join, (town_morale, town_luck)): (&[FactionId], (i32, i32)),
) -> Option<StackFacts> {
    let rules = sources.rules;
    let handle = Handle::from_raw(stack.creature);
    let creature = rules.battle().creature(handle)?;
    let base = base_morale(
        rules,
        group.iter().map(|s| Handle::from_raw(s.creature)),
        join,
    ) + town_morale;
    let morale = stack_morale(rules, handle, base, false);
    Some(StackFacts {
        slot: stack.slot,
        attack: creature.attack,
        defense: creature.defense,
        damage: [creature.damage_min, creature.damage_max],
        health: creature.hit_points,
        speed: creature.speed,
        // Within `i8` after the clamp; the luck within ±3.
        morale: i8::try_from(morale.clamp(-128, 127)).unwrap_or_default(),
        luck: i8::try_from(stack_luck(rules, handle, town_luck)).unwrap_or_default(),
    })
}

/// What town `town` of `view` gives the stacks on its bars (E24 M7 T3b, design-m7 §7.22; T6d3 its
/// luck; T9, §7.97, for the descriptions too), with its faction: `creature_dialog` 0x4C6C50 passes
/// the town to the numbers (`stack_base_morale` 0x44AE60: the Tavern's +1, a Castle's Brotherhood
/// of the Sword's +2; `stack_base_luck` 0x44B2D0: a Rampart's Fountain of Fortune's +2, once ever
/// built) and to the descriptions (0x44B960, 0x44C1C0), as a siege does for its defender: the
/// engine's (`h3_towns::siege`, TWN-SIE-003), not a copy; none for a town whose buildings the
/// view does not show.
fn town_siege(rules: &GameRuleset, view: &GameObservation, town: u16) -> Option<Gives> {
    let town = view.towns.iter().find(|t| t.town == town)?;
    let buildings = town.buildings.as_ref()?;
    let set = crate::town::played::set_of;
    let built = h3_towns::Town::new(
        FactionId::from_raw(town.faction),
        set(buildings.built.0),
        set(buildings.forbidden.0),
    );
    let siege = h3_towns::siege(&built, rules.towns());
    Some(Gives {
        faction: town.faction,
        morale: siege.morale(),
        luck: siege.luck(),
        buildings: (siege.bonuses.iter())
            .map(|b| (b.building, [b.morale, b.luck]))
            .collect(),
    })
}

/// What a town gives the stacks on its bars ([`town_siege`]): the morale and the luck summed, and
/// each building that changes one (its index in the faction's record) with its two changes.
struct Gives {
    faction: u16,
    morale: i32,
    luck: i32,
    buildings: Vec<(u8, [i8; 2])>,
}

/// The morale and the luck `town` gives; 0 without one.
fn bonus(town: Option<&Gives>) -> (i32, i32) {
    town.map_or((0, 0), |town| (town.morale, town.luck))
}

/// The buildings of `town` that `kind`'s description names (`stats.building`'s lines), in the
/// original's order, by their keys in the faction's town record: the battle's dialog's rule
/// (`h3_battle_client::stats`), on the engine's bonuses.
fn siege_buildings(sources: &Sources<'_>, town: Option<&Gives>, kind: Kind) -> Vec<Building> {
    let Some(town) = town else {
        return Vec::new();
    };
    let keys = (sources.manifest.game_keys.buildings).get(usize::from(town.faction));
    let changing: Vec<&str> = (town.buildings.iter())
        .filter(|(_, [morale, luck])| match kind {
            Kind::Morale => *morale != 0,
            Kind::Luck => *luck != 0,
        })
        .filter_map(|&(building, _)| keys.and_then(|k| k.get(usize::from(building))))
        .map(String::as_str)
        .collect();
    let order: &[(&str, Building)] = match kind {
        Kind::Morale => &[
            ("tavern", Building::Tavern),
            ("brotherhood_of_the_sword", Building::Brotherhood),
        ],
        Kind::Luck => &[("fountain_of_fortune", Building::Fountain)],
    };
    (order.iter().filter(|(key, _)| changing.contains(key)))
        .map(|&(_, building)| building)
        .collect()
}

/// The numbers `now` of a stack `stack` of a hero whose `facts` the view gives, of its army
/// `army`, in a town that gives `town` ([`bonus`]; E24 M7 T6d3, design-m7 §7.52: `creature_dialog`
/// 0x4C6C50 with the hero and the town, `stack_base_morale` 0x44AE60 and `stack_base_luck`
/// 0x44B2D0): its morale the engine's `stack_morale` of the hero's base as the engine's
/// `hero_facts` sums it (the army's base, the Alliance's factions joined when `worn`, and the
/// hero's own) with the town's morale added, the Spirit of Oppression's cap when the hero wears it
/// (`spirit`); its luck `stack_luck` of the hero's own with the town's added, of 0 when the hero
/// wears the Hourglass of the Evil Hour (0x44B2EB, before the hero's and the town's: E24 M7 T9,
/// design-m7 §7.97). The rest the hero's facts'.
fn in_town(
    sources: &Sources<'_>,
    (army, stack, facts): (&[ArmyStack], &ArmyStack, &HeroFacts),
    (now, (town_morale, town_luck), worn, spirit): (StackFacts, (i32, i32), bool, bool),
) -> StackFacts {
    let rules = sources.rules;
    let join: Vec<FactionId> = alliance_factions(rules)
        .into_iter()
        .filter(|_| worn)
        .collect();
    let creatures = army.iter().map(|s| Handle::from_raw(s.creature));
    let base = base_morale(rules, creatures, &join) + i32::from(facts.morale) + town_morale;
    let handle = Handle::from_raw(stack.creature);
    let morale = stack_morale(rules, handle, base, spirit);
    let hourglass = (facts.morale_luck.iter()).any(|e| matches!(e, MoraleLuck::LuckAtMost { .. }));
    let own = if hourglass {
        0
    } else {
        i32::from(facts.luck) + town_luck
    };
    let luck = stack_luck(rules, handle, own);
    StackFacts {
        // Within `i8` after the clamp; the luck within ±3.
        morale: i8::try_from(morale.clamp(-128, 127)).unwrap_or_default(),
        luck: i8::try_from(luck).unwrap_or_default(),
        ..now
    }
}

/// Whether own hero `hero` of `view` wears `artifact` (its details' worn artifacts).
fn wears(view: &GameObservation, hero: u16, artifact: u16) -> bool {
    view.heroes
        .iter()
        .filter(|h| h.id == hero)
        .filter_map(|h| h.details.as_ref())
        .any(|d| d.worn.iter().flatten().any(|a| a.artifact == artifact))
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

/// The Upgrade the creature dialog offers (E24 M7 T6d3, design-m7 §7.53; `creature_dialog`
/// 0x4C6C50 with the town or a specialist's hero, survey `E09-hero-buildings.md` §8.2, §8.3 and
/// §8.5): the creature the stack becomes, its price and whether the treasury holds it (the button
/// enabled), and the engine's command its question's Yes sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upgrade {
    /// The creature the stack becomes (a content handle).
    pub target: u16,
    /// The price: each resource (its handle, the treasury's index) with its amount, in the core's
    /// order, none at 0 (the engine's: the difference times the count).
    pub price: Vec<(u16, u32)>,
    /// Whether the treasury holds every amount of the price (else the button disabled: state 14,
    /// recorded, `castle-upgrade`'s visitor's Angels).
    pub enabled: bool,
    /// The engine's upgrade (`TownCommand::Upgrade`, TWN-UPG-001, protocol v101; away from a town
    /// `Manage::Upgrade`, GAM-MAN-004, v156).
    pub command: GameCommand,
}

/// An [`Upgrade`] with its question laid out ([`upgrade_question`]).
pub type Offer = (Upgrade, MessageBox);

/// How a host lays the question of an [`Upgrade`] out: none where a picture does not decode.
pub type Asks<'a> = &'a dyn Fn(&Upgrade) -> Option<MessageBox>;

impl Upgrade {
    /// The pictures of its question (`creature_dialog_proc` 0x5F4D7F to 0x5F4DFB, read at T6d1):
    /// gold's (`message_box_picture`'s type 6) with the price's gold, then the highest-numbered
    /// other resource (0 to 5) with an amount above 0, if any (a price of two rare resources shows
    /// one: none of the base game's has two); each its type and amount.
    #[must_use]
    pub fn pictures(&self) -> Vec<(u32, i32)> {
        let amount = |resource: u16| {
            self.price
                .iter()
                .find(|&&(r, _)| r == resource)
                .map_or(0, |&(_, a)| i32::try_from(a).unwrap_or(i32::MAX))
        };
        let rare = (0..GOLD).rev().find(|&r| amount(r) > 0);
        core::iter::once(GOLD)
            .chain(rare)
            .map(|r| (u32::from(r), amount(r)))
            .collect()
    }
}

/// The Upgrade the creature dialog of stack `at` on a town's bar offers (E24 M7 T6d3, design-m7
/// §7.53; since R6, §7.85, the engine's own offer): of `offers`, the town screen's
/// (`GameQuery::TownScreen`'s `upgrades`, protocol v158: every upgrade of the bars' stacks that
/// `TownCommand::Upgrade` takes, with its price and whether the viewer's treasury holds it), the
/// first of the stack in `army` (the upper bar's or the visitor's): a specialist's target (Gelu's,
/// Dracon's) before the town's, as the original's town screen, which passes the row's hero
/// (`creature_dialog` 0x4C6D5B to 0x4C6DEB). None for a stack of another army than a town bar's
/// ([`Whose::InTown`], [`Whose::Garrison`]), an empty slot, a stack the engine offers nothing, and
/// where the offer is for another stack than the view shows there (its creature or its count: a
/// server's answer older than the last move, asked again after it).
#[must_use]
pub fn upgrade(
    view: &GameObservation,
    (at, army): (At, TownArmy),
    offers: &[UpgradeOffer],
) -> Option<Upgrade> {
    let town = match at.whose {
        Whose::InTown(_, town) | Whose::Garrison(town) | Whose::Unled(_, town) => town,
        _ => return None,
    };
    let stack = army_of(view, at.whose)?
        .iter()
        .find(|s| s.slot == at.slot)?;
    let of = (army, at.slot, stack.creature, stack.count);
    let offer = (offers.iter()).find(|o| (o.army, o.slot, o.creature, o.count) == of)?;
    Some(Upgrade {
        target: offer.target,
        price: (offer.price.iter())
            .map(|a| (a.resource, a.amount))
            .collect(),
        enabled: offer.payable,
        command: GameCommand::Town {
            command: TownCommand::Upgrade {
                town,
                army,
                slot: at.slot,
                target: offer.target,
            },
        },
    })
}

/// The Upgrade the creature dialog of stack `at` offers away from a town (E24 M6, design-m6 §6.71;
/// `creature_dialog` 0x4C6C50 with the hero and no town: its test of the hero's specialty alone,
/// 0x4C6D5B to 0x4C6DEB; from the hero screen 0x4DDA3F, the meeting 0x5AF459, the army dialog and
/// a garrison's exchange 0x5D4D21): of an own hero's stack (on the map or in an own town's
/// garrison) its upgrade specialty raises (Gelu's into Sharpshooters, Dracon's into Enchanters:
/// the pack's, whoever gave the map its hero), the target and the price the engine's
/// ([`h3_heroes::upgrade_specialty`] and [`h3_towns::upgrade_price`], as `GameState`'s
/// `Manage::Upgrade` reads them), enabled while the viewer's treasury holds it. None for an ally's
/// hero (the engine takes no change of it: GAM-TEM-003), a group's or a garrison's stack (no hero
/// passed), an empty slot, a hero without the specialty and a creature it does not raise.
#[must_use]
pub fn specialty(rules: &GameRuleset, view: &GameObservation, at: At) -> Option<Upgrade> {
    let Whose::Hero(hero) = at.whose else {
        return None;
    };
    let on = &view.adventure;
    let own = (on.heroes.iter()).any(|h| h.id == hero && h.owner == view.viewer)
        || on.garrison_heroes.iter().any(|g| g.id == hero);
    let stack = own_army(view, hero)?.iter().find(|s| s.slot == at.slot)?;
    let details = crate::gained::details(view, hero).filter(|_| own)?;
    let core = rules.core();
    let creature = Handle::from_raw(stack.creature);
    // rule: GAM-MAN-004
    let target = h3_heroes::upgrade_specialty(&crate::altar::hero(details), core)?
        .upgrade_target(core, creature)?;
    let price: Vec<(u16, u32)> = h3_towns::upgrade_price(core, (creature, target), stack.count)
        .map(|(resource, amount)| (resource.raw(), amount))
        .collect();
    let holds = |&(resource, amount): &(u16, u32)| {
        (view.treasury.get(usize::from(resource))).is_some_and(|&have| have >= amount)
    };
    Some(Upgrade {
        target: target.raw(),
        enabled: price.iter().all(holds),
        price,
        command: GameCommand::Manage {
            manage: Manage::Upgrade {
                hero,
                slot: at.slot,
                target: target.raw(),
            },
        },
    })
}

/// The Upgrade's question (GENRLTXT 208; `creature_dialog_proc` 0x5F4D7F: `message_box` style 2,
/// its yes Enter, its no Escape) laid out with the message box's `layout` and fonts (`medium`,
/// `small`) over its `pictures` ([`Upgrade::pictures`], decoded by the host: centred, recorded at
/// (240, 108), 320 × 384 with one or two), framed in the colours of `player`, in the profile
/// `bugs`: [`open`]'s question.
#[must_use]
pub fn upgrade_question(
    layout: &MessageLayout,
    fonts: (&Font, &Font),
    catalogue: &Catalogue,
    pictures: &[Picture],
    (player, bugs): (u8, Bugs),
) -> MessageBox {
    message::told(
        layout,
        fonts,
        &catalogue.text(UPGRADE_QUESTION, &Args::new()),
        Style::OkCancel,
        pictures,
        (player, bugs),
    )
}

/// The dialog [`of`] shows of `at` (its hero and slot, or the group's slot; `modal`, `dismiss` the
/// Dismiss as [`of`] takes it, `upgrade` the Upgrade offered with its question laid out,
/// [`upgrade_question`]), laid out with `layout` at `place` in the colours of `player`
/// (the viewing player's; the hero screen's place [`HERO_SCREEN`]), its hints and morale's and
/// luck's descriptions with the pictures' sizes `sizes` (the layout's `morale_described` and
/// `luck_described`), drawn and hinted in `memory`'s profile, which its opening may make forget
/// the item last hovered; `question` the dismissal's box ([`question`]). None as [`of`].
#[must_use]
pub fn open(
    sources: &Sources<'_>,
    view: &GameObservation,
    (at, modal, (dismiss, upgrade)): (At, bool, (bool, Option<Offer>)),
    (layout, place, player, sizes): (&StatsLayout, [i32; 2], u8, [[i32; 2]; 2]),
    question: MessageBox,
    memory: &mut Memory,
) -> Option<Open> {
    let bugs = memory.bugs();
    let offered = upgrade.as_ref().map(|(upgrade, _)| upgrade.enabled);
    let stats = of(sources, view, at, modal, (dismiss, offered), bugs)?;
    let texts = Texts::of(sources.catalogue);
    let window = h3_ui::stats::layout(layout, &texts, &stats, (place, player), bugs);
    let pictures: Described = [
        (layout.morale_described.clone(), sizes[0]),
        (layout.luck_described.clone(), sizes[1]),
    ];
    let hints = Hints::of(sources.catalogue, &stats, &pictures, bugs);
    let mut open = Open::new(Modal::new(window, hints, memory), question, at);
    open.upgrade = upgrade.map(|(upgrade, asked)| (asked, upgrade.command));
    open.paying = pictures::told(sources.catalogue, finds::GOLD, 0).map(|told| told.text);
    Some(open)
}

/// [`open`]'s dialog away from a town (E24 M6, design-m6 §6.71: the hero screen's, the meeting's,
/// the army dialog's and a garrison's exchange's, one path): with `upgrade` the modal one offers a
/// specialist's Upgrade ([`specialty`]; the held one has no buttons), its question laid out by
/// `asks` (the host's: its price's pictures decoded). None as [`open`], and where the question does
/// not lay out.
#[must_use]
pub fn open_away(
    sources: &Sources<'_>,
    view: &GameObservation,
    (at, modal, (dismiss, upgrade)): (At, bool, (bool, bool)),
    laid: (&StatsLayout, [i32; 2], u8, [[i32; 2]; 2]),
    (question, asks): (MessageBox, Asks<'_>),
    memory: &mut Memory,
) -> Option<Open> {
    let offers = modal && upgrade;
    let offer = match specialty(sources.rules, view, at).filter(|_| offers) {
        Some(upgrade) => {
            let asked = asks(&upgrade)?;
            Some((upgrade, asked))
        }
        None => None,
    };
    let offered = (at, modal, (dismiss, offer));
    open(sources, view, offered, laid, question, memory)
}

/// What an input did to the open dialog, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed (a button down or up, the question asked or answered no): draw it
    /// again.
    Changed,
    /// The dialog closed by its button `id`: the OK (`h3_ui::stats::OK`).
    Closed(u16),
    /// A question's yes: the dialog closed, the engine's command the host sends. The dismissal's
    /// (`creature_dialog` clears the slot on the result 0x7803): `Manage::Army`,
    /// `ArmyCommand::Dismiss` of the stack's slot (the hero's, or the army dialog's group's). The
    /// Upgrade's (the result 0x12C: it pays and writes the slot's creature, 0x4C6EDF to
    /// 0x4C6F19): the [`Upgrade::command`] offered.
    Command(GameCommand),
}

/// The map's creature dialog open (`creature_dialog_run` 0x5F47F0 over its procedure 0x5F4850)
/// with its Dismiss's question: a state its host drives as the battle's [`Modal`] and the message
/// box (`h3_ui::message::Open`), each input answering what the host does next ([`Answer`]). The
/// press, the moves, the release and the keys go to the dialog until its Dismiss clicks, then to
/// the question over it ("dismiss this army?", a yes/no box) until its yes (the dismissal:
/// [`Answer::Command`]) or its no (back to the dialog). The hints, the descriptions and their
/// popup are the dialog's own ([`Self::hover`], [`Self::describe`], [`Self::hold`]): none while
/// the question is asked; while a description is held every input but its ends is dropped
/// (`popup_run_held` 0x602A40: the right button's release, a left press or release; E24 M6 T6h,
/// design-m6 §6.49).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The dialog and what its input did to it.
    pub modal: Modal,
    /// The question over it while asked.
    pub asked: Option<message::Open>,
    /// The question as its host laid it out.
    question: MessageBox,
    /// The Upgrade's question and the engine's command its Yes answers, where [`open`] was given
    /// one (E24 M7 T6d3, design-m7 §7.53: `creature_dialog_proc` 0x5F4D7F); none: no button.
    upgrade: Option<(MessageBox, GameCommand)>,
    /// The question asked is the Upgrade's.
    upgrading: bool,
    /// What a right press on a resource of the Upgrade's price tells (E24 L12,
    /// `crate::popup::pictures`: one text for each).
    paying: Option<String>,
    /// The stack: whose and its slot.
    at: At,
    /// Its Upgrade is disabled for its price ([`Self::poor`]).
    poor: bool,
}

impl Open {
    /// The dialog `modal` open on stack `at`, `question` its dismissal's box ([`question`]).
    #[must_use]
    pub fn new(modal: Modal, question: MessageBox, at: At) -> Self {
        let poor = modal.open.message.shown.state(UPGRADE).disabled;
        Self {
            poor,
            modal,
            asked: None,
            question,
            upgrade: None,
            upgrading: false,
            paying: None,
            at,
        }
    }

    /// Whether its Upgrade was laid out disabled, its price past the treasury: the original's
    /// constructor adds the button's state 8 (0x5F41E8), which draws it at once, before the dialog
    /// shows; another player's turn's state 0x20 ([`Self::wait`]) is set without a draw
    /// (`dialog_item_message` 0x5FE588; E24 M7 T9, design-m7 §7.97).
    #[must_use]
    pub const fn poor(&self) -> bool {
        self.poor
    }

    /// The dialog on another player's turn (E24 M8 T5b2c3b; `creature_dialog_run` 0x5F4806: for
    /// a current player not human at this machine its Upgrade 300 and Dismiss 0x7803, where
    /// offered, disabled by their enable with 0): no change made from it.
    pub fn wait(&mut self) {
        let message = &mut self.modal.open.message;
        for id in [UPGRADE, DISMISS] {
            if message.dialog.item(id).is_some() {
                message.shown.states.entry(id).or_default().disabled = true;
            }
        }
    }

    /// The press samples its buttons and its question's started since they were last taken (E24
    /// M7 T8b, `h3_ui::press`: its OK, Dismiss and Upgrade, the question's Yes and No; none for a
    /// disabled one), taken; its host takes them after each input (the question goes at its
    /// button's release).
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.modal.sounds();
        sounds.extend(self.asked.iter_mut().flat_map(message::Open::sounds));
        sounds
    }

    /// The description a right press at `point` holds over the dialog ([`Modal::describe`]): its
    /// text and picture, which the host lays out as a popup (style 4, centred, the viewing
    /// player's colours) and gives back ([`Self::hold`]); none while the question is asked or one
    /// is held already.
    #[must_use]
    pub fn describe(&self, point: [i32; 2]) -> Option<(String, Option<Picture>)> {
        match &self.asked {
            Some(asked) => asked.help(point).map(|text| (text.into(), None)),
            None => self.modal.describe(point),
        }
    }

    /// The description `popup` held over the dialog until an input ends it: the dialog's own
    /// rule ([`Modal::held_input`]), no question open under it.
    pub fn hold(&mut self, popup: MessageBox) {
        match &mut self.asked {
            Some(asked) => asked.hold(popup),
            None => self.modal.hold(popup),
        }
    }

    /// Whether a description is held over the dialog (the cursor hidden).
    #[must_use]
    pub fn describes(&self) -> bool {
        self.modal.describes() || self.asked.as_ref().is_some_and(message::Open::describes)
    }

    /// Whether the mouse holds one of its buttons down, or its question's: its own loop, which the
    /// right button's release ends as the left's does (`def_button_message` 0x456338 to 0x45644B).
    #[must_use]
    pub fn holds_mouse(&self) -> bool {
        (self.asked.as_ref()).map_or_else(|| self.modal.holds_mouse(), message::Open::holds_mouse)
    }

    /// The right button released: the description held closes; a button the mouse holds clicks as
    /// at the left's release.
    pub fn right_release(&mut self) -> Answer {
        if self.holds_mouse() {
            return self.release();
        }
        let outcome = match &mut self.asked {
            Some(asked) => asked.right_release(),
            None => self.modal.right_release(),
        };
        self.answer(outcome)
    }

    /// The boxes it shows, in their order: the dialog's, its question's, a held description's.
    pub fn boxes(&self) -> impl Iterator<Item = &MessageBox> {
        core::iter::once(&self.modal.open.message)
            .chain(self.asked.iter().flat_map(message::Open::boxes))
            .chain(&self.modal.popup)
    }

    /// The left button pressed at `point`: a button of the question's, else the dialog's (its
    /// OK, Dismiss or Upgrade; a disabled one takes no press), goes down; a held description ends.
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
    /// dismisses, its no takes it away; the Upgrade's likewise, its yes the upgrade; the dialog's
    /// other clicks close it.
    fn answer(&mut self, outcome: Outcome) -> Answer {
        let id = match outcome {
            Outcome::Nothing => return Answer::Nothing,
            Outcome::Changed => return Answer::Changed,
            Outcome::Closed(id) => id,
        };
        let upgrading = core::mem::take(&mut self.upgrading);
        match (self.asked.take(), id) {
            // The Upgrade's Yes (E24 M7 T6d3): the dialog ends with the Upgrade's id (0x5F4DFB).
            (Some(_), message::YES) => Answer::Command(match self.upgrade.take() {
                Some((_, command)) if upgrading => command,
                _ => self.command(),
            }),
            (Some(_), _) => Answer::Changed,
            (None, DISMISS) => {
                self.asked = Some(message::Open::new(self.question.clone()));
                Answer::Changed
            }
            (None, id) => match &self.upgrade {
                Some((question, _)) if id == UPGRADE => {
                    let helps = question.frames().map(|_| self.paying.clone());
                    self.asked = Some(message::Open::new(question.clone()).with_helps(helps));
                    self.upgrading = true;
                    Answer::Changed
                }
                _ => Answer::Closed(id),
            },
        }
    }

    /// The engine's dismissal of the dialog's stack (`Manage::Army`, `ArmyCommand::Dismiss`).
    const fn command(&self) -> GameCommand {
        GameCommand::Manage {
            manage: Manage::Army {
                command: ArmyCommand::Dismiss { at: self.at.slot() },
            },
        }
    }
}
