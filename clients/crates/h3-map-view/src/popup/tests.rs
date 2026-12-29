use super::*;
use alloc::string::ToString;
use alloc::vec;

use h3_ui::text::pack::Pack;
use h3_ui::ui::Item;

use crate::layout::AdventureLayout;

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../../map/layouts/adventure.toml")).unwrap()
}

/// A catalogue whose messages show their keys' arguments.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "creature": { "13_one": "Archangel", "13_other": "Archangels" }, "#,
        r#""map": { "hint": { "monster": "{{size}} {{creature}}" }, "#,
        r#""army": { "0": "A few", "8": "A Legion of" }, "#,
        r#""popup": { "count": "{{number}} {{creature}}", "#,
        r#""thousands": "{{thousands}}k {{creature}}", "flee": "(flee)", "fight": "(fight)", "#,
        r#""join": "(join)", "join-for": "(join for {{price}})" } } }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// The popup of `count` of creature 13 with `glance`, pressed in the cell (5, 5).
fn of(creature: u32, count: u32, glance: Option<MonsterGlance>) -> MessageBox {
    let layout = layout();
    monster(
        (&layout.monster_quick_view, &layout.message),
        &texts(),
        (creature, count),
        glance.as_ref(),
        Stand::Cell([5, 5]),
    )
}

fn line(popup: &MessageBox) -> &str {
    &popup.shown.texts[&id::NAME]
}

#[test]
fn a_monsters_popup_without_visions_tells_the_word_and_the_plural() {
    // The size word and the plural for one creature too (MCL-Q200, the user's rule), no answer.
    let popup = of(13, 1, None);
    assert_eq!(line(&popup), "A few Archangels");
    assert_eq!(line(&of(13, 4000, None)), "A Legion of Archangels");
    assert_eq!(line(&of(151, 1, None)), "A few ");
    assert_eq!(popup.shown.frames[&id::PORTRAIT], 15);
    assert!(popup.shown.state(id::ANSWER).hidden);
    assert!(!popup.shown.texts.contains_key(&id::ANSWER));
    // Its frame before its items, in no player's colours, 256 × 256 about the cell's corner.
    assert_eq!(popup.dialog.place, [32, 32]);
    assert_eq!(popup.dialog.shadow, Some([256, 256]));
    assert!(popup.shown.players.is_empty());
    let ids: Vec<u16> = popup.dialog.items.iter().map(Item::id).collect();
    let own = [id::PORTRAIT, id::NAME, id::ANSWER];
    assert!(ids.ends_with(&own) && ids[0] == h3_ui::message::BACKGROUND);
}

#[test]
fn under_visions_the_number_the_name_by_it_and_the_answer() {
    let told = |count, answer| {
        let popup = of(13, 1, Some(MonsterGlance { count, answer }));
        assert!(!popup.shown.state(id::ANSWER).hidden);
        let answer = popup.shown.texts[&id::ANSWER].clone();
        (line(&popup).to_string(), answer)
    };
    let of = |line: &str, answer: &str| (line.to_string(), answer.to_string());
    // One creature the singular, more the plural, from 1000 in thousands, cut (0x52FABC).
    assert_eq!(told(1, GlanceAnswer::Flee), of("1 Archangel", "(flee)"));
    assert_eq!(told(2, GlanceAnswer::Fight), of("2 Archangels", "(fight)"));
    assert_eq!(
        told(999, GlanceAnswer::Join),
        of("999 Archangels", "(join)")
    );
    assert_eq!(
        told(1999, GlanceAnswer::JoinForGold { price: 350 }),
        of("1k Archangels", "(join for 350)")
    );
    // A creature past the names none.
    let popup = monster(
        (&layout().monster_quick_view, &layout().message),
        &texts(),
        (151, 3),
        Some(&MonsterGlance {
            count: 3,
            answer: GlanceAnswer::Fight,
        }),
        Stand::Cell([0, 0]),
    );
    assert_eq!(line(&popup), "3 ");
}

#[test]
fn a_popup_stands_about_its_cell_and_on_the_screen() {
    // The middle at (32 · column, 32 · row), kept in 0 to 799 and 0 to 599 (0x4166F6, 0x417378).
    let monsters = [256, 256];
    assert_eq!(place(Stand::Cell([9, 8]), monsters), [160, 128]);
    assert_eq!(place(Stand::Cell([0, 0]), monsters), [0, 0]);
    assert_eq!(place(Stand::Cell([4, 4]), monsters), [0, 0]);
    assert_eq!(place(Stand::Cell([18, 16]), monsters), [448, 343]);
    let heroes = [194, 186];
    assert_eq!(place(Stand::Cell([18, 16]), heroes), [479, 413]);
    let shown = Shown::default();
    let popup = hero(
        &layout().hero_quick_view,
        shown.clone(),
        Stand::Cell([9, 8]),
    );
    assert_eq!(popup.dialog.shadow, Some(heroes));
    assert_eq!(
        (popup.dialog.place, popup.shown),
        ([191, 163], shown.clone())
    );
    // Beside a list's row its middle at (508, the row's), without the shadow (0x402EFF).
    let popup = hero(&layout().hero_quick_view, shown, Stand::Row(200));
    assert_eq!(
        (popup.dialog.place, popup.dialog.shadow),
        ([411, 107], None)
    );
    assert_eq!(place(Stand::Row(590), heroes), [411, 413]);
}

#[test]
fn a_comparisons_tables_read() {
    let read = |text: &str| Told::read_all(&text.parse::<toml::Table>().unwrap()["popup"]);
    let monster = |more: &str| {
        read(&alloc::format!(
            "[[popup]]\nat = 5\ncell = [3, 4]\nmonster = [13, 7]\n{more}"
        ))
    };
    let told = |glance| {
        Some(vec![Told {
            at: 5,
            point: None,
            cell: [3, 4],
            facts: Facts::Monster(13, 7, glance),
        }])
    };
    assert_eq!(monster(""), told(None));
    for (n, answer) in [
        (0, GlanceAnswer::Flee),
        (1, GlanceAnswer::Fight),
        (2, GlanceAnswer::Join),
        (3, GlanceAnswer::JoinForGold { price: 90 }),
    ] {
        let glance = Some(MonsterGlance { count: 7, answer });
        assert_eq!(monster(&alloc::format!("answer = [{n}, 90]")), told(glance));
    }
    assert_eq!(monster("answer = [4, 0]"), None);
    assert_eq!(monster("answer = [1]"), None);
    // Another monster's told beside one of no kind: none of them.
    assert_eq!(monster("[[popup]]\nat = 6\ncell = [3, 4]"), None);
    let hero = |status: &str, more: &str| {
        read(&alloc::format!(
            "[[popup]]\nat = 5\ncell = [3, 4]\nhero = {{ window = {{ {status} }}, {more} }}"
        ))
    };
    let status = "kind = 3, hero = 9, own_name = 0, skills = [1, 2, 3, 4], morale = 1, luck = 0, \
                  army = [[13, 7], [-1, 0], [-1, 0], [-1, 0], [-1, 0], [-1, 0], [-1, 0]]";
    let more = "portrait = 9, mana = 20, level = 2, owner = 1";
    let told = hero(status, more).unwrap();
    let Facts::Hero(facts) = &told[0].facts else {
        panic!("{told:?}");
    };
    assert_eq!((facts.portrait, facts.mana), (9, 20));
    assert_eq!((facts.level, facts.owner), (2, 1));
    assert_eq!((facts.status.hero, facts.status.morale), (9, 1));
    // Another window's facts, a level or an owner there is none of.
    assert_eq!(hero("kind = 1, frame = 0", more), None);
    assert_eq!(hero(status, &more.replace("level = 2", "level = 3")), None);
    assert_eq!(hero(status, &more.replace("owner = 1", "owner = 8")), None);
    // Neither, both, no table at all.
    assert_eq!(read("[[popup]]\nat = 5\ncell = [3, 4]"), None);
    assert_eq!(read("popup = 3"), None);
    assert_eq!(read("popup = []"), None);
}

/// The `[[popup]]` tables of `text`, one press's at 5 in the cell (3, 4) with `more`.
fn table(more: &str) -> Option<Facts> {
    let text = alloc::format!("[[popup]]\nat = 5\ncell = [3, 4]\npoint = [100, 130]\n{more}");
    let mut told = Told::read_all(&text.parse::<toml::Table>().unwrap()["popup"])?;
    assert_eq!((told.len(), told[0].point), (1, Some([100, 130])));
    told.pop().map(|told| told.facts)
}

#[test]
fn a_comparisons_tables_of_every_other_press_read() {
    for diggable in [false, true] {
        let read = table(&alloc::format!("text = {{ diggable = {diggable} }}"));
        assert_eq!(read, Some(Facts::Text { diggable }));
    }
    let skill = Offer { skill: 3, level: 2 };
    assert_eq!(table("skill = [3, 2]"), Some(Facts::Skill(skill)));
    assert_eq!(table("picture = [8, 7]"), Some(Facts::Picture(8, 7)));
    // A town's: its window a town's, its level up to the whole, its owner a colour.
    let town = |status: &str, level: u8, owner: u8| {
        table(&alloc::format!(
            "town = {{ window = {{ {status} }}, picture = 4, level = {level}, owner = {owner} }}"
        ))
    };
    let status = "kind = 4, name = 7, buildings = [10], garrison = 0, silo = [], income = 1000, \
                  army = [[13, 7], [-1, 0], [-1, 0], [-1, 0], [-1, 0], [-1, 0], [-1, 0]]";
    let Some(Facts::Town(facts)) = town(status, 3, 2) else {
        panic!("a town's");
    };
    assert_eq!((facts.level, facts.quick.owner), (3, 2));
    assert_eq!((facts.quick.picture, facts.quick.status.income), (4, 1000));
    assert_eq!(town(status, 4, 2), None);
    assert_eq!(town(status, 3, 8), None);
    assert_eq!(town("kind = 1, frame = 0", 3, 2), None);
    // A garrison's: its stacks from the first place on.
    let garrison = |army: &str, level: u8| {
        table(&alloc::format!(
            "garrison = {{ army = [{army}], level = {level} }}"
        ))
    };
    let mut army = [None; 7];
    army[0] = Some(Stack {
        creature: 13,
        count: 7,
    });
    let facts = GarrisonFacts {
        army,
        level: 2,
        colours: None,
    };
    assert_eq!(garrison("[13, 7]", 2), Some(Facts::Garrison(facts)));
    assert_eq!(garrison("[13, 7]", 4), None);
    assert_eq!(garrison(&"[13, 7], ".repeat(8), 2), None);
    // Two in one table: none of them.
    assert_eq!(table("skill = [3, 2]\ntext = { diggable = true }"), None);
}
