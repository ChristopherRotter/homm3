#[cfg(test)]
extern crate std;

use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_content::FactionId;
use h3_towns::{BuildingId, BuildingSet};
use h3_ui::text::pack::Pack;
use std::path::Path;
use std::sync::OnceLock;

use crate::town::growth::FACTION_KEYS;
use crate::town::panel::TownLayout;

/// The repository's packs, Complete's content, the faithful profile.
fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

fn layout() -> GuildLayout {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .guild
}

fn bar() -> Dialog {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .kingdom_bar
}

/// A catalogue whose messages name their key's form.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.guild-aurora": "The {{name}} teaches all", "#,
        r#""map.town.guild-exit": "Exit Mage Guild", "spell.37": "Cure", "#,
        r#""map.town.special_conflux-26": "Aurora Borealis" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// A town of the faction `code` with the buildings `built` ever built and `forbidden`.
fn town(code: u8, built: &[u8], forbidden: &[u8]) -> h3_towns::Town {
    let faction = rules()
        .core()
        .faction_by_key(FACTION_KEYS[usize::from(code)])
        .unwrap();
    let record = rules().towns().town(faction).unwrap();
    let set = |originals: &[u8]| {
        (record.buildings.iter())
            .zip((0..).map_while(BuildingId::from_index))
            .filter(|(b, _)| b.original_id.is_some_and(|o| originals.contains(&o)))
            .fold(BuildingSet::EMPTY, |set, (_, id)| set.with(id))
    };
    h3_towns::Town::new(faction, set(built), set(forbidden))
}

#[test]
fn a_levels_slots() {
    let r = rules();
    // The Castle's four levels; the Tower's five and its Library's one more; a level the map
    // forbids none; a faction without a record none at all.
    assert_eq!(slots(r, &town(0, &[0], &[])), Some([5, 4, 3, 2, 0]));
    assert_eq!(slots(r, &town(2, &[0], &[])), Some([5, 4, 3, 2, 1]));
    assert_eq!(slots(r, &town(2, &[0, 22], &[])), Some([6, 5, 4, 3, 2]));
    assert_eq!(slots(r, &town(0, &[0], &[2])), Some([5, 4, 0, 2, 0]));
    let nowhere = h3_towns::Town::new(
        FactionId::from_raw(99),
        BuildingSet::EMPTY,
        BuildingSet::EMPTY,
    );
    assert_eq!(slots(r, &nowhere), None);
}

/// `castle-mixed`'s guild (`map/town/kept/guild-castle-mixed.toml`): levels 1 and 2 built, 3 and
/// 4 not, the Castle without a fifth.
fn spells() -> Vec<Vec<u16>> {
    vec![
        vec![37, 32, 15, 41, 5],
        vec![16, 17, 44, 47],
        vec![],
        vec![],
        vec![],
    ]
}

fn facts(spells: &[Vec<u16>], aurora: bool) -> Facts<'_> {
    Facts {
        faction: if aurora { 8 } else { 0 },
        viewer: 2,
        slots: [5, 4, 3, 2, 0],
        spells,
        aurora,
    }
}

#[test]
fn the_window_open() {
    let spells = spells();
    let f = facts(&spells, false);
    let guild = Guild::open(&layout(), &f);
    assert_eq!(guild.shown.players[&id::BACKGROUND], 2);
    assert_eq!(guild.shown.pictures[&id::PICTURE], "TPMageCs.pcx");
    assert_eq!(guild.status(), "");
    let ids: Vec<u16> = guild.dialog.items.iter().map(Item::id).collect();
    assert_eq!(&ids[..3], &[id::BACKGROUND, id::PICTURE, id::SCROLL]);
    assert_eq!(ids.len(), 2 + 2 * 20 + 3);
    let frame = |id: u16| match guild.dialog.item(id) {
        Some(Item::Def(d)) => d.frame,
        other => panic!("not a DEF: {other:?}"),
    };
    let hidden = |id: u16| guild.shown.state(id).hidden;
    // A spell shown; the level's sixth past its slots hidden, its scroll at frame 0.
    assert_eq!(
        (frame(id::SCROLL), frame(id::SPELL), hidden(id::SPELL)),
        (0, 37, false)
    );
    assert_eq!((frame(id::SCROLL + 5), hidden(id::SCROLL + 5)), (0, true));
    // Level 3's empty scrolls; the fifth level none.
    assert_eq!(
        (frame(id::SCROLL + 12), hidden(id::SCROLL + 12)),
        (1, false)
    );
    assert!(hidden(id::SPELL + 12));
    assert!(hidden(id::SCROLL + 24) && hidden(id::SPELL + 24));
    let at = guild.dialog.item(id::SPELL + 7).and_then(Item::area);
    assert_eq!(at, Some(([48, 147], [83, 61])));
}

#[test]
fn the_aurora_shows_every_spell() {
    let spells = spells();
    let f = facts(&spells, true);
    let t = texts();
    let mut guild = Guild::open(&layout(), &f);
    assert!(matches!(guild.dialog.item(id::SPELL), Some(Item::Def(d)) if d.frame == ALL_SPELLS));
    // Every scroll answers the Aurora's text, an empty one too; its press the same.
    assert!(guild.hover((&bar(), [263, 475]), &f, &t));
    assert_eq!(guild.status(), "The Aurora Borealis teaches all");
    assert_eq!(guild.press((&bar(), [611, 112]), &f), Some(Shows::Aurora));
}

#[test]
fn the_hover_and_a_press() {
    let spells = spells();
    let f = facts(&spells, false);
    let t = texts();
    let bar = bar();
    let mut guild = Guild::open(&layout(), &f);
    let hover = |guild: &mut Guild, point: [i32; 2]| {
        guild
            .hover((&bar, point), &f, &t)
            .then(|| guild.status().to_string())
    };
    // A spell its name; the same item again nothing; an empty scroll nothing; Exit; the
    // resource bar nothing; off the screen none.
    assert_eq!(hover(&mut guild, [263, 475]).as_deref(), Some("Cure"));
    assert_eq!(hover(&mut guild, [264, 476]), None);
    assert_eq!(hover(&mut guild, [611, 112]).as_deref(), Some(""));
    assert_eq!(
        hover(&mut guild, [770, 575]).as_deref(),
        Some("Exit Mage Guild")
    );
    assert_eq!(hover(&mut guild, [60, 585]).as_deref(), Some(""));
    assert_eq!(hover(&mut guild, [900, 900]), None);
    // A spell's press its description; an empty scroll's, Exit's nothing.
    assert_eq!(guild.press((&bar, [263, 475]), &f), Some(Shows::Spell(37)));
    assert_eq!(guild.press((&bar, [611, 112]), &f), None);
    assert_eq!(guild.press((&bar, [770, 575]), &f), None);
}

#[test]
fn a_slots_item_and_its_text() {
    let short = vec![vec![37]];
    let f = facts(&short, false);
    let t = texts();
    assert_eq!(Guild::slot_of(id::SCROLL + 7), Some((1, 1)));
    assert_eq!(Guild::slot_of(id::SPELL + 25), Some((4, 1)));
    assert_eq!(Guild::slot_of(id::STATUS), None);
    assert_eq!(Guild::slot_of(id::SPELL + id::ROOM), None);
    assert_eq!(text(id::SPELL, &f, &t), "Cure");
    // A spell without a name; a level past the facts' spells.
    let unnamed = vec![vec![99]];
    assert_eq!(text(id::SPELL, &facts(&unnamed, false), &t), "");
    assert_eq!(text(id::SPELL + 12, &f, &t), "");
    assert_eq!(f.spell(3, 0), None);
}
