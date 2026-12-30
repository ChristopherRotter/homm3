//! The whole game's events on the wire, projected for their viewer (E16 M5 T3b): [`events`]
//! keeps what `h3_game::project` shows the viewer and maps it, every variant matched without a
//! wildcard and every field named (ADR-0018 point 5 as amended). A projected event is the
//! viewer's alone, so its sets of viewers are not sent (`seen_by: _`). The map's texts an event
//! shows (a sign's, an event's, a timed or town event's message, v126) are none here: the session
//! tells them (`session::game::texts`, E24 M8 T3b).

use alloc::vec::Vec;

use h3_adventure::{
    AdventureEvent as EngineAdventure, AdventureEventKind, KnownPart as EnginePart,
    NothingWhy as Why, QuestRefusal as Refusal, QuestText as Quest, ShipyardBlock as Block,
};
use h3_content::Formation as EngineFormation;
use h3_game::{GameEvent as EngineEvent, HeroChange as EngineChange, Viewer};
use h3_heroes::OfferLevels as EngineLevels;
use h3_kernel::handle::Handle;

use super::command::{artifact_place, slot};
use super::town_buildings;
use super::world::world_spell;
use super::{
    amount, army_stack, artifact, defeat_reason, end_town, fort_level, game_result, garrison_stack,
    guild_part, hire_seen, hire_target, hired_part, market_seen, meeting_part, month_kind, pos,
    primary_skill, quick_facts, score_wire, tavern_head, tavern_part, university_seen, visit_bonus,
    week_kind,
};
use crate::map::{from_engine, outcome};
use crate::wire::game::{
    AdventureEvent, CastFailure, DaySpells, Formation, GameEvent, HeroChange, KnownPart,
    NothingWhy, OfferLevels, QuestRefusal, QuestText, ShipyardBlock, StepEnd, VisitRest, WorldView,
};

/// The events `viewer` may see, in order, on the wire (`h3_game::project`); the others are
/// dropped.
pub fn events(events: &[EngineEvent], viewer: Viewer) -> Vec<GameEvent> {
    events
        .iter()
        .filter_map(|e| h3_game::project(e, viewer))
        .map(|e| event(&e))
        .collect()
}

/// `events` with what the game's end tells the viewer alone told with it: its score (GAM-SCO-001,
/// -002; E10 T10c, v100) and the town whose capture or loss it is, where its box names it (E24 M8
/// T10, v163). The engine's `GameOver` is public and carries neither, each the viewer's own
/// (`h3_game::GameState::score`, `end_town`), so the session adds them to the viewer's projection.
pub fn ended(
    mut events: Vec<GameEvent>,
    (score, town): (Option<h3_game::Score>, Option<h3_game::EndTown>),
) -> Vec<GameEvent> {
    for event in &mut events {
        if let GameEvent::GameOver {
            score: told,
            town: named,
            ..
        } = event
        {
            *told = score.map(score_wire);
            *named = town.as_ref().map(end_town);
        }
    }
    events
}

/// A projected event on the wire.
fn event(e: &EngineEvent) -> GameEvent {
    match *e {
        EngineEvent::TurnEnded { player } => GameEvent::TurnEnded {
            player: player.raw(),
        },
        EngineEvent::DayStarted { day } => GameEvent::DayStarted { day },
        EngineEvent::WeekStarted { week, kind, name } => GameEvent::WeekStarted {
            week,
            kind: week_kind(kind),
            name,
        },
        EngineEvent::MonthStarted { month, kind, name } => GameEvent::MonthStarted {
            month,
            kind: month_kind(kind),
            name,
        },
        EngineEvent::TurnStarted { player } => GameEvent::TurnStarted {
            player: player.raw(),
        },
        EngineEvent::TimedEventFired { player, event } => GameEvent::TimedEventFired {
            player: player.raw(),
            event,
            text: None,
        },
        EngineEvent::Adventure(EngineAdventure {
            kind,
            // The viewer alone in a projection.
            seen_by: _,
        }) => GameEvent::Adventure {
            event: adventure(kind),
        },
        EngineEvent::ResourceGained {
            player,
            resource,
            amount,
        } => GameEvent::ResourceGained {
            player: player.raw(),
            resource: resource.raw(),
            amount,
        },
        EngineEvent::TradeOpened { player, trade } => GameEvent::TradeOpened {
            player: player.raw(),
            trade: super::trade_view(trade),
        },
        EngineEvent::TradePassed { player, visited } => GameEvent::TradePassed {
            player: player.raw(),
            visited,
        },
        EngineEvent::TradeClosed { player } => GameEvent::TradeClosed {
            player: player.raw(),
        },
        EngineEvent::ResourceSent {
            player,
            from,
            resource,
            amount,
        } => GameEvent::ResourceSent {
            player: player.raw(),
            from: from.raw(),
            resource: resource.raw(),
            amount,
        },
        EngineEvent::ResourceAsked {
            player,
            from,
            resource,
        } => GameEvent::ResourceAsked {
            player: player.raw(),
            from: from.raw(),
            resource: resource.raw(),
        },
        EngineEvent::OfferOpened {
            player,
            hero,
            object_type,
            anchor,
        } => GameEvent::OfferOpened {
            player: player.raw(),
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        EngineEvent::OfferRefused {
            player,
            hero,
            object_type,
            anchor,
        } => GameEvent::OfferRefused {
            player: player.raw(),
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        EngineEvent::OfferAnswered {
            player,
            object_type,
            anchor,
            accepted,
        } => GameEvent::OfferAnswered {
            player: player.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
            accepted,
        },
        EngineEvent::BattleStarted {
            heroes,
            tile,
            hidden,
            seen_by: _,
        } => GameEvent::BattleStarted {
            heroes: heroes.map(|h| h.map(|h| h.raw())),
            tile: pos(tile),
            hidden,
        },
        // E24 M8 T6c (v148).
        EngineEvent::QuickCombatSet { player, on } => GameEvent::QuickCombatSet {
            player: player.raw(),
            on,
        },
        EngineEvent::Battle { event, seen_by: _ } => GameEvent::Battle {
            event: from_engine::event(&event.kind),
        },
        EngineEvent::BattleEnded {
            heroes,
            result,
            seen_by: _,
        } => GameEvent::BattleEnded {
            heroes: heroes.map(|h| h.map(|h| h.raw())),
            result: outcome(result),
        },
        EngineEvent::HeroChanged {
            player,
            hero,
            change,
        } => GameEvent::HeroChanged {
            player: player.raw(),
            hero: hero.raw(),
            change: hero_change(change),
        },
        EngineEvent::CreaturesRaised {
            player,
            hero,
            creature,
            count,
        } => GameEvent::CreaturesRaised {
            player: player.raw(),
            hero: hero.raw(),
            creature: creature.raw(),
            count,
        },
        EngineEvent::VisitResumed { player, hero, rest } => GameEvent::VisitResumed {
            player: player.raw(),
            hero: hero.raw(),
            rest: match rest {
                h3_game::VisitRest::Object => VisitRest::Object,
                h3_game::VisitRest::Won => VisitRest::Won,
                h3_game::VisitRest::Event => VisitRest::Event,
                h3_game::VisitRest::Jump => VisitRest::Jump,
            },
        },
        EngineEvent::LevelUpOpened {
            player,
            hero,
            level,
            primary,
            offers,
            levels,
        } => GameEvent::LevelUpOpened {
            player: player.raw(),
            hero: hero.raw(),
            level,
            primary: primary_skill(primary),
            offers: offers.map(Handle::raw),
            levels,
        },
        EngineEvent::LevelGained {
            player,
            hero,
            level,
            primary,
            skill,
        } => GameEvent::LevelGained {
            player: player.raw(),
            hero: hero.raw(),
            level,
            primary: primary_skill(primary),
            skill: skill.map(Handle::raw),
        },
        EngineEvent::ResourceLost {
            player,
            resource,
            amount,
        } => GameEvent::ResourceLost {
            player: player.raw(),
            resource: resource.raw(),
            amount,
        },
        EngineEvent::ResourcePaid {
            player,
            resource,
            amount,
        } => GameEvent::ResourcePaid {
            player: player.raw(),
            resource: resource.raw(),
            amount,
        },
        EngineEvent::StackChanged { player, at, stack } => GameEvent::StackChanged {
            player: player.raw(),
            at: slot(at),
            stack: stack.map(army_stack),
        },
        // E12 T32 (v146).
        EngineEvent::HeroGlanced {
            player,
            hero,
            level,
            facts,
            slots,
        } => GameEvent::HeroGlanced {
            player: player.raw(),
            hero: hero.raw(),
            level,
            facts: facts.map(quick_facts),
            slots,
        },
        EngineEvent::HeroStackGlanced {
            player,
            hero,
            stack,
            slot,
        } => GameEvent::HeroStackGlanced {
            player: player.raw(),
            hero: hero.raw(),
            stack: garrison_stack(stack),
            slot,
        },
        EngineEvent::FormationSet {
            player,
            hero,
            formation,
        } => GameEvent::FormationSet {
            player: player.raw(),
            hero: hero.raw(),
            formation: match formation {
                EngineFormation::Loose => Formation::Loose,
                EngineFormation::Tight => Formation::Tight,
            },
        },
        EngineEvent::TacticsSet { player, hero, on } => GameEvent::TacticsSet {
            player: player.raw(),
            hero: hero.raw(),
            on,
        },
        EngineEvent::MeetingOpened { player, heroes } => GameEvent::MeetingOpened {
            player: player.raw(),
            heroes: heroes.map(h3_contracts::HeroId::raw),
        },
        // E24 M6 T9 (v166).
        EngineEvent::MeetingTaught {
            player,
            hero,
            spell,
        } => GameEvent::MeetingTaught {
            player: player.raw(),
            hero: hero.raw(),
            spell: spell.raw(),
        },
        // E10 T3b1 (v89).
        EngineEvent::MeetingPartSeen { player, hero, part } => GameEvent::MeetingPartSeen {
            player: player.raw(),
            hero: hero.raw(),
            part: meeting_part(part),
        },
        EngineEvent::ArmyDialogOpened {
            player,
            hero,
            stack,
        } => GameEvent::ArmyDialogOpened {
            player: player.raw(),
            hero: hero.raw(),
            stack: army_stack(stack),
        },
        EngineEvent::LeaveGuardsOpened {
            player,
            hero,
            object_type,
            anchor,
        } => GameEvent::LeaveGuardsOpened {
            player: player.raw(),
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        EngineEvent::ExchangeOpened {
            player,
            hero,
            object_type,
            anchor,
            removable,
        } => GameEvent::ExchangeOpened {
            player: player.raw(),
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
            removable,
        },
        EngineEvent::ChoiceOpened {
            player,
            hero,
            object_type,
            anchor,
        } => GameEvent::ChoiceOpened {
            player: player.raw(),
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        EngineEvent::UniversityOpened {
            player,
            hero,
            place,
        } => GameEvent::UniversityOpened {
            player: player.raw(),
            hero: hero.raw(),
            place: university_seen(place),
        },
        EngineEvent::HireOpened {
            player,
            target,
            source,
        } => GameEvent::HireOpened {
            player: player.raw(),
            target: hire_target(target),
            source: hire_seen(source),
        },
        EngineEvent::TavernOpened {
            player,
            hero,
            object_type,
            anchor,
        } => GameEvent::TavernOpened {
            player: player.raw(),
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        EngineEvent::MarketOpened {
            player,
            hero,
            place,
        } => GameEvent::MarketOpened {
            player: player.raw(),
            hero: hero.map(h3_contracts::HeroId::raw),
            place: market_seen(place),
        },
        EngineEvent::AltarOpened {
            player,
            hero,
            object_type,
            anchor,
        } => GameEvent::AltarOpened {
            player: player.raw(),
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        EngineEvent::HillFortOpened {
            player,
            hero,
            object_type,
            anchor,
        } => GameEvent::HillFortOpened {
            player: player.raw(),
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        // F5 (v112).
        EngineEvent::WalkOpened { player, hero } => GameEvent::WalkOpened {
            player: player.raw(),
            hero: hero.raw(),
        },
        EngineEvent::DecisionClosed { player } => GameEvent::DecisionClosed {
            player: player.raw(),
        },
        EngineEvent::GroupLost {
            player,
            hero,
            stack,
        } => GameEvent::GroupLost {
            player: player.raw(),
            hero: hero.raw(),
            stack: army_stack(stack),
        },
        EngineEvent::TownChanged {
            player,
            town,
            owner,
            fort,
            capitol,
            built_today,
            level,
            slots,
            hall,
            garrison_hero,
            buildings,
        } => GameEvent::TownChanged {
            player: player.raw(),
            town: town.raw(),
            owner: owner.map(h3_contracts::PlayerId::raw),
            fort: fort_level(fort),
            capitol,
            built_today,
            level,
            slots,
            hall,
            garrison_hero,
            buildings: buildings.map(town_buildings),
        },
        EngineEvent::TownStackSeen {
            player,
            town,
            stack,
            slot,
        } => GameEvent::TownStackSeen {
            player: player.raw(),
            town: town.raw(),
            stack: garrison_stack(stack),
            slot,
        },
        EngineEvent::TownIncomeSeen {
            player,
            town,
            resource,
            amount,
        } => GameEvent::TownIncomeSeen {
            player: player.raw(),
            town: town.raw(),
            resource: resource.raw(),
            amount,
        },
        EngineEvent::TavernOffered { player, slot, hero } => GameEvent::TavernOffered {
            player: player.raw(),
            slot,
            hero: hero.map(tavern_head),
        },
        EngineEvent::TavernPartSeen { player, slot, part } => GameEvent::TavernPartSeen {
            player: player.raw(),
            slot,
            part: tavern_part(part),
        },
        // E09 T38a1 (v71).
        EngineEvent::HeroHired {
            player,
            hero,
            hero_type,
            slot,
            pos: tile,
            seen_by: _,
        } => GameEvent::HeroHired {
            player: player.raw(),
            hero: hero.raw(),
            hero_type: hero_type.raw(),
            slot,
            pos: pos(tile),
        },
        EngineEvent::HiredPartSeen { player, hero, part } => GameEvent::HiredPartSeen {
            player: player.raw(),
            hero: hero.raw(),
            part: hired_part(part),
        },
        // E08 T141a (v81).
        EngineEvent::PrisonerFreed {
            player,
            hero,
            hero_type,
            pos: tile,
            seen_by: _,
            view,
        } => GameEvent::PrisonerFreed {
            player: player.raw(),
            hero: hero.raw(),
            hero_type: hero_type.raw(),
            pos: pos(tile),
            view: view.map(tavern_head),
        },
        EngineEvent::PrisonerPartSeen { player, hero, part } => GameEvent::PrisonerPartSeen {
            player: player.raw(),
            hero: hero.raw(),
            part: tavern_part(part),
        },
        EngineEvent::PrisonFull { player, hero } => GameEvent::PrisonFull {
            player: player.raw(),
            hero: hero.raw(),
        },
        EngineEvent::PrisonEmptied { player, hero } => GameEvent::PrisonEmptied {
            player: player.raw(),
            hero: hero.raw(),
        },
        // E08 T142a (v82).
        EngineEvent::SpellCast {
            player,
            hero,
            spell,
            mastery,
            cost,
        } => GameEvent::SpellCast {
            player: player.raw(),
            hero: hero.raw(),
            spell: spell.raw(),
            mastery,
            cost,
        },
        // E08 T143a (v83).
        EngineEvent::CastFailed {
            player,
            hero,
            spell,
            reason,
        } => GameEvent::CastFailed {
            player: player.raw(),
            hero: hero.raw(),
            spell: spell.raw(),
            reason: match reason {
                h3_adventure::CastFailure::Chance => CastFailure::Chance,
                h3_adventure::CastFailure::NoBoat => CastFailure::NoBoat,
                h3_adventure::CastFailure::Target => CastFailure::Target,
            },
        },
        // E09 T39b2 (v74).
        EngineEvent::ThievesGuildSeen { player, level } => GameEvent::ThievesGuildSeen {
            player: player.raw(),
            level,
        },
        EngineEvent::GuildPartSeen { player, part } => GameEvent::GuildPartSeen {
            player: player.raw(),
            part: guild_part(part),
        },
        EngineEvent::GarrisonChanged {
            player,
            object_type,
            anchor,
            owner,
            level,
            slots,
            removable,
        } => GameEvent::GarrisonChanged {
            player: player.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
            owner: owner.map(h3_contracts::PlayerId::raw),
            level,
            slots,
            removable,
        },
        EngineEvent::GarrisonStackSeen {
            player,
            object_type,
            anchor,
            stack,
            slot,
        } => GameEvent::GarrisonStackSeen {
            player: player.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
            stack: garrison_stack(stack),
            slot,
        },
        EngineEvent::TownBuilt {
            player,
            town,
            building,
            event,
        } => GameEvent::TownBuilt {
            player: player.raw(),
            town: town.raw(),
            building: building.raw(),
            event,
        },
        EngineEvent::TownEventFired {
            player,
            town,
            event,
        } => GameEvent::TownEventFired {
            player: player.raw(),
            town: town.raw(),
            event,
            text: None,
        },
        // E24 M7 R6 (v158).
        EngineEvent::TownCreaturesAdded {
            player,
            town,
            event,
            creature,
            count,
        } => GameEvent::TownCreaturesAdded {
            player: player.raw(),
            town: town.raw(),
            event,
            creature: creature.raw(),
            count,
        },
        // E10 T4 (v92).
        EngineEvent::LastTownLost { player } => GameEvent::LastTownLost {
            player: player.raw(),
        },
        EngineEvent::DaysLeft { player, days } => GameEvent::DaysLeft {
            player: player.raw(),
            days,
        },
        EngineEvent::PlayerDefeated { player, why } => GameEvent::PlayerDefeated {
            player: player.raw(),
            why: defeat_reason(why),
        },
        // E10 T10c (v100): the viewer's score is the session's to add ([`scored`]).
        EngineEvent::GameOver { result } => GameEvent::GameOver {
            result: game_result(result),
            score: None,
            town: None,
        },
        // E10 T6a (v94).
        EngineEvent::PlayerHandedOver { player } => GameEvent::PlayerHandedOver {
            player: player.raw(),
        },
        // E12 T9b (v124).
        EngineEvent::PlayerTakenOver { player } => GameEvent::PlayerTakenOver {
            player: player.raw(),
        },
    }
}

/// A projected adventure event on the wire: a step's and a jump's ends are already `None` where
/// the viewer does not see them, their viewer sets the viewer alone.
fn adventure(kind: AdventureEventKind) -> AdventureEvent {
    use AdventureEventKind as K;
    match kind {
        K::HeroStepped {
            hero,
            from,
            to,
            seen_from,
            seen_to,
            points,
            owner: _,
        } => AdventureEvent::HeroStepped {
            hero: hero.raw(),
            from: from.map(pos),
            to: to.map(pos),
            points,
            // One end at least is seen, or the viewer is not told the step.
            unseen: if seen_to.is_empty() {
                Some(StepEnd::To)
            } else {
                (from.is_some() && seen_from.is_empty()).then_some(StepEnd::From)
            },
        },
        K::ObjectRemoved {
            object_type,
            anchor,
        } => AdventureEvent::ObjectRemoved {
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        K::TilesRevealed { object_type, count } => AdventureEvent::TilesRevealed {
            object_type: object_type.raw(),
            count,
        },
        K::TilesHidden { count } => AdventureEvent::TilesHidden { count },
        K::KeyGained { key } => AdventureEvent::KeyGained { key },
        K::HeroRemoved { hero, pos: p } => AdventureEvent::HeroRemoved {
            hero: hero.raw(),
            pos: pos(p),
        },
        // A viewer below TWN-VEW-003's level 3 is told the move otherwise (E09 T31,
        // `h3_adventure::AdventureEvent::project`): `named` is the viewer alone.
        K::GarrisonEntered {
            hero,
            town,
            pos: p,
            named: _,
        } => AdventureEvent::GarrisonEntered {
            hero: hero.raw(),
            town: town.raw(),
            pos: pos(p),
        },
        K::GarrisonLeft {
            hero,
            town,
            pos: p,
            named: _,
        } => AdventureEvent::GarrisonLeft {
            hero: hero.raw(),
            town: town.raw(),
            pos: pos(p),
        },
        K::CreaturesJoined {
            hero,
            creature,
            count,
        } => AdventureEvent::CreaturesJoined {
            hero: hero.raw(),
            creature: creature.raw(),
            count,
        },
        K::EventFired { hero, tile } => AdventureEvent::EventFired {
            hero: hero.raw(),
            tile: pos(tile),
            text: None,
        },
        K::MonsterChanged {
            object_type,
            anchor,
            count_word,
        } => AdventureEvent::MonsterChanged {
            object_type: object_type.raw(),
            anchor: pos(anchor),
            count_word,
        },
        K::Boarded { hero, boat, at } => AdventureEvent::Boarded {
            hero: hero.raw(),
            boat,
            at: pos(at),
        },
        K::Landed {
            hero,
            boat,
            at,
            facing,
        } => AdventureEvent::Landed {
            hero: hero.raw(),
            boat,
            at: pos(at),
            facing,
        },
        K::MessageRead {
            hero,
            object_type,
            anchor,
        } => AdventureEvent::MessageRead {
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
            text: None,
        },
        K::QuestShown {
            hero,
            object_type,
            anchor,
            shown,
        } => AdventureEvent::QuestShown {
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
            shown: match shown {
                Quest::Empty => QuestText::Empty,
                Quest::Proposal => QuestText::Proposal,
                Quest::Progress { missing } => QuestText::Progress { missing },
                Quest::Expired { variant } => QuestText::Expired { variant },
                Quest::Refused { why } => QuestText::Refused {
                    why: match why {
                        Refusal::LastCreature => QuestRefusal::LastCreature,
                        Refusal::Reward => QuestRefusal::Reward,
                    },
                },
            },
            // The map's own the session's (v173).
            text: None,
        },
        K::QuestCompleted {
            hero,
            object_type,
            anchor,
        } => AdventureEvent::QuestCompleted {
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        K::BoatRemoved { hero, boat, at } => AdventureEvent::BoatRemoved {
            hero: hero.raw(),
            boat,
            at: pos(at),
        },
        K::ObjectFlagged {
            object_type,
            anchor,
            owner,
        } => AdventureEvent::ObjectFlagged {
            object_type: object_type.raw(),
            anchor: pos(anchor),
            owner: owner.raw(),
        },
        // E10 T4 (v92).
        K::ObjectFreed {
            object_type,
            anchor,
        } => AdventureEvent::ObjectFreed {
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        K::TownCaptured {
            town,
            anchor,
            owner,
        } => AdventureEvent::TownCaptured {
            town: town.raw(),
            anchor: pos(anchor),
            owner: owner.raw(),
        },
        K::GuardsChanged {
            object_type,
            anchor,
            creature,
            count_word,
        } => AdventureEvent::GuardsChanged {
            object_type: object_type.raw(),
            anchor: pos(anchor),
            creature: creature.map(Handle::raw),
            count_word,
        },
        K::ObjectMarked {
            object_type,
            anchor,
        } => AdventureEvent::ObjectMarked {
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        K::ObjectEmpty {
            object_type,
            anchor,
        } => AdventureEvent::ObjectEmpty {
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        K::ShipyardBlocked {
            object_type,
            anchor,
            reason,
        } => AdventureEvent::ShipyardBlocked {
            object_type: object_type.raw(),
            anchor: pos(anchor),
            reason: match reason {
                Block::NoTile => ShipyardBlock::NoTile,
                Block::Taken => ShipyardBlock::Taken,
            },
        },
        K::BoatBuilt { tile, boat_type } => AdventureEvent::BoatBuilt {
            tile: pos(tile),
            boat_type,
        },
        K::NoneToRecruit {
            object_type,
            anchor,
            creature,
        } => AdventureEvent::NoneToRecruit {
            object_type: object_type.raw(),
            anchor: pos(anchor),
            creature: creature.raw(),
        },
        K::JoinRefused {
            hero,
            creature,
            count,
        } => AdventureEvent::JoinRefused {
            hero: hero.raw(),
            creature: creature.raw(),
            count,
        },
        K::MonsterAdded {
            object_type,
            anchor,
            creature,
            count_word,
        } => AdventureEvent::MonsterAdded {
            object_type: object_type.raw(),
            anchor: pos(anchor),
            creature: creature.raw(),
            count_word,
        },
        // E24 M5 T11b (v104; SRV-Q26 (c)): what the viewer that newly sees the hero sees of it.
        K::HeroSighted {
            hero,
            hero_type,
            owner,
            pos: p,
            boat,
            facing,
        } => AdventureEvent::HeroSighted {
            hero: hero.raw(),
            hero_type: hero_type.map(|ty| ty.raw()),
            owner: owner.raw(),
            pos: pos(p),
            boat,
            facing,
        },
        // E24 M8 T10 (v163; MCL-Q58 (a)): a turn toward what it visits from beside.
        K::HeroTurned { hero, facing } => AdventureEvent::HeroTurned {
            hero: hero.raw(),
            facing,
        },
        K::HeroTeleported {
            hero,
            from,
            to,
            seen_from: _,
            seen_to: _,
        } => AdventureEvent::HeroTeleported {
            hero: hero.raw(),
            from: from.map(pos),
            to: to.map(pos),
        },
        K::LeadsNowhere {
            hero,
            object_type,
            anchor,
        } => AdventureEvent::LeadsNowhere {
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        K::WhirlpoolLoss {
            hero,
            slot,
            creature,
            count,
        } => AdventureEvent::WhirlpoolLoss {
            hero: hero.raw(),
            slot,
            creature: creature.raw(),
            count,
        },
        K::MovementChanged {
            hero,
            movement,
            max_movement,
            can_move,
        } => AdventureEvent::MovementChanged {
            hero: hero.raw(),
            movement,
            max_movement,
            can_move,
        },
        K::BonusChanged { hero, morale, luck } => AdventureEvent::BonusChanged {
            hero: hero.raw(),
            morale,
            luck,
        },
        K::OnceMarkChanged { hero, bonus, held } => AdventureEvent::OnceMarkChanged {
            hero: hero.raw(),
            bonus: visit_bonus(bonus),
            held,
        },
        K::TimedMarkChanged {
            hero,
            object_type,
            held,
        } => AdventureEvent::TimedMarkChanged {
            hero: hero.raw(),
            object_type: object_type.raw(),
            held,
        },
        K::NothingGained {
            hero,
            object_type,
            anchor,
            why,
        } => AdventureEvent::NothingGained {
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
            why: match why {
                Why::Visited => NothingWhy::Visited,
                Why::Full => NothingWhy::Full,
                Why::Emptied => NothingWhy::Emptied,
                Why::Refused => NothingWhy::Refused,
            },
        },
        K::SirensLoss {
            hero,
            slot,
            creature,
            count,
        } => AdventureEvent::SirensLoss {
            hero: hero.raw(),
            slot,
            creature: creature.raw(),
            count,
        },
        K::CreaturesUpgraded {
            hero,
            slot,
            from,
            to,
        } => AdventureEvent::CreaturesUpgraded {
            hero: hero.raw(),
            slot,
            from: from.raw(),
            to: to.raw(),
        },
        K::KindKnown { object_type } => AdventureEvent::KindKnown {
            object_type: object_type.raw(),
        },
        // E08 T142a (v82).
        K::DaySpellsChanged { hero, spells } => AdventureEvent::DaySpellsChanged {
            hero: hero.raw(),
            spells: day_spells(spells),
        },
        // E08 T143a (v83).
        K::BoatSummoned {
            boat,
            from,
            to,
            facing,
            seen_from: _,
            seen_to: _,
        } => AdventureEvent::BoatSummoned {
            boat,
            from: from.map(pos),
            to: to.map(pos),
            facing,
        },
        K::BoatCreated { tile, boat_type } => AdventureEvent::BoatCreated {
            tile: pos(tile),
            boat_type,
        },
        K::BoatScuttled { tile, boat } => AdventureEvent::BoatScuttled {
            tile: pos(tile),
            boat,
        },
        // E10 T3b2 (v91).
        K::ObjectKnown {
            object_type,
            anchor,
            part,
        } => AdventureEvent::ObjectKnown {
            object_type: object_type.raw(),
            anchor: pos(anchor),
            part: match part {
                EnginePart::Spell(spell) => KnownPart::Spell {
                    spell: spell.map(Handle::raw),
                },
                EnginePart::Skill(skill) => KnownPart::Skill {
                    skill: skill.map(Handle::raw),
                },
                EnginePart::Price(entry) => KnownPart::Price {
                    entry: entry.map(amount),
                },
                EnginePart::Emptied(emptied) => KnownPart::Emptied { emptied },
                EnginePart::Visited => KnownPart::Visited,
                EnginePart::Seer(seer) => KnownPart::Seer { seer },
                EnginePart::Offered(skill) => KnownPart::Offered { skill: skill.raw() },
            },
        },
        // E24 L5 (v171).
        K::HeroMarked {
            hero,
            object_type,
            anchor,
        } => AdventureEvent::HeroMarked {
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        K::ObjectOwned {
            object_type,
            anchor,
            production,
            boat_tile,
        } => AdventureEvent::ObjectOwned {
            object_type: object_type.raw(),
            anchor: pos(anchor),
            production: production.map(amount),
            boat_tile: boat_tile.map(pos),
        },
        // E09 T80a (v118).
        K::ObeliskVisited {
            hero,
            object_type,
            anchor,
            first,
        } => AdventureEvent::ObeliskVisited {
            hero: hero.raw(),
            object_type: object_type.raw(),
            anchor: pos(anchor),
            first,
        },
        // E09 T82 (v128).
        K::Dug {
            hero,
            hole,
            at,
            found,
            team: _,
        } => AdventureEvent::Dug {
            hero: hero.raw(),
            hole: hole.map(|ty| ty.raw()),
            at: pos(at),
            found,
        },
        // E12 T34b (v147): the view the session builds after the command (`session::game`).
        K::WorldViewed {
            hero,
            effect,
            mastery,
        } => AdventureEvent::WorldViewed {
            hero: hero.raw(),
            spell: world_spell(effect),
            mastery,
            view: WorldView::default(),
        },
    }
}

/// A hero's day spells on the wire (E08 T142a, v82; Visions and Disguise v142).
pub(crate) const fn day_spells(spells: h3_adventure::DaySpells) -> DaySpells {
    let h3_adventure::DaySpells {
        fly,
        water_walk,
        doors,
        visions,
        disguise,
    } = spells;
    DaySpells {
        fly,
        water_walk,
        doors,
        visions,
        disguise,
    }
}

/// A hero's change on the wire.
fn hero_change(change: EngineChange) -> HeroChange {
    match change {
        EngineChange::GainExperience(amount) => HeroChange::GainExperience { amount },
        EngineChange::SetSpellPoints(points) => HeroChange::SetSpellPoints { points },
        EngineChange::AddArtifact(a) => HeroChange::AddArtifact {
            artifact: artifact(a),
        },
        EngineChange::RemoveArtifact(place) => HeroChange::RemoveArtifact {
            place: artifact_place(place),
        },
        EngineChange::PlaceArtifact { artifact: a, at } => HeroChange::PlaceArtifact {
            artifact: artifact(a),
            at: artifact_place(at),
        },
        EngineChange::LearnSpell(spell) => HeroChange::LearnSpell { spell: spell.raw() },
        EngineChange::GainLevel {
            primary,
            learned,
            offered: EngineLevels { wisdom, school },
        } => HeroChange::GainLevel {
            primary: primary_skill(primary),
            learned: learned.map(Handle::raw),
            offered: OfferLevels { wisdom, school },
        },
        EngineChange::GainPrimary(primary) => HeroChange::GainPrimary { primary },
        EngineChange::RaiseSkill { skill, level } => HeroChange::RaiseSkill {
            skill: skill.raw(),
            level,
        },
    }
}
