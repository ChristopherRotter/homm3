//! The walk's Dimension Door (`ai_walk_dimension_door` 0x430AB0, read whole at T2j; survey §1.10;
//! CPU-WLK-005).

use h3_adventure::search::marks::{BOAT, DOOR, FROM_PLACE, PLACE};
use h3_adventure::{AdventureSpell, HeroOnMap, Pos};
use h3_heroes::SchoolRaise;

use super::super::objects;
use super::super::plan::{class_number, entrance, raise_at, spell_of};
use super::{Ctx, Next, Phase, Walk};
use crate::{Actor, GameCommand, legal_cast_targets};

/// What the mana must hold beyond the Door's cost (0x430B2B: 20).
const MANA_MARGIN: i32 = 20;

/// The casts the threshold counts at most (0x430C33: 6).
const MOST_CASTS: i32 = 6;

/// The share of the day's points in percent a Door must save by the casts it can pay for, 1 to 6
/// (`ai_door_thresholds` 0x660500, read through 0x6604FC with the casts as index at 0x430C3D).
const THRESHOLDS: [i32; 6] = [1000, 150, 100, 75, 50, 25];

/// The threshold toward a Magic Well or a Magic Spring with more than one cast (0x430C68: 200).
const TOWARD_MANA: i32 = 200;

/// What the saving counts beyond a node's cost (0x430CE4, 0x430CFC: 200).
const SAVING_MARGIN: i32 = 200;

/// The columns and rows a Door's target lies within (0x430D8D, 0x430DB8: 9 and 8).
const REACH: (i32, i32) = (9, 8);

/// The classes of a Magic Well and a Magic Spring (0x430C21, 0x430C26: 49, 48).
const MANA_CLASSES: [u8; 2] = [49, 48];

/// The Door at the walk's node (`ai_walk_dimension_door` 0x430AB0; CPU-WLK-005), the hero at the
/// node before (or its start): only at a node whose source is a place ([`FROM_PLACE`]), with the
/// spell available (+0x438), off Cursed Ground (`hero_special_ground` 21: the engine's tile without
/// its native price), its cost there plus 20 within the spell points (a signed word). With the
/// day's casts at the mastery's count (+0x10D against the spell's effect column): at a node
/// marked [`DOOR`] (a leg: the path needs the jump) the walk's end, the points 0 at the path's
/// first node; else on. Else the target ([`target`]); none: on. The engine's cast (its legal
/// targets, `crate::legal_cast_targets`) moves the hero and ends the walk; a target it refuses
/// is walked on to. The original relocates the hero for no movement points and asks for none
/// (`hero_relocate` 0x41D930, the mana spent, +0x10D raised), out of an anti-magic garrison
/// too: with AI-QUIRK-1's flag the engine's cast for a computer's seat (ADV-SPL-007,
/// `ADV-QUIRK-92`; E12 T38, `AI-STUB-25` until then), else the human's, 300 points (200 at
/// Expert). The fair variant ([`Ctx::original`]) casts it only where a human's cast would be taken,
/// with points left and out of no anti-magic garrison, and pays for it as a human (AI-Q101): where
/// the engine takes no points, the price goes onto the overlay (CPU-WLK-011), at most the points
/// left, as a human's cast takes them at least to 0.
// rule: CPU-WLK-005
pub(super) fn door(ctx: &mut Ctx<'_>, walk: &mut Walk, hero: &HeroOnMap) -> Next {
    let (state, rules) = (ctx.state, ctx.rules);
    let (core, i) = (rules.core(), walk.next);
    let node = walk.path[i];
    let spell = spell_of(rules, AdventureSpell::DimensionDoor);
    let details = state.hero(hero.id);
    let cursed = state
        .adventure()
        .map()
        .tile(hero.pos)
        .is_some_and(|tile| tile.no_native);
    let available = spell.zip(details).filter(|&(spell, details)| {
        h3_heroes::available_spells(details, core).is_ok_and(|spells| spells.contains(&spell))
    });
    let Some((spell, details)) = available.filter(|_| node.marks & FROM_PLACE != 0 && !cursed)
    else {
        return Next::On;
    };
    let raise = raise_at(state, rules, hero.pos);
    let cost = h3_heroes::map_spell_cost(details, core, spell, raise).map_or(i32::MAX, i32::from);
    let mana = i32::from(i16::from_ne_bytes(details.mana.to_ne_bytes()));
    if cost.saturating_add(MANA_MARGIN) > mana {
        return Next::On;
    }
    let mastery = mastery(details, core, spell, raise);
    let allowed = core
        .spell(spell)
        .and_then(|s| s.effect.get(usize::from(mastery)).copied())
        .map_or(0, u32::from);
    if u32::from(state.adventure().day_spells(hero.id).doors) >= allowed {
        if node.marks & DOOR == 0 {
            return Next::On;
        }
        if i == 0 {
            ctx.zero(hero.id);
        }
        return Next::End;
    }
    let casts = (mana - MANA_MARGIN).checked_div(cost).unwrap_or(MOST_CASTS);
    let casts = casts.clamp(1, MOST_CASTS);
    let share = THRESHOLDS[usize::try_from(casts - 1).unwrap_or(0)];
    let most = i32::from_ne_bytes(hero.max_movement.to_ne_bytes());
    let mut threshold = share.wrapping_mul(most) / 100;
    let toward = walk
        .destination
        .pos
        .is_some_and(|pos| MANA_CLASSES.contains(&class_number(state, rules, pos)));
    if toward && casts > 1 {
        threshold = TOWARD_MANA;
    }
    let Some(at) = target(ctx, walk, hero, (threshold, toward)) else {
        return Next::On;
    };
    let pos = walk.path[at].pos;
    let targets = legal_cast_targets(state, rules, Actor::Player(ctx.player), (hero.id, spell));
    let adventure = state.adventure();
    let garrison = || adventure.anti_magic(rules.adventure(), hero.pos);
    let points = ctx.turn.points(hero);
    if !targets.contains(&pos) || (!ctx.original() && (points == 0 || garrison())) {
        return Next::On;
    }
    if !ctx.original() && adventure.computer_door(core, ctx.player) {
        let params = rules.adventure().params().spells();
        let price = params.map_or(0, |p| p.door_points[usize::from(mastery.min(3))]);
        ctx.turn.spend(hero.id, price.min(points));
    }
    walk.phase = Phase::Over;
    Next::Command(GameCommand::Cast {
        hero: hero.id,
        spell,
        target: Some(pos),
    })
}

/// The mastery of `spell` on the hero's ground (`hero_spell_mastery` 0x4E5080 with the tile's
/// spell field).
pub(super) fn mastery(
    details: &h3_heroes::HeroDetails,
    core: &h3_content::Ruleset,
    spell: h3_content::SpellId,
    raise: SchoolRaise,
) -> u8 {
    h3_heroes::spell_masteries_on(details, core, raise)
        .unwrap_or_default()
        .into_iter()
        .find(|&(s, _)| s == spell)
        .map_or(0, |(_, level)| level)
}

/// The Door's target (0x430C6F..0x430F34), the hero afloat or not, its threshold and whether it
/// walks toward a Magic Well or Spring: from the hero's tile and the node before (the start: a
/// cost of 0), over the nodes from the walk's node on, the farthest place within 9 columns and 8
/// rows on its level, no entrance, in the hero's boat state, whose saving (its cost less the cost
/// before plus 200) reaches the threshold, or any once a node marked [`DOOR`] was passed (the
/// path needs the jump), or, toward the mana, the node before the path's last with a saving
/// above 0; none: no Door. Then from each place between it and the node after the one the scan
/// started at (a node no place or a leg ends the check: the Door is cast), on the hero's level and
/// boat state, the scan again: a saving from there above the best (the saving of the last place
/// that passed the tile tests) means the Door is better cast later, none now (0x430EB3).
fn target(
    ctx: &Ctx<'_>,
    walk: &Walk,
    hero: &HeroOnMap,
    (threshold, toward): (i32, bool),
) -> Option<usize> {
    let (state, rules) = (ctx.state, ctx.rules);
    let afloat = hero.boat.is_some();
    let path = &walk.path;
    let (first, len) = (walk.next, path.len());
    let afloat_of = |marks: u32| marks & BOAT != 0;
    let mut from: Pos = hero.pos;
    let mut start: Option<usize> = first.checked_sub(1);
    let mut best: Option<(usize, i32)> = None;
    loop {
        let base = start.map_or(SAVING_MARGIN, |k| i32::from(path[k].cost) + SAVING_MARGIN);
        let scan = start.map_or(0, |k| k + 1);
        let (mut jump, mut saving, mut candidate) = (false, 0_i32, None);
        for (j, node) in path.iter().enumerate().skip(scan) {
            jump |= node.marks & DOOR != 0;
            let dx = (i32::from(node.pos.x) - i32::from(from.x)).abs();
            let dy = (i32::from(node.pos.y) - i32::from(from.y)).abs();
            let fits = node.marks & PLACE != 0
                && dx <= REACH.0
                && dy <= REACH.1
                && node.pos.level == from.level
                && !entrance(objects::at(state, rules, node.pos).as_ref())
                && afloat_of(node.marks) == afloat;
            if !fits {
                continue;
            }
            saving = i32::from(node.cost) - base;
            if toward && saving > 0 && j + 2 == len {
                jump = true;
                candidate = Some(j);
            } else if jump || saving >= threshold {
                candidate = Some(j);
            }
        }
        let (at, best_saving) = match best {
            None => (candidate?, saving),
            Some((at, best_saving)) if saving <= best_saving => (at, best_saving),
            Some(_) => return None,
        };
        best = Some((at, best_saving));
        let between = (scan..at).find(|&c| {
            let marks = path[c].marks;
            marks & PLACE == 0
                || marks & DOOR != 0
                || (path[c].pos.level == from.level && afloat_of(marks) == afloat)
        });
        match between {
            Some(c) if path[c].marks & PLACE != 0 && path[c].marks & DOOR == 0 => {
                from = path[c].pos;
                start = Some(c);
            }
            _ => return Some(at),
        }
    }
}
