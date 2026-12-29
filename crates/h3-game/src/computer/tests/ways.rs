//! Whole turns past a teleporter with one exit (AI-Q102; CPU-PLN-012), on the town fixture
//! (`towns::tests`) with two levels, in the shape of the Dragon Orb's turn: red's hero below on a
//! Subterranean Gate whose tile's special ground raises the spell of its town's guild to Expert
//! (`ai_caster_record` 0x526D40 reads the ground under the hero), the town above, a Learning Stone
//! below. From below the town is worth most; from above, on plain ground, nothing: the Stone, below
//! again.

use h3_adventure::{
    AdventureCommand, Holds, ObjectKindDef, ObjectSetup, ObjectTypeDef, TileMask, Visit,
};
use h3_content::{ArtifactTypeId, TerrainId};
use h3_content_battle::{SpellAi, SpellAiKind, SpellAiKinds};

use super::*;
use crate::tests::key;
use crate::{Answer, HeroArtifactsSetup, SkillOffer};

const HERO: HeroId = HeroId::new(0);
/// The gate's ends, below and above.
const BELOW: Pos = Pos::new(2, 3, 1);
const ABOVE: Pos = Pos::new(2, 3, 0);
/// The town above and the Stone below.
const TOWN: Pos = Pos::new(4, 3, 0);
const STONE: Pos = Pos::new(5, 1, 1);

/// The town fixture's rules for 7 × 7 maps with a gate, the special ground raising the spell's
/// school, the spell worth something at Expert alone; with AI-QUIRK-1 when `slips`.
fn rules(slips: bool) -> GameRuleset {
    towns::tests::rules_edited_with(
        (40, 7),
        |core, towns| {
            towns.towns[0].guild = vec![(key("t:gust"), 10)];
            if !slips {
                without_slips(core);
            }
        },
        |part| {
            part.object_types.push(ObjectTypeDef {
                key: key("t:stairs"),
                name: "Stairs".into(),
                visit: Visit::Enter,
                from_above: true,
                kind_mark: false,
                kind: ObjectKindDef::SubterraneanGate,
            });
        },
        |battle| {
            for field in &mut battle.battlefields {
                if field.key == key("t:holy") {
                    field.expert_schools = vec![key("t:air")];
                }
            }
            battle.spells[0].ai = SpellAi {
                kinds: SpellAiKinds::default().with(SpellAiKind::Special),
                values: [0, 0, 0, 20_000],
            };
        },
    )
}

/// The game with Learning Stones at `stones`, a Mage Guild in red's town when `guild`: every tile
/// seen from the start (red's town's and hero's sight), blue's shut in the rock.
fn state(rules: &GameRuleset, guild: bool, stones: &[Pos]) -> GameState {
    towns::tests::game(rules, 0, |s| {
        let grass = s.map.tiles[0];
        (s.map.width, s.map.height, s.map.levels) = (7, 7, 2);
        s.map.tiles = vec![grass; 98];
        s.difficulty = 0;
        for player in &mut s.players {
            player.human = false;
        }
        // Rock around both levels and beside blue's town and hero in two corners.
        let rim = |at: usize| [at % 7, at / 7].iter().any(|line| [0, 6].contains(line));
        for at in (0..49).filter(|&at| ![0, 48].contains(&at) && (rim(at) || [8, 40].contains(&at)))
        {
            s.map.tiles[at].terrain = TerrainId::from_raw(1);
            s.map.tiles[at + 49].terrain = TerrainId::from_raw(1);
        }
        let _ = s.map.objects.pop();
        s.map.objects[0].anchor = TOWN;
        s.map.objects[1].anchor = Pos::new(0, 0, 0);
        s.towns[0].buildings = towns::tests::built(if guild { &[0] } else { &[] });
        s.heroes[0].pos = BELOW;
        s.heroes[0].details.primary = Some([0, 0, 5, 5]);
        s.heroes[0].details.artifacts = Some(HeroArtifactsSetup {
            worn: h3_heroes::wearing(rules.core(), &[ArtifactTypeId::from_raw(0).into()]),
            backpack: Vec::new(),
        });
        s.heroes[1].pos = Pos::new(6, 6, 0);
        let kind = |k: &str, at| ObjectSetup {
            scenery: Default::default(),
            class: 0,
            anchor: at,
            blocked: TileMask::from_bits(1),
            visitable: TileMask::from_bits(1),
            object_type: rules.adventure().object_type_by_key(k),
            amount: None,
            drawn: TileMask::default(),
            monster: None,
            guards: None,
            holds: Holds::Nothing,
            owner: None,
        };
        s.map.objects.extend([
            kind("t:stairs", BELOW),
            kind("t:stairs", ABOVE),
            ObjectSetup {
                blocked: TileMask::default(),
                visitable: TileMask::default(),
                drawn: TileMask::from_bits(1),
                ..kind("t:holy_ground", BELOW)
            },
        ]);
        let stones = stones.iter().map(|&at| kind("t:stone", at));
        s.map.objects.extend(stones);
    })
}

/// Red's commands of day 1 from `state` by `variant`, at most `most`, the memory's round trip
/// tested at each, and the ends of ways its heroes came out at.
fn played(
    variant: Variant,
    rules: &GameRuleset,
    mut state: GameState,
    most: usize,
) -> (Vec<GameCommand>, Vec<(HeroId, Pos)>) {
    let (mut memory, mut rng) = (Memory::new(), stream());
    let (mut commands, mut crossed) = (Vec::new(), Vec::new());
    while commands.len() < most && commands.last() != Some(&GameCommand::EndTurn) {
        let command = variant.choose(&state, rules, RED, &mut memory, &mut rng);
        let command = command.unwrap();
        run(&mut state, rules, RED, command.clone());
        assert_eq!(Memory::decode(&memory.encode()), Ok(memory.clone()));
        if let Some(turn) = memory.today(1) {
            crossed.clone_from(&turn.crossed);
        }
        commands.push(command);
    }
    (commands, crossed)
}

/// The variants under both sides of AI-QUIRK-1, each with whether the way back closes.
const CASES: [(Variant, bool, bool); 4] = [
    (Variant::Faithful, true, false),
    (Variant::Faithful, false, true),
    (Variant::Fair, true, true),
    (Variant::Fair, false, true),
];

/// Red's hero's way through the gate it stands on.
const THROUGH: GameCommand = GameCommand::Adventure(AdventureCommand::Revisit { hero: HERO });

/// Its step to `(x, y)` of `level`.
fn step(x: u16, y: u16, level: u8) -> GameCommand {
    objects::tests::walk(&[Pos::new(x, y, level)])
}

// covers: CPU-PLN-012, CPU-WLK-011
#[test]
fn a_value_of_the_ground_under_the_hero_sends_it_through_a_gate_and_back_once() {
    for (variant, slips, closes) in CASES {
        let rules = rules(slips);
        let (commands, crossed) = played(variant, &rules, state(&rules, true, &[STONE]), 40);
        if closes {
            // Up for the town and down again for the Stone, which it takes then.
            let way = [
                THROUGH,
                THROUGH,
                step(3, 3, 1),
                step(4, 2, 1),
                step(5, 1, 1),
            ];
            assert_eq!(commands[..5], way, "{variant:?} {slips}");
            assert_eq!(commands.last(), Some(&GameCommand::EndTurn));
            assert_eq!(crossed, [(HERO, ABOVE), (HERO, BELOW)]);
        } else {
            // The original's: a point a time, as long as it has points.
            assert_eq!(commands, vec![THROUGH; 40]);
            assert_eq!(crossed, []);
        }
    }
}

// covers: CPU-PLN-012
#[test]
fn a_trip_through_a_gate_for_something_and_back_stays_open() {
    // A Stone above beside the gate, one below farther off: up, the first, down again, the other,
    // as the original's hero.
    let level = GameCommand::Answer(Answer::LevelUp(SkillOffer::Second));
    let way = [
        THROUGH,
        step(2, 2, 0),
        step(2, 1, 0),
        level.clone(),
        step(2, 3, 0),
        step(3, 3, 1),
        step(4, 2, 1),
        step(5, 1, 1),
        level,
        GameCommand::EndTurn,
    ];
    for (variant, slips, closes) in CASES {
        let rules = rules(slips);
        let stones = [Pos::new(2, 1, 0), STONE];
        let (commands, crossed) = played(variant, &rules, state(&rules, false, &stones), 40);
        assert_eq!(commands, way, "{variant:?} {slips}");
        assert_eq!(!crossed.is_empty(), closes, "{variant:?} {slips}");
    }
}
