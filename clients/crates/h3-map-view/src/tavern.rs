//! The tavern dialog (E24 M6 T6c1b, `docs/epics/E24-design-m6.md` §6.34: `tavern_dialog` 0x5D7EC0,
//! which `h3_ui::tavern` draws and runs): what it shows of the viewer's two tavern heroes in the
//! engine's view (`GameObservation::tavern`, TWN-TAV-002; [`offer`]: the large portrait, the
//! description, the hints), the week's rumour as the engine tells it ([`rumour`]: `GameQuery::Rumour`'s
//! answer, GAM-RUM-005, made text through the catalogue and the map's own rumours), why Recruit is
//! refused ([`refusal`]: the price, the most heroes, a town's visitor) and the held view-only hero
//! screen's facts of a tavern hero ([`facts`]). One builder for both places that open it: a map
//! Tavern's visit (the engine's `Decision::Tavern`) and a town's Tavern (the town screen's, M7:
//! `visitor` its town's visitor).
//!
//! The rumour's kinds (part A's, design §6.33): a text rumour `randtvrn.txt`'s row (the
//! `tavern-rumour` family); a map's its rumour's text (never its name); a leader's GENRLTXT 209 to
//! 212 with the player's display name (its own, or its colour's with the first letter upper-cased:
//! `player_display_name`); the Grail's region GENRLTXT 264 (surface) or 265 (underground) with
//! ArrayTxt 148 + the region; its terrain GENRLTXT 213 with ArrayTxt 158 + the terrain's original
//! id; each framed by GENRLTXT 217.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_kernel::Handle;
use h3_protocol::wire::game::{
    ArtifactPlace, GameObservation, HeroFacts, LeaderStatistic, Rumour, TavernHero,
};
use h3_render::Bugs;
use h3_ui::tavern::{self as ui, Clip, Offer, Refusal, Tavern, TavernLayout, Texts};
use h3_ui::text::{Args, Catalogue};

use crate::creature::Sources;
use crate::turn::seat_name;

/// The string catalogue's keys the dialog shows texts by (`clients/text/keys.toml`).
pub const KEYS: [&str; 15] = [
    TITLE,
    HEROES,
    DESCRIPTION,
    FRAME,
    POOR,
    FULL,
    VISITOR,
    RECRUIT,
    SELECT,
    THIEVES,
    GOLD,
    CANCEL,
    LEADER,
    REGION,
    TERRAIN,
];
const TITLE: &str = "map.tavern.title";
const HEROES: &str = "map.tavern.heroes";
const DESCRIPTION: &str = "map.tavern.description";
const FRAME: &str = "map.tavern.rumour";
const POOR: &str = "map.tavern.poor";
const FULL: &str = "map.tavern.full";
const VISITOR: &str = "map.tavern.visitor";
const RECRUIT: &str = "map.tavern.recruit";
const SELECT: &str = "map.tavern.select";
const THIEVES: &str = "map.tavern.thieves";
const GOLD: &str = "map.tavern.gold";
const CANCEL: &str = "map.tavern.cancel";
const LEADER: &str = "map.tavern.leader";
const REGION: &str = "map.tavern.grail-region";
const TERRAIN: &str = "map.tavern.grail-terrain";
/// The executable's `%d` (0x660A1C: the price's; the hero screen's key, [`crate::hero::KEYS`]).
const NUMBER: &str = "map.hero.number";
/// The terrains' content keys by their original ids (`packs/base/core.toml`'s order): a rumour's
/// ArrayTxt record.
const TERRAINS: [&str; 10] = [
    "dirt",
    "desert",
    "grass",
    "snow",
    "swamp",
    "rough",
    "subterranean",
    "lava",
    "water",
    "rock",
];

/// The price of a hero in gold in the rules (`hero_price` 0x67814C: 2 500), 0 without the town
/// part's parameters.
#[must_use]
pub fn price(sources: &Sources<'_>) -> u32 {
    let gold = |params: &h3_towns::TownParams| {
        (params.hire_price.iter())
            .filter(|(r, _)| *r == params.gold)
            .map(|(_, a)| *a)
            .sum()
    };
    sources.rules.towns().params().map_or(0, gold)
}

/// Why Recruit is refused for the viewer of `view` (`tavern_dialog` 0x5D81EE, in the hint's order):
/// its gold below the price, as many heroes on the map as the rules' most (eight), or `visitor` (a
/// town's tavern whose town has a visitor; the map's none); none when it may hire.
#[must_use]
pub fn refusal(sources: &Sources<'_>, view: &GameObservation, visitor: bool) -> Option<Refusal> {
    let gold = sources
        .rules
        .towns()
        .params()
        .and_then(|p| view.treasury.get(usize::from(p.gold.raw())))
        .copied()
        .unwrap_or(0);
    let most = sources.rules.towns().params().map_or(8, |p| p.most_heroes);
    if gold < price(sources) {
        Some(Refusal::Poor)
    } else if view.hero_list.len() >= usize::from(most) {
        Some(Refusal::Full)
    } else if visitor {
        Some(Refusal::Visitor)
    } else {
        None
    }
}

/// The description of a hero `name` of `level` and `class` with `count` artifacts (GENRLTXT 216;
/// `tavern_dialog` 0x5D81A1: for one artifact the text's last two characters made "." and its
/// end, the executable's own cut of the plural).
#[must_use]
pub fn description(
    texts: &Catalogue,
    (name, level, class, count): (&str, u8, &str, usize),
) -> String {
    let mut text = texts.text(
        DESCRIPTION,
        &Args::new()
            .text("name", name)
            .number("level", i64::from(level))
            .text("class", class)
            .number("artifacts", i64::try_from(count).unwrap_or(i64::MAX)),
    );
    if count == 1 {
        text.pop();
        text.pop();
        text.push('.');
    }
    text
}

/// What the dialog shows of the viewer's tavern `hero` in `view`: its large portrait (the map's
/// look or its type's, from `portraits`), its description (its name, level and class, its worn
/// artifacts but the spell book and the war machines and its carried ones), its portrait's and
/// Recruit's hints. None for a type the rules or the portraits lack.
#[must_use]
pub fn offer(
    sources: &Sources<'_>,
    view: &GameObservation,
    hero: &TavernHero,
    portraits: &[String],
) -> Option<Offer> {
    let texts = sources.catalogue;
    let head = &hero.hero;
    let look = view.hero_looks.of(head.id, head.hero_type);
    let core = sources.rules.core();
    let class = core
        .hero_type(Handle::from_raw(head.hero_type))?
        .class
        .index();
    let class = texts.text(&format!("hero-class.{class}"), &Args::new());
    let name = look
        .name
        .unwrap_or_else(|| texts.text(&format!("hero.{}", head.hero_type), &Args::new()));
    let face = look.portrait.map_or(head.hero_type, u16::from);
    let worn = (hero.artifacts.iter())
        .filter(|(place, a)| {
            matches!(place, ArtifactPlace::Worn { .. }) && counted(sources, a.artifact)
        })
        .count();
    let count = worn + usize::from(head.carried);
    Some(Offer {
        portrait: portraits.get(usize::from(face))?.clone(),
        description: description(texts, (&name, head.level, &class, count)),
        select: texts.text(SELECT, &Args::new().text("name", &name)),
        recruit: texts.text(
            RECRUIT,
            &Args::new().text("name", &name).text("class", &class),
        ),
    })
}

/// Whether the description counts the worn `artifact` (`hero_worn_count` 0x4D9070 with 0: not the
/// spell book nor a war machine): one whose slot's artifacts a backpack carries by the rules (E24
/// M6 T8, R5-5; no longer by the original's numbers).
fn counted(sources: &Sources<'_>, artifact: u16) -> bool {
    let core = sources.rules.core();
    core.artifact(Handle::from_raw(artifact))
        .and_then(|a| a.slot)
        .and_then(|slot| core.artifact_slot(slot))
        .is_none_or(|slot| slot.backpack)
}

/// The players' own names a leader's rumour tells (a hot seat's typed ones, a server's game's
/// setup's), by their colours; one without tells its colour's ([`seat_name`]).
pub type Names<'a> = &'a BTreeMap<u8, String>;

/// The text of `rumour` (unframed; design §6.33): a text rumour's row, the map's rumour's text
/// (from `map`, the map's rumours' texts in its order), a leader's with the player's display name
/// (`rumour_pick_special` 0x4CD263 to 0x4CD2CF, `player_display_name`'s code: [`seat_name`] of
/// `names`), the Grail's region or terrain.
/// A map's rumour `map` lacks is empty (E24 M6 T8, R5-3: its frame shows, as the original's round
/// a rumour the map gives no text). None for a leader not in the view, a terrain not among the
/// original's.
#[must_use]
pub fn rumour(
    sources: &Sources<'_>,
    view: &GameObservation,
    rumour: &Rumour,
    (map, names): (&[String], Names<'_>),
) -> Option<String> {
    let texts = sources.catalogue;
    let plain = |key: &str| texts.text(key, &Args::new());
    Some(match *rumour {
        Rumour::Text { row } => plain(&format!("tavern-rumour.{row}")),
        Rumour::Map { index } => map.get(usize::from(index)).cloned().unwrap_or_default(),
        Rumour::Leader { statistic, player } => {
            let colour = view.players.get(usize::from(player))?.colour;
            let name = seat_name(texts, colour, names.get(&colour).map(String::as_str));
            let context = match statistic {
                LeaderStatistic::Obelisks => "obelisks",
                LeaderStatistic::Artifacts => "artifacts",
                LeaderStatistic::Army => "army",
                LeaderStatistic::Income => "income",
            };
            texts.text(LEADER, &Args::new().context(context).text("player", &name))
        }
        Rumour::GrailRegion {
            region,
            underground,
        } => {
            let context = if underground {
                "underground"
            } else {
                "surface"
            };
            let region = plain(&format!("rumour-region.{region}"));
            texts.text(
                REGION,
                &Args::new().context(context).text("region", &region),
            )
        }
        Rumour::GrailTerrain { terrain } => {
            let key = sources.manifest.keys.terrains.get(usize::from(terrain))?;
            let id = TERRAINS
                .iter()
                .position(|t| key.split_once(':').map_or(key.as_str(), |(_, k)| k) == *t)?;
            let terrain = plain(&format!("rumour-terrain.{id}"));
            texts.text(TERRAIN, &Args::new().text("terrain", &terrain))
        }
    })
}

/// The rumour's text `text` framed as the dialog shows it (GENRLTXT 217).
#[must_use]
pub fn framed(texts: &Catalogue, text: &str) -> String {
    texts.text(FRAME, &Args::new().text("rumour", text))
}

/// The dialog's own texts: the title, "Heroes for Hire", the price by `%d`, the refusals' (eight
/// heroes with the rules' most), the guild's, the price's and Cancel's hints.
#[must_use]
pub fn texts(sources: &Sources<'_>) -> Texts {
    let texts = sources.catalogue;
    let plain = |key: &str| texts.text(key, &Args::new());
    let most = sources.rules.towns().params().map_or(8, |p| p.most_heroes);
    Texts {
        title: plain(TITLE),
        heroes: plain(HEROES),
        price: texts.text(
            NUMBER,
            &Args::new().number("number", i64::from(price(sources))),
        ),
        refusals: [
            plain(POOR),
            texts.text(FULL, &Args::new().number("heroes", i64::from(most))),
            plain(VISITOR),
        ],
        thieves: plain(THIEVES),
        gold: plain(GOLD),
        cancel: plain(CANCEL),
    }
}

/// What the dialog shows for the viewer of `view`: its two offers, the rumour framed (none: no
/// rumour told), Recruit's refusal (`visitor`: a town's tavern with a visitor), the viewer a human
/// (a computer's Recruit hidden); its texts. The portraits the large ones by face.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    (rumour, visitor, human): (Option<&str>, bool, bool),
    portraits: &[String],
) -> (Tavern, Texts) {
    let offers = view
        .tavern
        .each_ref()
        .map(|o| o.as_ref().and_then(|h| offer(sources, view, h, portraits)));
    let tavern = Tavern {
        offers,
        rumour: rumour.map(|r| framed(sources.catalogue, r)),
        refusal: refusal(sources, view, visitor),
        human,
    };
    (tavern, texts(sources))
}

/// The dialog of `tavern` with `texts` laid out with `layout` in the colours of `player` (the
/// viewer's), open with its clip `clip` in the profile `bugs`.
#[must_use]
pub fn open(
    (tavern, texts): (&Tavern, &Texts),
    (layout, player): (&TavernLayout, u8),
    (clip, bugs): (Clip, Bugs),
) -> ui::Open {
    let window = ui::layout(layout, tavern, texts, (player, bugs));
    ui::Open::new(window, tavern, texts, (clip, &layout.clip, bugs))
}

/// The facts the held hero screen shows of the viewer's tavern hero in `slot` of `view`, derived
/// from its view as the engine derives an own hero's (`h3_heroes::primary_skills`, `max_mana`,
/// `h3_game::facts::hero_morale_and_luck` of its battle hero with no bonuses, as the original's: a
/// tavern hero has no owner, `hero_morale` 0x4E3B6F, so no Grail building's; design §6.34, §6.57):
/// its primary skills, its own morale and luck, its most spell points; no morale or luck list (the
/// held screen takes no press). A dismissed hero's visits' morale and luck ended with its service
/// (`ADV-QUIRK-94`: the original keeps them). None for an empty slot or details the rules refuse.
#[must_use]
pub fn facts(sources: &Sources<'_>, view: &GameObservation, slot: usize) -> Option<HeroFacts> {
    let offer = view.tavern.get(slot)?.as_ref()?;
    let head = &offer.hero;
    let core = sources.rules.core();
    let positions = h3_heroes::positions(core).len();
    let instance = |a: &h3_protocol::wire::game::Artifact| h3_heroes::ArtifactInstance {
        artifact: Handle::from_raw(a.artifact),
        spell: a.spell.map(Handle::from_raw),
    };
    let mut worn = alloc::vec![None; positions];
    let mut backpack = Vec::new();
    for (place, artifact) in &offer.artifacts {
        match *place {
            ArtifactPlace::Worn { position } => {
                *worn.get_mut(usize::from(position))? = Some(instance(artifact));
            }
            ArtifactPlace::Backpack { .. } => backpack.push(instance(artifact)),
        }
    }
    let details = h3_heroes::HeroDetails {
        hero_type: Handle::from_raw(head.hero_type),
        level: head.level,
        experience: head.experience,
        offered: h3_heroes::OfferLevels::default(),
        primary: head.primary,
        skills: (offer.skills.iter())
            .map(|s| (Handle::from_raw(s.skill), s.level))
            .collect(),
        worn,
        backpack,
        spells: Vec::new(),
        mana: head.mana,
    };
    let hero =
        h3_heroes::derive_battle_hero(&details, h3_heroes::BattleBonuses::default(), core).ok()?;
    let (morale, luck) = h3_game::facts::hero_morale_and_luck(&hero);
    let held = |v: i32| i8::try_from(v.clamp(i32::from(i8::MIN), i32::from(i8::MAX))).unwrap_or(0);
    Some(HeroFacts {
        primary: h3_heroes::primary_skills(&details, core),
        morale: held(morale),
        luck: held(luck),
        mana_max: h3_heroes::max_mana(&details, core),
        morale_luck: Vec::new(),
        // It has no owner, whose heroes' flag it is, and none of its stacks' numbers show.
        alliance: false,
        stacks: Vec::new(),
    })
}
