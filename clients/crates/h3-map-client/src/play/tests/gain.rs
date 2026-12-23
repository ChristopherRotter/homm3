//! What a gain completes in play (E24 M6 T6h, design-m6 §6.48; `crate::gain_play`) on the scripted
//! game's map (`clients/map/games/gain.toml`): a pickup's and a purchase's combination told once
//! from the engine's views, the assembly held back while the market's decision is open and played
//! at its close.

use std::collections::BTreeSet;

use h3_protocol::wire::game::{
    AdventureCommand, Answer, Decision, GameCommand, MarketAnswer, Pos as WirePos,
};

use super::{CASTLE, MapFile, red_view};
use crate::gain_play::{Assemblies, Before};
use crate::hot_seat::{self, HotSeat};
use crate::play::{Kept, begin};
use crate::window::Session as _;

const GAIN: &str = include_str!("../../../../../map/games/gain.toml");

/// The Black Market, the Skull Helmet, the Angel Feather Arrows and Pandora's Box: one tile each,
/// written here.
fn templates() -> Vec<String> {
    [
        ("AVXmktb0", 7, 0),
        ("AVA0020", 5, 20),
        ("AVA0062", 5, 62),
        ("AVA0128", 6, 0),
    ]
    .iter()
    .map(|(def, class, subclass)| {
        format!(
            "{def}.def 0{} 1{} 111111111 000000001 {class} {subclass} 4 0",
            "1".repeat(47),
            "0".repeat(47)
        )
    })
    .collect()
}

#[test]
fn a_gain_s_combination_is_asked_once_and_assembled_when_the_engine_takes_it() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let templates = templates();
    let lines: Vec<&str> = (templates.iter().map(String::as_str))
        .chain([CASTLE])
        .collect();
    let file = MapFile::with("gain", GAIN, &lines);
    // A seed whose Black Market offers the Ring of Life (95), the part missing of the Elixir of
    // Life (131).
    let ring = |hot: &HotSeat<'_>| {
        let view = hot.seat(h3_contracts::PlayerId::new(0)).unwrap();
        match &view.view.as_ref().unwrap().decision {
            Some(Decision::Market { market }) => {
                (market.stock.iter()).position(|e| e.artifact == Some(95))
            }
            _ => None,
        }
    };
    let red = h3_contracts::PlayerId::new(0);
    let step = |hero, x, y| GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero,
            path: vec![WirePos { x, y, level: 0 }],
        },
    };
    let (mut hot, hero, entry) = (0..200)
        .find_map(|seed| {
            let game = begin(&file.0, None, (seed, hot_seat::UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let hero = hot.seat(red).unwrap().view.as_ref().unwrap().hero_list[0];
            // The arrows on the right first, then the market above.
            let mut kept = Kept::default();
            let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
            let mut before = Before::of(&viewed, Some(hero));
            assert_eq!(viewed.hot.play(red, step(hero, 12, 10)).unwrap(), None);
            let done = before.asked(&mut viewed);
            let wholes: Vec<u32> = done.iter().map(|c| c.whole).collect();
            assert_eq!(wholes, [137], "the Bow of the Sharpshooter");
            assert_eq!(viewed.combinations(), BTreeSet::from([137]));
            // The same gain told again asks nothing.
            assert_eq!(before.asked(&mut viewed), []);
            drop(viewed);
            assert_eq!(hot.play(red, step(hero, 11, 9)).unwrap(), None);
            let entry = ring(&hot)?;
            Some((hot, hero, entry))
        })
        .expect("a seed that offers the Ring of Life");
    let mut kept = Kept::default();
    let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
    let mut before = Before::of(&viewed, Some(hero));
    let buy = MarketAnswer::Buy {
        entry: u8::try_from(entry).unwrap(),
        pay: 6,
    };
    let market = |answer| Answer::Market { answer };
    assert_eq!(viewed.answer(0, market(buy)).unwrap(), None);
    let done = before.asked(&mut viewed);
    assert_eq!(
        done.iter()
            .map(|c| (c.whole, c.parts.clone()))
            .collect::<Vec<_>>(),
        [(131, vec![95])]
    );
    // Its yes waits for the market's leave, then the engine assembles it.
    let worn = |viewed: &dyn crate::window::Session| {
        let view = viewed.view().unwrap();
        let details = h3_map_view::gained::details(&view, hero).unwrap();
        (details.worn.iter().flatten().map(|a| a.artifact)).collect::<Vec<_>>()
    };
    let mut waiting = Assemblies::default();
    let mut lines = Vec::new();
    waiting.add(hero, 131);
    waiting.play(&mut viewed, 0, &mut lines).unwrap();
    assert!(lines.is_empty() && !worn(&viewed).contains(&131));
    assert_eq!(
        viewed.answer(0, market(MarketAnswer::Leave {})).unwrap(),
        None
    );
    waiting.play(&mut viewed, 0, &mut lines).unwrap();
    assert_eq!(lines, ["the combination 131 assembled"]);
    let now = worn(&viewed);
    assert!(now.contains(&131) && !now.contains(&95) && !now.contains(&94));
    // One whose parts are gone is told refused.
    waiting.add(hero, 131);
    waiting.play(&mut viewed, 0, &mut lines).unwrap();
    assert_eq!(
        lines.pop().unwrap(),
        "the combination 131's assembly refused: no part of it worn"
    );
}
