//! Travel and the Grail in the plans (E09 T84; the town epic's design note §156, exit criteria 2
//! to 8): Town Portal's casters among the plans' heroes ([`Portal`]: the spell of its own and
//! Earth Magic at a level below Advanced and from it), the gated Infernos (a visited one and
//! another of its visitor's owner: [`services::GATED_INFERNO`]), the Obelisks near the heroes, the
//! Grail buried on a hero's tile (radius 0: no draw) and the Grail carried into a Castle's or a
//! Rampart's ([`services::GRAIL_TOWNS`]), drawn with the service towns ([`travel`],
//! [`travelled`]; the properties' `service_plan`) so that the cover tests keep their cases. The
//! oracles: [`check_portal`] (TWN-TPT-001 to -003: the arrival, the points, the mana, no town
//! visit), [`check_obelisks`] (TWN-OBL-001: the marks of the visitor's team, a repeat, the counts
//! in the views), [`check_owner_bonuses`] (TWN-GRB-002: the Colossus' and the Spirit Guardian's
//! +2 for every hero of the owner); the Castle Gate's, the dig's and the Grail's build's are the
//! listing's (`check_town_gate`, `check_digs`, `check_town_builds`). The cover test
//! [`the_plans_travel_and_find_the_grail`] counts what the games meet.

use h3_adventure::AdventureSpell;
use h3_content::Affects;
use h3_contracts::{BattleEffect, EffectSource};
use h3_game::{ObeliskCount, own_facts, puzzle};

use super::*;

/// Town Portal's spell code (TWN-TPT-001).
pub(super) const TOWN_PORTAL: u8 = 9;
/// Earth Magic's skill code: Town Portal's school.
const EARTH_MAGIC: u8 = 17;
/// The Grail's artifact code (the core's `grail`).
const GRAIL: u16 = 2;
/// The mastery from which Town Portal names its town (TWN-TPT-002: Advanced).
const CHOSEN_FROM: u8 = 2;

/// A plan's Town Portal caster (E09 T84): a hero (modulo the plan's) knowing Town Portal of its
/// own on a SoD map, wearing a Spell Book, with Earth Magic at `earth` (0: none, then Basic,
/// Advanced, Expert) and its knowledge (ten spell points each; primary skills 1, 1, 1 and it, as
/// a caster's).
#[derive(Debug, Clone, Copy)]
pub(in crate::tests) struct Portal {
    pub(super) hero: u8,
    pub(super) earth: u8,
    pub(super) knowledge: u8,
}

/// A plan's travel and Grail (E09 T84; [`Plan::travel`]): its Town Portal casters, its Obelisks
/// (each one's entrance two columns left of a hero's tile to two right and two rows above to two
/// below, and the hero, modulo the plan's) and the hero on whose tile the Grail lies buried.
#[derive(Debug, Clone, Default)]
pub(in crate::tests) struct Travel {
    pub(super) portals: Vec<Portal>,
    pub(super) obelisks: Vec<((u8, u8), u8)>,
    pub(super) grail: Option<u8>,
}

/// Travel's towns as drawn ([`travelled`]): the gated Infernos' hero and the second one's entrance
/// offset from it (as [`TownPlan::at`]'s), and each Grail town's hero and kind (a Rampart if
/// true, else a Castle).
type Towns = (Option<(u8, (u8, u8))>, Vec<(u8, bool)>);

/// A plan's Town Portal casters ([`Portal`]): one or two.
fn portals() -> impl Strategy<Value = Vec<Portal>> {
    let portal = (any::<u8>(), 0u8..=3, 2u8..=8).prop_map(|(hero, earth, knowledge)| Portal {
        hero,
        earth,
        knowledge,
    });
    vec(portal, 1..=2)
}

/// A plan's Obelisks: one to three near the heroes.
fn obelisks() -> impl Strategy<Value = Vec<((u8, u8), u8)>> {
    vec(((0u8..5, 0u8..5), any::<u8>()), 1..=3)
}

/// The gated Infernos' draw ([`Towns`]' first).
fn gates() -> impl Strategy<Value = (u8, (u8, u8))> {
    (any::<u8>(), (0u8..5, 0u8..4))
}

/// The properties' travel (E09 T84): each part in about half the plans, so that the plans keep
/// most of their games: Town Portal's casters, the Obelisks, the Grail, the gated Infernos and a
/// Grail town.
pub(super) fn travel() -> impl Strategy<Value = (Travel, Towns)> {
    (
        prop_oneof![Just(Vec::new()), portals()],
        prop_oneof![Just(Vec::new()), obelisks()],
        proptest::option::of(any::<u8>()),
        proptest::option::of(gates()),
        vec((any::<u8>(), any::<bool>()), 0..=1),
    )
        .prop_map(|(portals, obelisks, grail, gates, grails)| {
            let travel = Travel {
                portals,
                obelisks,
                grail,
            };
            (travel, (gates, grails))
        })
}

/// The cover test's travel ([`the_plans_travel_and_find_the_grail`]): every part, a Grail town or
/// two.
fn every_travel() -> impl Strategy<Value = (Travel, Towns)> {
    (
        portals(),
        obelisks(),
        any::<u8>(),
        gates(),
        vec((any::<u8>(), any::<bool>()), 1..=2),
    )
        .prop_map(|(portals, obelisks, grail, gates, grails)| {
            let travel = Travel {
                portals,
                obelisks,
                grail: Some(grail),
            };
            (travel, (Some(gates), grails))
        })
}

/// `plan` with `travel` and its towns appended to the plan's (laid out after them): the gated
/// Infernos, the first visited by the hero its draw names (taken modulo the plan's heroes, as
/// [`services`]' visited towns), the second owned by that hero's player (the hero's index as the
/// colour's: the plans' owners go round the players); each Grail town visited by its hero, who
/// carries the Grail in its backpack (TWN-GRB-001: the town's hall offers the Grail's building).
pub(super) fn travelled(mut plan: Plan, (travel, (gates, grails)): (Travel, Towns)) -> Plan {
    let heroes = plan.heroes.len();
    let hero = |n: u8| u8::try_from(usize::from(n) % heroes).unwrap();
    if let Some((n, at)) = gates {
        let gate = services::GATED_INFERNO;
        let h = hero(n);
        plan.towns
            .push(services::town_of(gate, ((2, 0), h), None, true));
        plan.towns
            .push(services::town_of(gate, (at, h), Some(h), false));
    }
    for (n, rampart) in grails {
        let h = hero(n);
        let kind = services::GRAIL_TOWNS[usize::from(rampart)];
        plan.towns
            .push(services::town_of(kind, ((2, 0), h), None, true));
        if plan.backpacks.len() <= usize::from(h) {
            plan.backpacks.resize(usize::from(h) + 1, Vec::new());
        }
        plan.backpacks[usize::from(h)].push(GRAIL);
    }
    plan.travel = travel;
    plan
}

/// The objects of [`KINDS`] the plan's travel lays out ([`lay_out`]'s templates).
pub(super) fn objects(travel: &Travel) -> impl Iterator<Item = usize> {
    let obelisk = (!travel.obelisks.is_empty()).then_some(OBELISK_OBJECT);
    obelisk
        .into_iter()
        .chain(travel.grail.map(|_| GRAIL_OBJECT))
}

/// The plan's Obelisks and Grail laid out after its towns (E09 T84; [`Plan::travel`]): each
/// Obelisk on its tile near its hero where that tile is land, no hero's and none an object laid
/// out before blocks or is visited on (`covered`, which takes it); the Grail's object on its
/// hero's tile (land, [`lay_out`]), radius 0. Plans without travel keep their maps.
pub(super) fn travel_laid_out(
    m: &mut RawMap,
    plan: &Plan,
    heroes: &[(Spot, &Slots)],
    covered: &mut Vec<Spot>,
) {
    let side = plan.side;
    for &((dx, dy), hero) in &plan.travel.obelisks {
        let ((hx, hy, z), _) = heroes[usize::from(hero) % heroes.len()];
        let at = |h: u8, d: u8| (h + side + d - 2) % side;
        let spot = (at(hx, dx), at(hy, dy), z);
        let index = (usize::from(z) * usize::from(side) + usize::from(spot.1)) * usize::from(side)
            + usize::from(spot.0);
        let land = m.terrain.tiles[index].terrain < 8;
        let taken = covered.contains(&spot) || heroes.iter().any(|&(at, _)| at == spot);
        if !land || taken {
            continue;
        }
        let template = 1 + u32::try_from(OBELISK_OBJECT).unwrap();
        let mut o = object(spot.0, spot.1, template, Body::None);
        o.pos.z = z;
        m.objects.push(o);
        covered.push(spot);
    }
    if let Some(hero) = plan.travel.grail {
        let ((x, y, z), _) = heroes[usize::from(hero) % heroes.len()];
        let template = 1 + u32::try_from(GRAIL_OBJECT).unwrap();
        let mut o = object(x, y, template, Body::Grail { radius: 0 });
        o.pos.z = z;
        m.objects.push(o);
    }
}

/// The plan's Town Portal caster at the hero `index` of `heroes`, if one is (the first whose hero
/// this is, modulo), on a SoD map alone (the map's own spells).
pub(super) fn portal_of(plan: &Plan, index: usize, heroes: usize) -> Option<Portal> {
    (plan.version == Version::Sod)
        .then(|| {
            (plan.travel.portals.iter())
                .find(|p| usize::from(p.hero) % heroes.max(1) == index)
                .copied()
        })
        .flatten()
}

/// `skills` with Earth Magic at `earth` (none at 0), in place of the hero's own level of it, else
/// appended, else in the eighth slot.
pub(super) fn with_earth(skills: &mut Vec<(u8, u8)>, earth: u8) {
    skills.retain(|&(skill, _)| skill != EARTH_MAGIC);
    if earth > 0 {
        skills.truncate(7);
        skills.push((EARTH_MAGIC, earth));
    }
}

/// Whether `spell` is Town Portal by the adventure part (TWN-TPT-001).
fn is_portal(rules: &GameRuleset, spell: h3_content::SpellId) -> bool {
    rules.adventure().adventure_spell(spell) == Some(AdventureSpell::TownPortal)
}

/// An accepted Town Portal (TWN-TPT-001 to -003; E09 T84, the town epic's design note §144) from
/// `before` to `after` with its `events`, read independently of `h3_game`: the mastery its
/// `SpellCast` tells names a town from Advanced (a target) and not below; the destination a town
/// of the caster's owner's team with an entrance, the target's, or below Advanced the one whose
/// entrance is nearest the caster by dx² + dy², the level ignored, the first in town order on a
/// tie; no other hero on that entrance before (the caster no obstacle, MCL-Q218), the caster in no
/// boat. The caster stands on the entrance as the town's visitor, its points less the parameters'
/// at the mastery (300, 200 at Expert), at least 0, its day's maximum kept, its spell points less
/// the spell's cost at the mastery (the cost told); its `HeroTeleported` told; the other heroes
/// where they stood; no town visit: the towns' records, the caster's visit marks and town marks,
/// its primary skills, experience and spells (MCL-Q219: no learning at the arrival) unchanged
/// (TD-32), unless the check after the command defeated a player. Any other command passes.
///
/// Since E09 T92c (TWN-TPT-004) a caster whose player is a computer under AI-QUIRK-1's flag jumps
/// in the original computer's form: the destination a town of its player's own, below Advanced
/// the nearest on the caster's level; no hero on its entrance, the caster included; the points
/// and the cost at the mastery on the destination (the caster's book there, GAM-SPL-002, after the
/// jump), the points at least 0 whatever they were; and no hero's spells changed (no garrison
/// hero's learning either).
pub(super) fn check_portal(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    command: &GameCommand,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let GameCommand::Cast {
        hero,
        spell,
        target,
    } = *command
    else {
        return Ok(());
    };
    if !is_portal(rules, spell) {
        return Ok(());
    }
    let Some((mastery, cost)) = events.iter().find_map(|e| match *e {
        GameEvent::SpellCast { mastery, cost, .. } => Some((mastery, cost)),
        _ => None,
    }) else {
        return Err(fail(format!("{command:?} told {events:?}")));
    };
    let (b, a) = (before.adventure(), after.adventure());
    let was = b.hero(hero).unwrap();
    prop_assert_eq!(target.is_some(), mastery >= CHOSEN_FROM, "{:?}", command);
    prop_assert!(was.boat.is_none());
    let computer = before.human(was.owner) == Some(false)
        && (rules.core().quirks()).is_enabled(h3_content::ORIGINAL_COMPUTER_SLIPS);
    let map = b.map();
    let towns: Vec<(TownId, TilePos)> = (0..map.towns().len())
        .filter_map(|place| {
            let owner = b.owner(map.towns()[place])?;
            let town = town_id(place);
            let entrance = map.town_entrance(town)?;
            let mine = if computer {
                owner == was.owner
            } else {
                b.allied(owner, was.owner)
            };
            mine.then_some((town, entrance))
        })
        .filter(|&(_, entrance)| !computer || target.is_some() || entrance.level == was.pos.level)
        .collect();
    let distance = |pos: TilePos| {
        let (dx, dy) = (
            i64::from(pos.x) - i64::from(was.pos.x),
            i64::from(pos.y) - i64::from(was.pos.y),
        );
        dx * dx + dy * dy
    };
    let chosen = match target {
        Some(target) => towns.iter().find(|&&(_, entrance)| entrance == target),
        None => towns
            .iter()
            .fold(None, |best: Option<&(TownId, TilePos)>, town| match best {
                Some(held) if distance(held.1) <= distance(town.1) => best,
                _ => Some(town),
            }),
    };
    let Some(&(town, to)) = chosen else {
        return Err(fail(format!("{command:?}: no team town in {towns:?}")));
    };
    // MCL-Q218: the caster is no obstacle to its own town; the computer's is (TWN-TPT-004).
    prop_assert!(
        b.heroes()
            .iter()
            .all(|on| on.pos != to || (on.id == hero && !computer)),
        "{:?} occupied",
        to
    );
    // TWN-TPT-004: the computer's points and cost at the mastery on the destination.
    let there = if computer {
        let book = after
            .book_spells(rules, was.owner, hero)
            .unwrap_or_default();
        let known = book.iter().find(|known| known.spell == spell);
        known.map_or(mastery, |known| known.mastery)
    } else {
        mastery
    };
    let points = rules
        .adventure()
        .params()
        .spells()
        .map_or(0, |p| p.portal_points[usize::from(there.min(3))]);
    let is = a.hero(hero).unwrap();
    prop_assert_eq!(
        (is.pos, is.movement, is.max_movement),
        (to, was.movement.saturating_sub(points), was.max_movement)
    );
    prop_assert_eq!(a.town_visitor(town), Some(hero));
    let price = rules
        .core()
        .spell(spell)
        .map_or(1, |s| s.cost[usize::from(there.min(3))].max(1));
    prop_assert_eq!(cost, price);
    let mana = |game: &GameState| game.hero(hero).map(|d| d.mana);
    prop_assert_eq!(mana(after), mana(before).map(|m| m.saturating_sub(price)));
    let teleported = events.iter().any(|e| {
        matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::HeroTeleported { hero: h, from, to: t, .. },
            ..
        }) if *h == hero && *from == Some(was.pos) && *t == Some(to))
    });
    prop_assert!(teleported, "{:?}", events);
    // E10 T4: the check after the command may defeat a player or end the game (GAM-END-003,
    // -006; goal 10's moment, `Moment::Entered`): its steps are `h3_game`'s tests'.
    let ended = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::PlayerDefeated { .. } | GameEvent::GameOver { .. }
        )
    });
    if ended {
        return Ok(());
    }
    for on in b.heroes().iter().filter(|on| on.id != hero) {
        prop_assert_eq!(a.hero(on.id).map(|h| h.pos), Some(on.pos));
    }
    // No town visit (TD-32): no building visited once, no Stables, no Vortex.
    prop_assert_eq!(after.towns(), before.towns());
    prop_assert_eq!(a.visit_marks(hero), b.visit_marks(hero));
    prop_assert_eq!(a.holds_town_mark(town, hero), b.holds_town_mark(town, hero));
    // MCL-Q219: the traveller learns no spell at the arrival (the garrison hero alone).
    let (d0, d1) = (before.hero(hero).unwrap(), after.hero(hero).unwrap());
    prop_assert_eq!(
        (d1.primary, d1.experience, &d1.spells),
        (d0.primary, d0.experience, &d0.spells)
    );
    // TWN-TPT-004: no garrison hero learns either.
    if computer {
        for (_, on) in b.town_heroes() {
            let spells = |game: &GameState| game.hero(on.id).map(|d| d.spells.clone());
            prop_assert_eq!(spells(after), spells(before), "{:?}", on.id);
        }
    }
    Ok(())
}

/// Every Town Portal cast at a target its hero's query gives `player` (E09 T84): probed, each
/// accepted and checked by [`check_portal`].
pub(super) fn check_portal_targets(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> Result<(), TestCaseError> {
    let spells = rules.adventure().spells().iter();
    let portal = spells
        .map(|&(spell, _)| spell)
        .find(|&s| is_portal(rules, s));
    let Some(spell) = portal else {
        return Ok(());
    };
    for hero in state.adventure().hero_list(player) {
        for target in legal_cast_targets(state, rules, Actor::Player(player), (hero, spell)) {
            let command = GameCommand::Cast {
                hero,
                spell,
                target: Some(target),
            };
            let mut probe = state.clone();
            let mut events = Vec::new();
            let result = apply(
                &mut probe,
                rules,
                Actor::Player(player),
                command.clone(),
                &mut events,
            );
            unglance(&mut events);
            prop_assert!(result.is_ok(), "{:?} rejected: {:?}", command, result);
            check_portal(rules, (state, &probe), &command, &events)?;
        }
    }
    Ok(())
}

/// The Obelisks the new game numbered (TWN-OBL-001; E09 T84), read independently: the map's
/// objects of the Obelisk kind by their entrance tile (the plans' one tile, entered on the anchor:
/// level, row, column, then object index), the first of the part's cap.
pub(super) fn check_numbered(rules: &GameRuleset, state: &GameState) -> Result<(), TestCaseError> {
    let map = state.adventure().map();
    let part = rules.adventure();
    let mut numbered: Vec<(u8, u16, u16, usize)> = (map.objects().iter().enumerate())
        .filter(|(_, o)| {
            (o.object_type.and_then(|ty| part.object_type(ty)))
                .is_some_and(|ty| matches!(ty.kind, ObjectKind::Obelisk))
        })
        .map(|(i, o)| (o.anchor.level, o.anchor.y, o.anchor.x, i))
        .collect();
    numbered.sort_unstable();
    numbered.truncate(usize::from(part.params().obelisks().unwrap_or(0)));
    let expected: Vec<usize> = numbered.iter().map(|&(.., i)| i).collect();
    prop_assert_eq!(map.obelisks(), &expected[..]);
    prop_assert_eq!(usize::from(map.obelisk_count()), expected.len());
    Ok(())
}

/// The Obelisks' marks across a command (TWN-OBL-001, TWN-VEW-007; E09 T84), from `before` to
/// `after` with its `events`, read independently of `h3_game`: each `ObeliskVisited` names an
/// Obelisk of the map by its type and anchor, its hero standing on it after; it is first where its
/// hero's player held no mark of a numbered one, and then marks every player of that player's
/// team (allied, humans and computers), told to the team; a repeat (or an Obelisk past the cap)
/// changes nothing. Every player's marks are those before with the first visits' and nothing else,
/// its count their number; and the visitor's team's views show it: the observation's count and
/// the puzzle's, of the numbered count.
pub(super) fn check_obelisks(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let (b, a) = (before.adventure(), after.adventure());
    let map = b.map();
    let count = map.obelisk_count();
    let players: Vec<PlayerId> = (0..before.players())
        .map(|p| PlayerId::new(u8::try_from(p).unwrap()))
        .collect();
    let mut marks: Vec<Vec<bool>> = (players.iter())
        .map(|&p| (0..count).map(|n| b.has_obelisk(p, n)).collect())
        .collect();
    let mut told = Vec::new();
    for e in events {
        let GameEvent::Adventure(AdventureEvent {
            kind:
                AdventureEventKind::ObeliskVisited {
                    hero,
                    object_type,
                    anchor,
                    first,
                },
            seen_by,
        }) = *e
        else {
            continue;
        };
        let object = (map.objects().iter())
            .position(|o| o.anchor == anchor && o.object_type == Some(object_type));
        let Some(object) = object else {
            return Err(fail(format!("{e:?} names no object")));
        };
        let visitor = b.hero(hero).or_else(|| a.hero(hero)).unwrap().owner;
        if let Some(on) = a.hero(hero) {
            prop_assert!(
                map.objects()[object].covers(on.pos).1,
                "{:?} at {:?}",
                e,
                on.pos
            );
        }
        let team: Vec<PlayerId> = (players.iter().copied())
            .filter(|&p| b.allied(p, visitor))
            .collect();
        let viewers = team.iter().fold(Viewers::NONE, |v, &p| v.with(p));
        prop_assert_eq!(seen_by, viewers, "{:?}", e);
        let number = map.obelisk_number(object);
        let held = number.is_some_and(|n| marks[visitor.index()][usize::from(n)]);
        prop_assert_eq!(first, number.is_some() && !held, "{:?}", e);
        if let (true, Some(n)) = (first, number) {
            for p in &team {
                marks[p.index()][usize::from(n)] = true;
            }
            told.extend(&team);
        }
    }
    for (&p, held) in players.iter().zip(&marks) {
        for (n, &mark) in (0u8..).zip(held) {
            prop_assert_eq!(a.has_obelisk(p, n), mark, "{:?} {}", p, n);
        }
        let visited = u8::try_from(held.iter().filter(|&&m| m).count()).unwrap();
        prop_assert_eq!(a.obelisks_visited(p), visited, "{:?}", p);
        if told.contains(&p) {
            let shown = ObeliskCount {
                visited,
                numbered: count,
            };
            prop_assert_eq!(observe(after, rules, Viewer::Player(p)).obelisks, shown);
            let pieces = puzzle(after, rules, p).map(|v| (v.visited, v.obelisks));
            prop_assert_eq!(pieces, Some((visited, count)), "{:?}", p);
        }
    }
    Ok(())
}

/// What every hero of each player is given by its player's towns (TWN-GRB-002; E09 T84), read
/// independently of `h3_game`: the largest `owner_morale` among the buildings ever built of the
/// player's towns (the first town in town order, the first building in its record's order among
/// the largest), the same of `owner_luck`, each a `Morale` or `Luck` effect on its own side of the
/// building's source; every own hero's facts carry exactly those among their building-sourced
/// effects (the Colossus' +2 morale, the Spirit Guardian's +2 luck, once however many towns).
/// Returns how many heroes carried a morale and how many a luck so given.
pub(super) fn check_owner_bonuses(
    rules: &GameRuleset,
    state: &GameState,
) -> Result<[usize; 2], TestCaseError> {
    let part = rules.towns();
    let adventure = state.adventure();
    let mut carried = [0; 2];
    for p in 0..state.players() {
        let player = PlayerId::new(u8::try_from(p).unwrap());
        let (mut morale, mut luck) = (None, None);
        for place in 0..state.towns().len() {
            if adventure.owner(adventure.map().towns()[place]) != Some(player) {
                continue;
            }
            let record = state.towns().get(town_id(place)).unwrap();
            let faction = part.town(record.faction()).unwrap();
            for id in record.built().iter() {
                let Some(building) = faction.building(id) else {
                    continue;
                };
                let source = EffectSource::Building {
                    faction: record.faction(),
                    index: u8::try_from(id.index()).unwrap(),
                };
                let larger = |best: Option<(u8, EffectSource)>, amount: Option<u8>| match amount {
                    Some(amount) if best.is_none_or(|(held, _)| amount > held) => {
                        Some((amount, source))
                    }
                    _ => best,
                };
                morale = larger(morale, building.roles.owner_morale);
                luck = larger(luck, building.roles.owner_luck);
            }
        }
        let amount = |a: u8| i8::try_from(a).unwrap();
        let expected: Vec<BattleEffect> = (morale.map(|(a, source)| BattleEffect::Morale {
            amount: amount(a),
            affects: Affects::Own,
            source,
        }))
        .into_iter()
        .chain(luck.map(|(a, source)| BattleEffect::Luck {
            amount: amount(a),
            affects: Affects::Own,
            source,
        }))
        .collect();
        for (hero, facts) in own_facts(state, rules, player) {
            let given: Vec<BattleEffect> = (facts.morale_luck.iter())
                .filter(|e| {
                    matches!(
                        e,
                        BattleEffect::Morale {
                            source: EffectSource::Building { .. },
                            ..
                        } | BattleEffect::Luck {
                            source: EffectSource::Building { .. },
                            ..
                        }
                    )
                })
                .copied()
                .collect();
            prop_assert_eq!(&given, &expected, "{:?} of {:?}", hero, player);
            carried[0] += usize::from(morale.is_some());
            carried[1] += usize::from(luck.is_some());
        }
    }
    Ok(carried)
}

/// What the cover test's games met (E09 T84): the casts of Town Portal listed (without a target,
/// and the targets queried) and played, by whether they named a town; the Castle Gates listed and
/// played; the Obelisks numbered, the first visits and the repeats; the Grails buried, the listed
/// digs on a buried Grail's tile and the Grails found; the Grail's buildings built; the heroes
/// carrying the Colossus' morale and the Spirit Guardian's luck (summed over the states checked).
#[derive(Debug, Default)]
struct Travelled {
    listed: [usize; 2],
    cast: [usize; 2],
    gates: [usize; 2],
    obelisks: usize,
    firsts: usize,
    repeats: usize,
    buried: usize,
    finds: [usize; 2],
    built: usize,
    carried: [usize; 2],
}

impl Travelled {
    /// Counts what `player`'s options `legal` in `state` offer.
    fn listing(&mut self, state: &GameState, rules: &GameRuleset, legal: &[GameCommand]) {
        let player = acting(state);
        let adventure = state.adventure();
        for command in legal {
            match *command {
                GameCommand::Cast { spell, .. } if is_portal(rules, spell) => self.listed[0] += 1,
                GameCommand::Town(TownCommand::CastleGate { .. }) => self.gates[0] += 1,
                GameCommand::Adventure(AdventureCommand::Dig { hero }) => {
                    let on = adventure.hero(hero).unwrap().pos;
                    self.finds[0] += usize::from(
                        adventure.grail_buried() && adventure.map().grail() == Some(on),
                    );
                }
                _ => {}
            }
        }
        let portal = (rules.adventure().spells().iter()).find(|&&(s, _)| is_portal(rules, s));
        if let Some(&(spell, _)) = portal {
            for hero in adventure.hero_list(player) {
                let actor = Actor::Player(player);
                self.listed[1] += legal_cast_targets(state, rules, actor, (hero, spell)).len();
            }
        }
    }

    /// Counts what the accepted `command` did, from `before` to `after` with its `events`.
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        command: &GameCommand,
        events: &[GameEvent],
    ) {
        match *command {
            GameCommand::Cast { spell, target, .. } if is_portal(rules, spell) => {
                self.cast[usize::from(target.is_some())] += 1;
            }
            GameCommand::Town(TownCommand::CastleGate { .. }) => self.gates[1] += 1,
            _ => {}
        }
        for e in events {
            match *e {
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::ObeliskVisited { first, .. },
                    ..
                }) => {
                    if first {
                        self.firsts += 1;
                    } else {
                        self.repeats += 1;
                    }
                }
                GameEvent::Adventure(AdventureEvent {
                    kind:
                        AdventureEventKind::Dug {
                            found: Some(true), ..
                        },
                    ..
                }) => self.finds[1] += 1,
                GameEvent::TownBuilt { town, building, .. } => {
                    let record = after.towns().get(town).unwrap();
                    let faction = rules.towns().town(record.faction()).unwrap();
                    let grail = faction.building(building).is_some_and(|b| b.roles.grail);
                    self.built += usize::from(grail && before.towns().get(town).is_some());
                }
                _ => {}
            }
        }
    }
}

/// The cover test's plans and steps: [`plan`]'s SoD plans with every part of travel
/// ([`every_travel`]) in place of their towns and of the objects they lay out around the heroes
/// (as the services' cover test: more of the visited towns are laid out), and runs of casts,
/// visits, towns' steps, builds and other steps with ends of turn among them.
fn travel_plans() -> impl Strategy<Value = (Plan, bool, u64, Vec<Step>)> {
    let plan = (plan(), every_travel())
        .prop_filter("a SoD map", |(plan, _)| plan.version == Version::Sod)
        .prop_map(|(mut plan, drawn)| {
            plan.towns.clear();
            plan.blockers.clear();
            plan.garrisons.clear();
            plan.teleporters.clear();
            plan.bonuses.clear();
            plan.banks.clear();
            travelled(plan, drawn)
        });
    let steps = vec(
        prop_oneof![
            4 => any::<u16>().prop_map(Step::Cast),
            4 => any::<u16>().prop_map(Step::Visit),
            3 => any::<u16>().prop_map(Step::Town),
            2 => any::<u16>().prop_map(Step::Build),
            3 => any::<u16>().prop_map(Step::Legal),
            2 => Just(Step::EndTurn),
        ],
        0..200,
    );
    (plan, any::<bool>(), any::<u64>(), steps)
}

/// Whether `command` is one the cover test probes the listing at (a Town Portal, a Castle Gate,
/// a dig).
fn travels(rules: &GameRuleset, command: &GameCommand) -> bool {
    match *command {
        GameCommand::Cast { spell, .. } => is_portal(rules, spell),
        GameCommand::Town(TownCommand::CastleGate { .. }) => true,
        GameCommand::Adventure(AdventureCommand::Dig { .. }) => true,
        _ => false,
    }
}

/// The plans travel and find the Grail (E09 T84; the town epic's design note §156, exit criteria
/// 2 to 8): over a fixed set of cases (proptest's deterministic runner), [`travel_plans`]' games
/// cast Town Portal below Advanced and from it (listed and played, [`check_portal`]), list and
/// play the Castle Gate between the gated Infernos (`check_town_gate`), visit the Obelisks first
/// and again ([`check_obelisks`], the numbering [`check_numbered`]), list and play the dig on the
/// buried Grail's tile (`check_digs`: one `Legal` step of four plays a listed dig), build the
/// Grail's building with the carried Grail (`check_town_builds`) and give its owner's heroes the
/// Colossus' and the Spirit Guardian's +2 ([`check_owner_bonuses`]), with the oracles they meet
/// ([`check_invariants`] at every step, [`check_legal`] at the first, on every fourth and wherever
/// one of them is listed, and after every accepted command [`check_decisions`],
/// [`check_isolation`], [`check_conservation`], [`check_towns`] and the casts' step); one `Town`
/// step of four plays a listed gate. So that the properties' checks see each.
// covers: TWN-TPT-001, TWN-TPT-002, TWN-TPT-003, TWN-CGT-001, TWN-OBL-001, TWN-VEW-007
// covers: TWN-DIG-001, TWN-GRL-001, TWN-GRB-001, TWN-GRB-002
#[test]
fn the_plans_travel_and_find_the_grail() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    // TWN-TPT-003: the points [`check_portal`] reads, the original's 300, 200 at Expert.
    for rules in [&*STRICT, &*FAITHFUL] {
        let points = rules.adventure().params().spells().map(|p| p.portal_points);
        assert_eq!(points, Some([300, 300, 300, 200]));
    }
    let strategy = travel_plans();
    let mut met = Travelled::default();
    for _ in 0..128 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        check_numbered(rules, &state).unwrap();
        met.obelisks += usize::from(state.adventure().map().obelisk_count());
        met.buried += usize::from(state.adventure().grail_buried());
        for (i, step) in steps.iter().enumerate() {
            check_invariants(rules, &state).unwrap();
            let legal = options(&state, rules);
            if i % 4 == 0 || legal.iter().any(|c| travels(rules, c)) {
                let reaches = reaches(&state, rules);
                check_legal(&state, rules, &legal, &reaches).unwrap();
                check_portal_targets(&state, rules, acting(&state)).unwrap();
                met.listing(&state, rules, &legal);
            }
            let listed = |kind: fn(&GameCommand) -> bool| -> Vec<GameCommand> {
                legal.iter().filter(|&c| kind(c)).cloned().collect()
            };
            let digs =
                listed(|c| matches!(c, GameCommand::Adventure(AdventureCommand::Dig { .. })));
            let gates = listed(|c| matches!(c, GameCommand::Town(TownCommand::CastleGate { .. })));
            let (actor, command) = match *step {
                Step::Legal(n) if n % 4 == 3 && !digs.is_empty() => {
                    (actor(&state), digs[usize::from(n / 4) % digs.len()].clone())
                }
                Step::Town(n) if n % 4 == 3 && !gates.is_empty() => (
                    actor(&state),
                    gates[usize::from(n / 4) % gates.len()].clone(),
                ),
                _ => resolve(&state, rules, &legal, step),
            };
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            let player = player_of(&before, actor);
            let after = (&before, &state);
            if result.is_ok() {
                check_decisions(rules, after, player, &events).unwrap();
                check_isolation(&before, &state, player, &events).unwrap();
                check_conservation(rules, after, &command, &events).unwrap();
                check_towns(rules, after, &command, &events).unwrap();
                casts::check_casts_step(rules, after, &command, &events).unwrap();
                check_obelisks(rules, after, &events).unwrap();
                let carried = check_owner_bonuses(rules, &state).unwrap();
                met.carried[0] += carried[0];
                met.carried[1] += carried[1];
                met.count(rules, after, &command, &events);
            } else {
                assert_eq!(state, before);
            }
        }
    }
    let m = &met;
    eprintln!("{m:?}");
    assert!(m.listed.iter().all(|&n| n > 0), "{m:?}");
    assert!(m.cast.iter().all(|&n| n > 0), "{m:?}");
    assert!(m.gates.iter().all(|&n| n > 0), "{m:?}");
    assert!(m.obelisks > 0 && m.firsts > 0 && m.repeats > 0, "{m:?}");
    assert!(m.buried > 0 && m.finds.iter().all(|&n| n > 0), "{m:?}");
    assert!(m.built > 0 && m.carried.iter().all(|&n| n > 0), "{m:?}");
}
