use super::*;
use alloc::string::ToString;
use alloc::vec;

use crate::situation::Situation;
use crate::tables;

const HEROES: &str = include_str!("../../../../../map/town/kept/castle-heroes.toml");
const SITUATION: &str = include_str!("../../../../../map/town/situations/castle-heroes.toml");

fn art() -> ViewArt {
    let text = include_str!("../../../../../map/assets/base.toml");
    tables::load(&[tables::parse(text).unwrap()], "base")
        .unwrap()
        .map
}

fn town() -> TownSpec {
    Situation::parse(SITUATION).unwrap().towns.remove(0)
}

#[test]
fn a_kept_part_reads_its_numbers() {
    let still = Still::parse(HEROES).unwrap();
    assert_eq!(still.at, 1050);
    assert_eq!(still.buildings().standing, &[5, 7, 10, 23, 30, 31]);
    assert_eq!(still.number(id::INCOME), Some(500));
    assert_eq!(still.number(id::GROWTHS), Some(14));
    // A label that is no number, an item not kept.
    assert_eq!(still.number(id::NAME), None);
    assert_eq!(still.number(9), None);
    assert_eq!(still.resources(), Some([20, 10, 20, 10, 10, 10, 20_000]));
    assert_eq!(
        still.date(),
        Some(Date {
            month: 1,
            week: 1,
            day: 1
        })
    );
    assert!(Still::parse("at = 1").is_err());
}

#[test]
fn a_still_without_its_numbers_has_no_bar() {
    let mut still = Still::parse(HEROES).unwrap();
    for item in &mut still.items {
        match item.0 {
            1003 => item.3 = "many".to_string(),
            1008 => item.3 = "[GENRLTXT:63]: 1, [GENRLTXT:64]: 1".to_string(),
            _ => {}
        }
    }
    assert_eq!(still.resources(), None);
    assert_eq!(still.date(), None);
    for item in &mut still.items {
        if item.0 == 1008 {
            item.3 = "[GENRLTXT:63]: one, [GENRLTXT:64]: 1, [GENRLTXT:65]: 1".to_string();
        }
    }
    assert_eq!(still.date(), None);
    still.items.retain(|i| i.0 != 1008);
    assert_eq!(still.date(), None);
}

#[test]
fn the_panels_facts_come_from_the_still_and_its_town() {
    // castle-heroes: a garrison hero (2) and a visitor (0), two levels, the Village Hall and a
    // Fort, one town.
    let still = Still::parse(HEROES).unwrap();
    let art = art();
    let panel = still.panel(&town(), &[&town()], &art).unwrap();
    let facts = panel.facts();
    assert_eq!(facts.name, "Ashford");
    assert_eq!(facts.viewer, 0);
    assert_eq!([facts.picture, facts.hall, facts.fort], [0, 0, 0]);
    assert_eq!(facts.income, 500);
    assert_eq!(
        facts.levels,
        &[
            Some(Level {
                creature: 0,
                growth: 14
            }),
            Some(Level {
                creature: 2,
                growth: 9
            }),
            None,
            None,
            None,
            None,
            None
        ]
    );
    assert_eq!(facts.portal, None);
    assert_eq!(facts.list.frames, &[2]);
    assert_eq!((facts.list.top, facts.list.place), (0, Some(0)));
    assert_eq!(
        facts.garrison.picture,
        &Picture::Portrait("HPL002Kn.PCX".into())
    );
    assert_eq!(facts.garrison.army.map(<[_]>::len), Some(7));
    assert_eq!(
        facts.visitor.picture,
        &Picture::Portrait("HPL000Kn.PCX".into())
    );

    // Without heroes: the owner's crest and the town's army; a neutral town none; no visitor.
    let mut alone = still.clone();
    alone.garrison_hero = -1;
    alone.visitor = -1;
    let panel = alone
        .panel(&town(), &[&town(), &town(), &town()], &art)
        .unwrap();
    assert_eq!(panel.facts().garrison.picture, &Picture::Crest(0));
    assert_eq!(panel.facts().visitor.picture, &Picture::None);
    assert_eq!(panel.facts().visitor.army, None);
    // Three towns, the list's slots past the kept ones 0.
    assert_eq!(panel.facts().list.frames, &[2, 0, 0]);
    alone.owner = -1;
    alone.place = -1;
    let panel = alone.panel(&town(), &[&town()], &art).unwrap();
    assert_eq!(panel.facts().garrison.picture, &Picture::None);
    assert_eq!(panel.facts().list.place, None);
}

#[test]
fn a_dungeons_portal_gives_its_creature() {
    let text = include_str!("../../../../../map/town/kept/dungeon-portal.toml");
    let situation = include_str!("../../../../../map/town/situations/dungeon-portal.toml");
    let town = Situation::parse(situation).unwrap().towns.remove(0);
    let still = Still::parse(text).unwrap();
    let panel = still.panel(&town, &[&town], &art()).unwrap();
    assert_eq!(panel.facts().portal, Some(0));
    assert_eq!(panel.facts().levels.iter().flatten().count(), 7);
    // Its creature none: no cell.
    let mut none = still;
    none.portal = [-1, 0];
    assert_eq!(
        none.panel(&town, &[&town], &art()).unwrap().facts().portal,
        None
    );
}

#[test]
fn a_still_the_panel_cannot_read() {
    let still = Still::parse(HEROES).unwrap();
    let art = art();
    let mut unnamed = town();
    unnamed.name = None;
    assert_eq!(
        still.panel(&unnamed, &[&unnamed], &art).unwrap_err(),
        "the still's town has no name of its own"
    );
    let mut no_cell = still.clone();
    no_cell.cells = vec![0, -1];
    assert_eq!(
        no_cell.panel(&town(), &[&town()], &art).unwrap_err(),
        "cell 1: no creature"
    );
    let mut no_growth = still.clone();
    no_growth.items.retain(|i| i.0 != id::GROWTHS + 1);
    assert_eq!(
        no_growth.panel(&town(), &[&town()], &art).unwrap_err(),
        "cell 1: no growth kept"
    );
    let mut no_income = still.clone();
    no_income.items.retain(|i| i.0 != id::INCOME);
    assert_eq!(
        no_income.panel(&town(), &[&town()], &art).unwrap_err(),
        "no income kept"
    );
    for hero in [0, 1] {
        let mut stranger = still.clone();
        if hero == 0 {
            stranger.garrison_hero = 999;
        } else {
            stranger.visitor = 999;
        }
        assert_eq!(
            stranger.panel(&town(), &[&town()], &art).unwrap_err(),
            "hero 999's portrait is past the tables'"
        );
    }
}

#[test]
fn an_item_the_still_did_not_keep_is_not_compared() {
    let still = Still::parse(HEROES).unwrap();
    let panel = still.panel(&town(), &[&town()], &art()).unwrap();
    let layout = super::super::panel::TownLayout::parse(include_str!(
        "../../../../../map/layouts/town.toml"
    ))
    .unwrap();
    // A catalogue without the keys shows each key itself: every text kept differs.
    let texts = h3_ui::text::Catalogue::default();
    let (dialog, shown) = super::super::panel::panel(&layout, &panel.facts(), &texts);
    assert_eq!(still.differences(&dialog, &shown).len(), 7);
    let mut fewer = still;
    fewer
        .items
        .retain(|i| ![id::INCOME, 108, 111, 133, 135, 172, 173].contains(&i.0));
    assert!(fewer.differences(&dialog, &shown).is_empty());
}

#[test]
fn the_towns_out_of_the_lists_view_are_drawn_by_their_situation() {
    // list-five: the top 2 keeps towns 2 to 4's pictures; Castle's and Rampart's, each with a Fort,
    // are their faction's fort frames (2 f + 2).
    let text = include_str!("../../../../../map/town/kept/list-five.toml");
    let situation = Situation::parse(include_str!(
        "../../../../../map/town/situations/list-five.toml"
    ))
    .unwrap();
    let still = Still::parse(text).unwrap();
    let towns: Vec<&TownSpec> = situation.towns.iter().collect();
    let panel = still.panel(towns[4], &towns, &art()).unwrap();
    assert_eq!(panel.facts().list.frames, &[2, 4, 6, 8, 10]);
    // A town without a fort and built today.
    let mut village = situation.towns[0].clone();
    village.buildings = crate::situation::TownBuilt::Village;
    village.bits.clear();
    village.built = true;
    let towns = [&village, towns[1], towns[2], towns[3], towns[4]];
    let panel = still.panel(towns[4], &towns, &art()).unwrap();
    assert_eq!(panel.facts().list.frames[0], 21);
}

#[test]
fn the_kept_towns_quick_view() {
    // `castle-panel-right`'s quick view (E24 M7 T2c2b): Ashford's garrison hero's army packed,
    // its mark, the Village Hall and the Fort, the income; no silo ever built.
    let mut still = Still::parse(HEROES).unwrap();
    let art = art();
    let facts = still.panel(&town(), &[&town()], &art).unwrap();
    let quick = still.quick_view(&facts, vec![4]);
    assert_eq!(quick.status.name, TownName::Own("Ashford".to_string()));
    assert_eq!(
        quick.status.buildings,
        1 << 5 | 1 << 7 | 1 << 10 | 1 << 23 | 1 << 30 | 1 << 31
    );
    assert!(quick.status.garrison);
    assert_eq!(
        quick.status.army[..4],
        [
            Some(Stack {
                creature: 4,
                count: 3
            }),
            None,
            None,
            Some(Stack {
                creature: 6,
                count: 2
            })
        ]
    );
    assert_eq!(quick.status.silo, Vec::<u8>::new());
    assert_eq!(quick.status.income, 500);
    assert_eq!((quick.picture, quick.owner), (facts.facts().picture, 0));
    // Without a garrison hero the town's own army; a silo ever built shows its resources; a
    // neutral town's background the screen player's.
    still.garrison_hero = -1;
    still.garrison[1] = [12, 1];
    still.every_built.push(15);
    still.owner = -1;
    let quick = still.quick_view(&facts, vec![4]);
    assert!(!quick.status.garrison);
    assert_eq!(
        quick.status.army[1],
        Some(Stack {
            creature: 12,
            count: 1
        })
    );
    assert_eq!(quick.status.army[0], None);
    assert_eq!(quick.status.silo, [4]);
    assert_eq!(quick.owner, 0);
}

#[test]
fn after_a_build_the_panel_keeps_its_picture_and_its_list() {
    // E24 M7 T4c2: the town after a build as play's facts give it, its list in play's order (the
    // town first); the screen keeps the panel's picture and its list, the town's slot its new
    // picture (the day's mark).
    let still = Still::parse(HEROES).unwrap();
    let art = art();
    let facts = still.panel(&town(), &[&town(), &town()], &art).unwrap();
    let quick = still.quick_view(&facts, Vec::new());
    let shown = |panel: PanelFacts| {
        still.shown(
            panel,
            (Vec::new(), quick.clone()),
            TownCreatures::default(),
            [None, None],
        )
    };
    let mut before = shown(facts.clone());
    (before.panel.frames, before.panel.place, before.panel.top) = (vec![7, 20], Some(1), 0);
    (before.place, before.top) = (Some(1), 0);
    let mut after = shown(facts.clone());
    (after.panel.picture, after.panel.frames, after.panel.place) = (19, vec![21, 7], Some(0));
    after.place = Some(0);
    after.keep_panel(&before);
    assert_eq!(after.panel.picture, before.panel.picture);
    assert_eq!(after.panel.frames, [7, 21]);
    assert_eq!((after.panel.place, after.place), (Some(1), Some(1)));
    // A town out of the list keeps the list as it was.
    let mut out = shown(facts);
    out.panel.place = None;
    before.panel.place = None;
    out.keep_panel(&before);
    assert_eq!(out.panel.frames, before.panel.frames);
    // E24 M7 T7c1: the bars before the build kept (the replay's: no garrison hero in its engine
    // game's town).
    let mut bare = before.clone();
    (bare.upper, bare.lower) = (Vec::new(), None);
    (bare.garrison_hero, bare.visitor) = (None, None);
    bare.panel.garrison = (bare.panel.visitor.0.clone(), None);
    bare.panel.visitor.1 = None;
    bare.keep_bars(&before);
    assert_eq!((&bare.upper, &bare.lower), (&before.upper, &before.lower));
    assert_eq!(
        (&bare.garrison_hero, &bare.visitor),
        (&before.garrison_hero, &before.visitor)
    );
    assert_eq!(
        (&bare.panel.garrison, &bare.panel.visitor),
        (&before.panel.garrison, &before.panel.visitor)
    );
}
