//! What the map shows held against what its seat was told, and that against the engine (E24, the
//! soak).

use h3_protocol::wire::game::{GameObservation, Pictures, Pos};

use crate::paint::running::Facts;
use crate::window::watch::At;

/// `view` without what is not the fold's: the map's pictures are the session's alone (E24 M8 T2b3a), a
/// Cartographer's type is left as it was (`SRV-STUB-11`); what a visit taught (E24 L5) is held in the
/// order it was told, not the map's: put in the map's.
pub(crate) fn comparable(view: &GameObservation) -> GameObservation {
    let mut view = view.clone();
    let map = &mut view.adventure;
    map.pictures = Pictures::default();
    let at = |p: Pos| (p.level, p.y, p.x);
    let own = map.heroes.iter_mut().filter_map(|h| h.own.as_mut());
    let own = own.chain(map.garrison_heroes.iter_mut().map(|h| &mut h.own));
    for hero in own {
        hero.marks.sort_by_key(|m| (m.object_type, at(m.anchor)));
    }
    map.known.sort_by_key(|k| (k.object_type, at(k.anchor)));
    map.bought.clear();
    view
}

/// The lines of `ours` and `theirs` as they are written out that differ, the first few.
fn lines(what: &str, ours: &impl std::fmt::Debug, theirs: &impl std::fmt::Debug) -> Option<String> {
    let (ours, theirs) = (format!("{ours:#?}"), format!("{theirs:#?}"));
    let (ours, theirs): (Vec<&str>, Vec<&str>) = (ours.lines().collect(), theirs.lines().collect());
    let same = |(a, b): &(&&str, &&str)| a == b;
    let head = ours.iter().zip(&theirs).take_while(same).count();
    let tail = ours[head..].iter().rev().zip(theirs[head..].iter().rev());
    let tail = tail.take_while(same).count();
    let part = |all: &[&str]| {
        let part = &all[head..all.len() - tail];
        let shown: Vec<&str> = part.iter().take(12).map(|l| l.trim()).collect();
        format!("{} ({} lines)", shown.join(" "), part.len())
    };
    if ours.len() == theirs.len() && head == ours.len() {
        return None;
    }
    // Where: the fields' names above it, from the nearest out.
    let mut depth = usize::MAX;
    let mut within = Vec::new();
    for line in ours[..head].iter().rev() {
        let indent = line.len() - line.trim_start().len();
        if indent < depth {
            depth = indent;
            within.push(line.trim());
        }
    }
    within.reverse();
    let within = within.join(" ");
    Some(format!(
        "{what}: in {within} {}; told {}",
        part(&ours),
        part(&theirs)
    ))
}

/// What is amiss at rest: a line each.
///
/// # Errors
/// What does not read or draw.
pub(super) fn amiss(at: &mut At<'_, '_, '_>) -> Result<Vec<String>, String> {
    let mut amiss = Vec::new();
    let Some(session) = at.session.as_deref() else {
        return Ok(amiss);
    };
    let (view, engine) = (session.view().ok_or("no view")?, session.truth());
    if let Some(engine) = engine {
        let (ours, theirs) = (comparable(&view), comparable(&engine));
        if ours != theirs {
            amiss.extend(lines("the seat's view is not the engine's", &ours, &theirs));
        }
    }
    let (record, live) = session.record()?;
    // The last messages told, for a finding on a hero's place.
    let last = |m: &h3_protocol::wire::ServerMessage| {
        let line = format!("{m:?}");
        line.chars().take(600).collect::<String>()
    };
    let from = record.messages.len().saturating_sub(12);
    let last: Vec<String> = record.messages[from..].iter().map(last).collect();
    let header = h3_map_view::engine::GameRecord {
        header: record.header.clone(),
        messages: Vec::new(),
    };
    if at.painter.kept_told().is_none() {
        at.painter.keep_told((record, session.rules(), live))?;
    }
    let told = at.painter.kept_told().ok_or("no told objects")?.clone();
    let seen = (&view, &told);
    let (facts, kingdom) = Facts::afresh(at.assets, seen, session.rules(), &header)?;
    let map = at.replay.map();
    let running = Facts::running(at.painter, map)?;
    amiss.extend(running.differences(&facts).0);
    // The panels: what the timeline keeps of the kingdom.
    let drawn = &map.drawn().kingdom;
    let panel = |k: &h3_map_view::live::Kingdom| (k.towns.clone(), k.quests, k.resources, k.date);
    if panel(drawn) != panel(&kingdom) {
        amiss.extend(lines("the panels", &panel(drawn), &panel(&kingdom)));
    }
    let heroes = |k: &h3_map_view::live::Kingdom| {
        let hero = |h: &h3_map_view::live::KingdomHero| (h.portrait, h.movable, h.points, h.mana);
        k.heroes.iter().map(hero).collect::<Vec<_>>()
    };
    if heroes(drawn) != heroes(&kingdom) {
        amiss.push(format!(
            "the hero list (portrait, moves, points, mana): {:?}, told {:?}",
            heroes(drawn),
            heroes(&kingdom)
        ));
    }
    // (Next Hero is not held against the heroes: the original sets it at a walk's end and a turn's start
    // alone, 0x4081C4 and 0x4CCAE0, so it stays lit where the last hero is lost or dismissed.)
    // Each own hero's tile and facing.
    let shown = at.replay.heroes();
    for hero in view.adventure.heroes.iter().filter(|h| h.own.is_some()) {
        let index = at.ids.iter().find(|(id, _)| *id == hero.id).map(|i| i.1);
        let Some(ours) = index.and_then(|i| shown.get(i)) else {
            amiss.push(format!("own hero {} is not the map's", hero.id));
            continue;
        };
        let at = (u16::from(ours.at.x), u16::from(ours.at.y), ours.at.z);
        let told = (hero.pos.x, hero.pos.y, hero.pos.level);
        if (at, ours.facing.number()) != (told, u32::from(hero.facing)) {
            let drawn = map.drawn();
            amiss.push(format!(
                "own hero {}: at {at:?} facing {}, told {told:?} facing {} (the map's {index:?}, \
                 selected {:?}, the view's hero {:?})\n      > {}",
                hero.id,
                ours.facing.number(),
                hero.facing,
                drawn.selected,
                drawn.hero,
                last.join("\n      > ")
            ));
        }
    }
    Ok(amiss)
}
