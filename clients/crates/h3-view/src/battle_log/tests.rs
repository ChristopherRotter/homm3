//! The battle log's tests (E17 M3 T4b-2a), on an invented pack only: the original's text never
//! enters git (ADR-0009).

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{
    Hit, Log, Logged, NEW_FOR, Name, Named, Spread, Stack, defend, entries, fear, heal, luck_good,
    morale_bad, morale_good, shown, strike, text_at, texts, wait, word,
};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;

const PACK: &str = r#"{
    "battle": { "log": {
        "damage_one": "{{attacker}} hits for {{damage}}.",
        "damage_other": "{{attacker}} hit for {{damage}}.",
        "perish_one": "\nA {{creature}} falls.",
        "perish_other": "\n{{count}} {{creature}} fall.",
        "destroyed": "\n{{creature}} wrecked.",
        "wait_one": "{{creature}} holds.",
        "wait_other": "{{creature}} hold.",
        "defend_one": "{{creature}} braces,\n+{{defense}}.",
        "defend_other": "{{creature}} brace,\n+{{defense}}.",
        "morale-good": "{{creature}}: again.",
        "morale-bad": "{{creature}}: frozen.",
        "luck-good": "{{creature}}: lucky.",
        "fear": "{{frightener}} scare {{creature}}.",
        "heal": "{{healer}} mends {{creature}}\nfor {{hit_points}}.",
        "round": "Round.",
        "cast-on": "{{hero}}: {{spell}} on {{creature}}.",
        "resisted": "{{creature}} {{verb}} it.",
        "disrupted": "Ray takes {{defense}}.",
        "drain_one": "{{creature}} drinks {{hit_points}} from {{target}}.",
        "drain_other": "{{creature}} drink {{hit_points}} from {{target}}.",
        "drain-raised_one": "\nOne rises.",
        "drain-raised_other": "\n{{count}} rise.",
        "death-stare_one": "A {{creature}} dies by {{starer}}.",
        "death-stare_other": "{{count}} {{creature}} die by {{starer}}.",
        "thunderbolt": "Bolt on {{creature}}!",
        "poisoned_one": "{{creature}} is poisoned.",
        "poisoned_other": "{{creature}} are poisoned.",
        "petrified_one": "{{creature}} is stone.",
        "petrified_other": "{{creature}} are stone.",
        "raised_one": "{{count}} {{creature}} rises.",
        "raised_other": "{{count}} {{creature}} rise.",
        "regenerated_one": "{{creature}} heals itself.",
        "regenerated_other": "{{creature}} heal themselves.",
        "mana-drained_one": "{{creature}} drains {{hero}}.",
        "mana-drained_other": "{{creature}} drain {{hero}}.",
        "death-blow_one": "{{creature}} blows!",
        "death-blow_other": "{{creature}} blow!",
        "creature-cast_one": "{{creature}} casts {{spell}}",
        "creature-cast_other": "{{creature}} cast {{spell}}",
        "creature-cast-on": " on {{creature}}",
        "channeled_one": "{{creature}} absorbs {{mana}}.",
        "channeled_other": "{{creature}} absorb {{mana}}.",
        "summoned_one": "{{hero}} calls {{count}} {{creature}}.",
        "summoned_other": "{{hero}} calls {{count}} {{creature}}.",
        "acid-breath": "Acid: {{creature}} -{{defense}}.",
        "cast": "{{hero}}: {{spell}}.",
        "death-ripple": "Ripple {{damage}}.",
        "armageddon": "Doom {{damage}}.",
        "destroy-undead": "{{spell}} {{damage}}.",
        "arrow-tower": "tower"
    } },
    "word": {
        "creature_one": "beast", "creature_other": "beasts",
        "resist_one": "shrugs", "resist_other": "shrug"
    },
    "spell": { "t:arrow": "Dart" },
    "moat": { "t:castle": "Moat" },
    "hero": { "t:mage": "Mage" },
    "creature": {
        "t:ant_one": "Ant", "t:ant_other": "Ants",
        "t:bee_one": "Bee", "t:bee_other": "Bees",
        "t:cart_one": "Cart", "t:cart_other": "Carts"
    }
}"#;

fn catalogue() -> Catalogue {
    Catalogue {
        packs: vec![Pack::from_json("en", PACK).unwrap()],
    }
}

fn stack(creature: &str, count: u32) -> Stack<'_> {
    Stack { creature, count }
}

fn hit(creature: &str, damage: u64, kills: u32) -> Hit<'_> {
    Hit {
        creature,
        war_machine: false,
        damage,
        kills,
    }
}

fn line(attacker: Stack<'_>, spread: Spread, hits: &[Hit<'_>]) -> String {
    strike(&catalogue(), attacker, spread, hits)
}

#[test]
fn a_strike_names_its_attacker_and_target_by_their_numbers() {
    let ants = stack("creature.t:ant", 4);
    assert_eq!(
        line(ants, Spread::Target, &[hit("creature.t:bee", 37, 0)]),
        "Ants hit for 37."
    );
    assert_eq!(
        line(
            stack("creature.t:ant", 1),
            Spread::Target,
            &[hit("creature.t:bee", 9, 1)]
        ),
        "Ant hits for 9.\nA Bee falls."
    );
    assert_eq!(
        line(ants, Spread::Target, &[hit("creature.t:bee", 37, 3)]),
        "Ants hit for 37.\n3 Bees fall."
    );
}

#[test]
fn a_war_machine_is_destroyed() {
    let cart = Hit {
        war_machine: true,
        ..hit("creature.t:cart", 120, 1)
    };
    assert_eq!(
        line(stack("creature.t:ant", 20), Spread::Target, &[cart]),
        "Ants hit for 120.\nCart wrecked."
    );
}

#[test]
fn a_breath_adds_in_a_second_creature_but_not_its_targets_own() {
    let ants = stack("creature.t:ant", 2);
    let first = hit("creature.t:bee", 10, 1);
    // Another creature behind: both added up, named by the word for creatures.
    assert_eq!(
        line(ants, Spread::Target, &[first, hit("creature.t:cart", 5, 1)]),
        "Ants hit for 15.\n2 beasts fall."
    );
    // The same creature behind: the target's alone (the original's).
    assert_eq!(
        line(ants, Spread::Target, &[first, hit("creature.t:bee", 5, 2)]),
        "Ants hit for 10.\nA Bee falls."
    );
    // A third hit is never the breath's.
    assert_eq!(
        line(
            ants,
            Spread::Target,
            &[
                first,
                hit("creature.t:cart", 5, 0),
                hit("creature.t:ant", 7, 1)
            ]
        ),
        "Ants hit for 15.\nA beast falls."
    );
}

#[test]
fn hits_around_add_up() {
    let ants = stack("creature.t:ant", 3);
    let bees = [hit("creature.t:bee", 4, 0), hit("creature.t:bee", 6, 2)];
    assert_eq!(
        line(ants, Spread::Around, &bees),
        "Ants hit for 10.\n2 Bees fall."
    );
    let mixed = [
        hit("creature.t:bee", 4, 1),
        hit("creature.t:cart", 6, 0),
        hit("creature.t:bee", 1, 0),
    ];
    assert_eq!(
        line(ants, Spread::Around, &mixed),
        "Ants hit for 11.\nA beast falls."
    );
    assert_eq!(line(ants, Spread::Around, &[]), "Ants hit for 0.");
    assert_eq!(line(ants, Spread::Target, &[]), "Ants hit for 0.");
}

#[test]
fn huge_numbers_saturate() {
    let ants = stack("creature.t:ant", 3);
    let big = [
        hit("creature.t:bee", u64::MAX, u32::MAX),
        hit("creature.t:bee", 1, 1),
    ];
    let text = line(ants, Spread::Around, &big);
    assert_eq!(
        text,
        alloc::format!("Ants hit for {}.\n{} Bees fall.", i64::MAX, u32::MAX)
    );
}

#[test]
fn turns_morale_and_luck() {
    let c = catalogue();
    let one = stack("creature.t:bee", 1);
    let many = stack("creature.t:bee", 12);
    assert_eq!(wait(&c, one), "Bee holds.");
    assert_eq!(wait(&c, many), "Bees hold.");
    assert_eq!(defend(&c, one, 1), "Bee braces,\n+1.");
    assert_eq!(defend(&c, many, 4), "Bees brace,\n+4.");
    assert_eq!(morale_good(&c, many), "Bees: again.");
    assert_eq!(morale_bad(&c, one), "Bee: frozen.");
    assert_eq!(luck_good(&c, many), "Bees: lucky.");
    // E17 M3 T7b-2b-2b: the frightening creature by its own number.
    let ant = stack("creature.t:ant", 1);
    assert_eq!(fear(&c, ant, many), "Ant scare Bees.");
    assert_eq!(fear(&c, stack("creature.t:ant", 2), one), "Ants scare Bee.");
}

#[test]
fn a_line_becomes_one_entry_or_two() {
    let one_line = |_: &str| 1;
    let two_lines = |_: &str| 2;
    let split = |list: &[&str]| list.iter().map(|s| String::from(*s)).collect::<Vec<_>>();
    assert_eq!(entries("Plain.", &two_lines), split(&["Plain."]));
    assert_eq!(entries("Hit.\nFall.", &one_line), split(&["Hit. Fall."]));
    assert_eq!(
        entries("Hit.\nFall.", &two_lines),
        split(&["Hit.", "Fall."])
    );
    assert_eq!(entries("A,\nb\nc", &one_line), split(&["A, b\nc"]));
    assert_eq!(entries("A,\nb\nc", &two_lines), split(&["A,", "b\nc"]));
    // The joined line is what is measured.
    assert_eq!(
        entries("ab\ncd", &|s: &str| i64::from(s != "ab cd") + 1),
        split(&["ab cd"])
    );
}

#[test]
fn the_item_shows_two_entries_from_the_first() {
    let log: Vec<String> = ["One.", "Two.", "Three."].map(String::from).into();
    assert_eq!(shown(&log, 0), "One.\nTwo.");
    assert_eq!(shown(&log, 2), "Three.");
    assert_eq!(shown(&log, 3), "");
    assert_eq!(shown(&[], 0), "");
}

/// The stacks [`word`] names: 1 an Ant, 2 a Bee, 3 a Cart (a war machine).
fn named(id: u8) -> Option<Named> {
    let (creature, war_machine) = match id {
        1 => ("creature.t:ant", false),
        2 => ("creature.t:bee", false),
        3 => ("creature.t:cart", true),
        _ => return None,
    };
    Some(Named {
        creature: creature.into(),
        war_machine,
    })
}

/// The spell 15, the attacker's hero (E17 M3 T7b-1) and the creature 7 (E17 M5 T5a) [`word`]
/// names.
fn key(name: Name) -> Option<String> {
    match name {
        Name::Spell(15) => Some("spell.t:arrow".into()),
        Name::Hero(0) => Some("hero.t:mage".into()),
        Name::Moat => Some("moat.t:castle".into()),
        Name::Creature(7) => Some("creature.t:bee".into()),
        _ => None,
    }
}

fn worded(logged: &Logged) -> Option<String> {
    word(&catalogue(), logged, &named, &key)
}

#[test]
fn a_cast_names_its_hero_spell_and_target() {
    let cast = |side, spell, target, count| Logged::Cast {
        side,
        spell,
        target,
        count,
    };
    assert_eq!(
        worded(&cast(0, 15, 1, 3)).as_deref(),
        Some("Mage: Dart on Ants.")
    );
    assert_eq!(
        worded(&cast(0, 15, 2, 1)).as_deref(),
        Some("Mage: Dart on Bee.")
    );
    for unnamed in [cast(1, 15, 1, 3), cast(0, 16, 1, 3), cast(0, 15, 9, 3)] {
        assert_eq!(worded(&unnamed), None);
    }
    let resisted = |stack, count| Logged::Resisted { stack, count };
    assert_eq!(worded(&resisted(2, 1)).as_deref(), Some("Bee shrugs it."));
    assert_eq!(worded(&resisted(1, 4)).as_deref(), Some("Ants shrug it."));
    assert_eq!(worded(&resisted(9, 4)), None);
    let damage = |spell, hit| Logged::SpellDamage { spell, hit };
    assert_eq!(
        worded(&damage(15, (1, 20, 0))).as_deref(),
        Some("Dart hits for 20.")
    );
    assert_eq!(
        worded(&damage(15, (3, 40, 1))).as_deref(),
        Some("Dart hits for 40.\nCart wrecked.")
    );
    assert_eq!(worded(&damage(16, (1, 20, 0))), None);
    assert_eq!(worded(&damage(15, (9, 20, 0))), None);
}

#[test]
fn spells_without_a_target_name_their_hero_spell_and_damage() {
    // E17 M3 T7c-1: a cast without a target, Death Ripple's and Destroy Undead's damage, an area
    // spell's on one stack and on several.
    let all = |side, spell| Logged::CastAll { side, spell };
    assert_eq!(worded(&all(0, 15)).as_deref(), Some("Mage: Dart."));
    assert_eq!(worded(&all(1, 15)), None);
    assert_eq!(worded(&all(0, 16)), None);
    let mass = |spell, undead| Logged::MassDamage {
        spell,
        damage: 35,
        undead,
    };
    assert_eq!(worded(&mass(16, false)).as_deref(), Some("Ripple 35."));
    assert_eq!(worded(&mass(15, true)).as_deref(), Some("Dart 35."));
    assert_eq!(worded(&mass(16, true)), None);
    // E17 M3 T7c-2: Armageddon's damage.
    assert_eq!(
        worded(&Logged::Armageddon { damage: 80 }).as_deref(),
        Some("Doom 80.")
    );
    let area = |spell, kills, target| Logged::AreaDamage {
        spell,
        damage: 30,
        kills,
        target,
    };
    assert_eq!(
        worded(&area(15, 1, Some(1))).as_deref(),
        Some("Dart hits for 30.\nA Ant falls.")
    );
    assert_eq!(
        worded(&area(15, 3, None)).as_deref(),
        Some("Dart hits for 30.\n3 beasts fall.")
    );
    assert_eq!(worded(&area(15, 0, Some(9))), None);
    assert_eq!(worded(&area(16, 0, None)), None);
}

#[test]
fn a_heal_names_the_tent_and_its_patient() {
    let c = catalogue();
    assert_eq!(
        heal(
            &c,
            stack("creature.t:cart", 1),
            stack("creature.t:ant", 3),
            25
        ),
        "Cart mends Ants\nfor 25."
    );
}

#[test]
fn each_happening_has_its_line() {
    let strike = Logged::Strike {
        attacker: 1,
        count: 2,
        spread: Spread::Target,
        hits: vec![(2, 30, 1), (3, 5, 1)],
    };
    // Two kinds hit: the word for creatures; the second a war machine that stays unnamed.
    assert_eq!(
        worded(&strike).as_deref(),
        Some("Ants hit for 35.\n2 beasts fall.")
    );
    let wrecked = Logged::Strike {
        attacker: 2,
        count: 1,
        spread: Spread::Around,
        hits: vec![(3, 9, 1)],
    };
    assert_eq!(
        worded(&wrecked).as_deref(),
        Some("Bee hits for 9.\nCart wrecked.")
    );
    let wait = Logged::Wait { stack: 1, count: 1 };
    assert_eq!(worded(&wait).as_deref(), Some("Ant holds."));
    // A defend's gain: max(1, defense × 20 / 100), 7 → 1, 0 → 1, 10 → 2 (E17 M3 T7b-2a: the
    // defense the line carries, Disrupting Ray's lowered one).
    let defend = Logged::Defend {
        stack: 2,
        count: 4,
        defense: 7,
    };
    assert_eq!(worded(&defend).as_deref(), Some("Bees brace,\n+1."));
    let zero = Logged::Defend {
        stack: 2,
        count: 1,
        defense: 0,
    };
    assert_eq!(worded(&zero).as_deref(), Some("Bee braces,\n+1."));
    let ten = Logged::Defend {
        stack: 1,
        count: 1,
        defense: 10,
    };
    assert_eq!(worded(&ten).as_deref(), Some("Ant braces,\n+2."));
    let disrupted = Logged::Disrupted {
        stack: 1,
        lowered: 3,
    };
    assert_eq!(worded(&disrupted).as_deref(), Some("Ray takes 3."));
    let heal = Logged::Heal {
        healer: 3,
        target: 1,
        counts: [1, 5],
        hit_points: 12,
    };
    assert_eq!(worded(&heal).as_deref(), Some("Cart mends Ants\nfor 12."));
    let good = Logged::Morale {
        stack: 1,
        count: 1,
        good: true,
    };
    let bad = Logged::Morale {
        stack: 2,
        count: 2,
        good: false,
    };
    assert_eq!(worded(&good).as_deref(), Some("Ant: again."));
    assert_eq!(worded(&bad).as_deref(), Some("Bees: frozen."));
    let luck = Logged::Luck { stack: 1, count: 3 };
    assert_eq!(worded(&luck).as_deref(), Some("Ants: lucky."));
    let fear = Logged::Fear {
        stack: 2,
        count: 1,
        by: 1,
        number: 2,
    };
    assert_eq!(worded(&fear).as_deref(), Some("Ants scare Bee."));
    assert_eq!(worded(&Logged::Round).as_deref(), Some("Round."));
    // What writes no line, and a stack the names lack.
    assert_eq!(worded(&Logged::Action), None);
    assert_eq!(worded(&Logged::Turn(1)), None);
    for ghost in [
        Logged::Strike {
            attacker: 9,
            count: 1,
            spread: Spread::Target,
            hits: vec![],
        },
        Logged::Strike {
            attacker: 1,
            count: 1,
            spread: Spread::Target,
            hits: vec![(9, 1, 0)],
        },
        Logged::Wait { stack: 9, count: 1 },
        Logged::Defend {
            stack: 9,
            count: 1,
            defense: 1,
        },
        Logged::Heal {
            healer: 9,
            target: 1,
            counts: [1, 1],
            hit_points: 1,
        },
        Logged::Heal {
            healer: 3,
            target: 9,
            counts: [1, 1],
            hit_points: 1,
        },
        Logged::Morale {
            stack: 9,
            count: 1,
            good: true,
        },
        Logged::Luck { stack: 9, count: 1 },
        Logged::Fear {
            stack: 1,
            count: 1,
            by: 9,
            number: 1,
        },
        Logged::Fear {
            stack: 9,
            count: 1,
            by: 1,
            number: 1,
        },
    ] {
        assert_eq!(worded(&ghost), None);
    }
}

/// Each character a line: a text of more than one character takes two lines or more.
fn by_chars(text: &str) -> i64 {
    i64::try_from(text.chars().count()).unwrap()
}

/// Ten characters to a line.
fn tens(text: &str) -> i64 {
    i64::try_from(text.chars().count().div_ceil(10)).unwrap()
}

#[test]
fn new_entries_show_and_keep_the_status_line_out() {
    let mut log = Log::default();
    log.status("hint", 0, false);
    assert_eq!(log.text, "hint");
    // One entry, then a line split in two: at most two new, the log shown from the first new.
    log.add("one", 100, &tens);
    assert_eq!((log.fresh, log.first, log.text.as_str()), (1, 0, "one"));
    log.add("two\nthree", 200, &by_chars);
    assert_eq!(log.entries, ["one", "two", "three"]);
    assert_eq!(
        (log.fresh, log.first, log.text.as_str()),
        (2, 1, "two\nthree")
    );
    // The status line waits 3 000 ms from the last showing, unless forced.
    log.status("hint", 200 + NEW_FOR - 1, false);
    assert_eq!(log.text, "two\nthree");
    log.status("forced", 300, true);
    assert_eq!(log.text, "forced");
    log.status("hint", 200 + NEW_FOR, false);
    assert_eq!((log.fresh, log.text.as_str()), (2, "hint"));
}

#[test]
fn settled_entries_empty_the_status_line() {
    let mut log = Log::default();
    // Nothing new: nothing happens.
    log.status("hint", 0, false);
    log.settle(5000);
    assert_eq!(log.text, "hint");
    log.add("one", 100, &tens);
    log.settle(100 + NEW_FOR - 1);
    assert_eq!((log.fresh, log.text.as_str()), (1, "one"));
    log.settle(100 + NEW_FOR);
    assert_eq!((log.fresh, log.text.as_str()), (0, ""));
}

#[test]
fn the_scroll_keeps_two_entries_in_view() {
    let mut log = Log::default();
    // Nothing to show: the text stays.
    log.scroll(1, 0);
    assert_eq!((log.first, log.text.as_str()), (0, ""));
    for (i, line) in ["a", "b", "c", "d"].iter().enumerate() {
        log.add(line, u32::try_from(i).unwrap(), &tens);
    }
    // Two new at most: the last two show.
    assert_eq!((log.fresh, log.first, log.text.as_str()), (2, 2, "c\nd"));
    // Up and down by one, the next-to-last at most, the first at least.
    log.scroll(-1, 10);
    assert_eq!((log.first, log.text.as_str(), log.at), (1, "b\nc", 10));
    log.scroll(3, 11);
    assert_eq!((log.first, log.text.as_str()), (2, "c\nd"));
    log.scroll(-5, 12);
    assert_eq!((log.first, log.text.as_str()), (0, "a\nb"));
    // One entry: the first.
    let mut one = Log::default();
    one.add("a", 0, &tens);
    one.scroll(1, 1);
    assert_eq!((one.first, one.text.as_str()), (0, "a"));
}

#[test]
fn the_item_follows_the_lines_and_turns() {
    let human = |stack: u8| stack == 1;
    let logged = [
        (0, Logged::Turn(1)),
        (10, Logged::Wait { stack: 1, count: 1 }),
        (10, Logged::Turn(2)),
        (20, Logged::Action),
        (20, Logged::Wait { stack: 9, count: 1 }),
        (1000, Logged::Turn(1)),
        (3010, Logged::Turn(2)),
        (3010, Logged::Action),
        (3500, Logged::Round),
        (6500, Logged::Turn(1)),
    ];
    let got = texts(&logged, &worded, &tens, &human);
    assert_eq!(
        got,
        [
            (0, String::new()),
            (10, "Ant holds.".into()),
            (3010, String::new()),
            (3500, "Round.".into()),
            (6500, String::new()),
        ]
    );
    assert_eq!(text_at(&got, 9), "");
    assert_eq!(text_at(&got, 3499), "");
    assert_eq!(text_at(&got, 4000), "Round.");
    assert_eq!(text_at(&[], 4000), "");
}

#[test]
fn the_mouses_hints_and_the_scrolls_enter_the_item() {
    // E17 M3 T6c-2: a hint replaces the item unless new entries showed less than 3 000 ms ago
    // and it is not forced; a human's turn only settles; a scroll shows the entries again.
    let human = |stack: u8| stack == 1;
    let status = |text: &str, forced| Logged::Status {
        text: text.into(),
        forced,
    };
    let logged = [
        (0, Logged::Turn(1)),
        (0, status("Walk here.", false)),
        (10, Logged::Wait { stack: 1, count: 1 }),
        (20, status("Walk here.", false)),
        (30, status("Hit them", true)),
        (40, Logged::Scroll(-1)),
        (3100, Logged::Turn(1)),
        (3100, status("", false)),
    ];
    let got = texts(&logged, &worded, &tens, &human);
    assert_eq!(
        got,
        [
            (0, String::new()),
            (0, "Walk here.".into()),
            (10, "Ant holds.".into()),
            (30, "Hit them".into()),
            (40, "Ant holds.".into()),
            (3100, String::new()),
        ]
    );
    assert_eq!(worded(&status("x", true)), None);
    assert_eq!(worded(&Logged::Scroll(1)), None);
}

#[test]
fn a_host_s_line_enters_the_log_as_it_is() {
    // E24 M8 T6b2: a line the battle's host writes (a network battle's clock warning) is added as
    // it is, new as any entry, and settles with them.
    let human = |stack: u8| stack == 1;
    let line = || Logged::Line("<SYS>:9 left.".into());
    assert_eq!(worded(&line()).as_deref(), Some("<SYS>:9 left."));
    let logged = [
        (0, Logged::Turn(1)),
        (10, Logged::Wait { stack: 1, count: 1 }),
        (500, line()),
        (3600, Logged::Turn(1)),
    ];
    let got = texts(&logged, &worded, &tens, &human);
    assert_eq!(
        got,
        [
            (0, String::new()),
            (10, "Ant holds.".into()),
            (500, "Ant holds.\n<SYS>:9 left.".into()),
            (3600, String::new()),
        ]
    );
}

#[test]
fn the_striker_effects_and_the_spells_after_a_strike_have_their_lines() {
    // E17 M3 T7b-2b-3: Life Drain by the drinkers' number before the raised and the struck
    // stack's before the strike; the raised's row when any.
    let drain = |count, raised| Logged::Drain {
        stack: 1,
        count,
        hit_points: 50,
        raised,
        target: 2,
        target_count: 1,
    };
    assert_eq!(
        worded(&drain(9, 1)).as_deref(),
        Some("Ants drink 50 from Bee.\nOne rises.")
    );
    assert_eq!(
        worded(&drain(1, 0)).as_deref(),
        Some("Ant drinks 50 from Bee.")
    );
    assert_eq!(
        worded(&drain(1, 2)).as_deref(),
        Some("Ant drinks 50 from Bee.\n2 rise.")
    );
    // Death Stare: the struck creature's name by the kills, the Gorgons' by their number.
    let stare = |kills| Logged::DeathStare {
        stack: 1,
        count: 5,
        target: 2,
        kills,
    };
    assert_eq!(worded(&stare(1)).as_deref(), Some("A Bee dies by Ants."));
    assert_eq!(worded(&stare(3)).as_deref(), Some("3 Bees die by Ants."));
    let bolt = Logged::Thunderbolt { stack: 2, count: 1 };
    assert_eq!(worded(&bolt).as_deref(), Some("Bolt on Bee!"));
    let poisoned = |count| Logged::Poisoned { stack: 2, count };
    assert_eq!(worded(&poisoned(1)).as_deref(), Some("Bee is poisoned."));
    assert_eq!(worded(&poisoned(4)).as_deref(), Some("Bees are poisoned."));
    // Stone Gaze's line (E17 M5 T5b1): the stack's name and verb by its number.
    let petrified = |count| Logged::Petrified { stack: 2, count };
    assert_eq!(worded(&petrified(1)).as_deref(), Some("Bee is stone."));
    assert_eq!(worded(&petrified(4)).as_deref(), Some("Bees are stone."));
    // Creatures raised (E17 M3 T7c-3): their name and verb by how many.
    let raised = |count| Logged::Raised { stack: 2, count };
    assert_eq!(worded(&raised(1)).as_deref(), Some("1 Bee rises."));
    assert_eq!(worded(&raised(3)).as_deref(), Some("3 Bees rise."));
    // Summon Elemental's line (E17 M5 T5a): the hero, the count and the creature's name by it;
    // nothing for a hero or a creature the record does not name.
    let summoned = |side, creature, count| Logged::Summoned {
        side,
        creature,
        count,
    };
    assert_eq!(
        worded(&summoned(0, 7, 1)).as_deref(),
        Some("Mage calls 1 Bee.")
    );
    assert_eq!(
        worded(&summoned(0, 7, 6)).as_deref(),
        Some("Mage calls 6 Bees.")
    );
    assert_eq!(worded(&summoned(1, 7, 6)), None);
    assert_eq!(worded(&summoned(0, 8, 6)), None);
    let acid = Logged::AcidBreath {
        stack: 1,
        count: 4,
        lowered: 3,
    };
    assert_eq!(worded(&acid).as_deref(), Some("Acid: Ants -3."));
    // A turn's start (E17 M6 T5d1): regeneration by the stack's number, the mana drain naming the
    // drained side's hero; nothing for a hero the record does not name.
    let regenerated = |count| Logged::Regenerated { stack: 2, count };
    assert_eq!(
        worded(&regenerated(1)).as_deref(),
        Some("Bee heals itself.")
    );
    assert_eq!(
        worded(&regenerated(4)).as_deref(),
        Some("Bees heal themselves.")
    );
    let drained = |count, side| Logged::ManaDrained {
        stack: 1,
        count,
        side,
    };
    assert_eq!(worded(&drained(1, 0)).as_deref(), Some("Ant drains Mage."));
    assert_eq!(worded(&drained(5, 0)).as_deref(), Some("Ants drain Mage."));
    assert_eq!(worded(&drained(5, 1)), None);
    // A Death Blow and a creature's cast (E17 M6 T5d2a): the striker's or the caster's name and
    // verb by its number, the target's name by its own; nothing for a spell the record does not
    // name.
    let blow = |count| Logged::DeathBlow { stack: 2, count };
    assert_eq!(worded(&blow(1)).as_deref(), Some("Bee blows!"));
    assert_eq!(worded(&blow(3)).as_deref(), Some("Bees blow!"));
    let lust = |count, spell, target_count| Logged::CreatureCast {
        stack: 1,
        count,
        spell,
        target: 2,
        target_count,
    };
    assert_eq!(
        worded(&lust(1, 15, 1)).as_deref(),
        Some("Ant casts Dart on Bee")
    );
    assert_eq!(
        worded(&lust(4, 15, 6)).as_deref(),
        Some("Ants cast Dart on Bees")
    );
    assert_eq!(worded(&lust(4, 16, 6)), None);
    // The Familiars' channel (E17 M6 T5d2b): their name and verb by their number, the mana.
    let channel = |count, mana| Logged::Channeled {
        stack: 2,
        count,
        mana,
    };
    assert_eq!(worded(&channel(1, 3)).as_deref(), Some("Bee absorbs 3."));
    assert_eq!(worded(&channel(7, 12)).as_deref(), Some("Bees absorb 12."));
    // A stack the record does not name writes nothing.
    for unnamed in [
        Logged::Drain {
            stack: 1,
            count: 1,
            hit_points: 50,
            raised: 0,
            target: 9,
            target_count: 1,
        },
        Logged::Drain {
            stack: 9,
            count: 1,
            hit_points: 50,
            raised: 0,
            target: 2,
            target_count: 1,
        },
        Logged::DeathStare {
            stack: 9,
            count: 5,
            target: 2,
            kills: 1,
        },
        Logged::DeathStare {
            stack: 1,
            count: 5,
            target: 9,
            kills: 1,
        },
        Logged::Raised { stack: 9, count: 1 },
        Logged::Thunderbolt { stack: 9, count: 1 },
        Logged::Poisoned { stack: 9, count: 1 },
        Logged::Petrified { stack: 9, count: 1 },
        Logged::Regenerated { stack: 9, count: 1 },
        Logged::DeathBlow { stack: 9, count: 1 },
        Logged::Channeled {
            stack: 9,
            count: 1,
            mana: 1,
        },
        Logged::CreatureCast {
            stack: 9,
            count: 1,
            spell: 15,
            target: 2,
            target_count: 1,
        },
        Logged::CreatureCast {
            stack: 1,
            count: 1,
            spell: 15,
            target: 9,
            target_count: 1,
        },
        Logged::ManaDrained {
            stack: 9,
            count: 1,
            side: 0,
        },
        Logged::AcidBreath {
            stack: 9,
            count: 1,
            lowered: 3,
        },
    ] {
        assert_eq!(worded(&unnamed), None);
    }
}

#[test]
fn a_turret_s_shot_names_the_arrow_tower() {
    // E17 M4 T2b: `battle_log_damage` named by the arrow tower, its number 1.
    let turret = |hit| Logged::Turret { hit };
    assert_eq!(
        worded(&turret((2, 13, 1))).as_deref(),
        Some("tower hits for 13.\nA Bee falls.")
    );
    assert_eq!(worded(&turret((9, 13, 1))), None);
}

#[test]
fn the_moat_s_damage_names_the_town_s_moat() {
    // E17 M4 T2c-1: `battle_log_damage` named by the town's moat, its number 1; none without
    // the town's name or the stack.
    let moat = |hit| Logged::Moat { hit };
    assert_eq!(
        worded(&moat((1, 70, 0))).as_deref(),
        Some("Moat hits for 70.")
    );
    assert_eq!(worded(&moat((9, 70, 0))), None);
    assert_eq!(
        word(&catalogue(), &moat((1, 70, 0)), &named, &|_| None),
        None
    );
}
