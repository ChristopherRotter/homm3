//! The fold of the whole game's events (E16 M5 T3c1; SRV-Q26, SRV-Q27): a viewer's
//! [`GameObservation`] kept current by its projected events ([`GameObservation::fold`]), as a
//! client and a record's reader keep it between snapshots (`docs/epics/E16-design.md` §14: events
//! only).
//!
//! A fold applies what an event carries and nothing the rules derive (SRV-Q27 (2)). What no event
//! carries yet stays as it was, each a gap for the adventure and town lanes (SRV-Q26, SRV-Q27):
//! a reveal's tiles, objects, heroes and towns; an object or boat coming into sight without a
//! reveal; two changes told to nobody who sees them; the views of an
//! offer, a choice, a University, a hire dialog, a market, an Altar and a Hill Fort; and the
//! values the rules derive (where an added artifact or joined creatures land, a
//! capped gain). The
//! battle is its snapshots' (SRV-Q27 (1)): its events are the battle client's, and the fold only
//! ends it.
//!
//! Each gap is a stub (`SRV-STUB-6`, `-11`, `docs/stubs.toml`, marked where its
//! event is folded), lifted when its lane's events carry it (`SRV-STUB-2`, a hero's movement
//! points, by `MovementChanged`; `SRV-STUB-3`, a hero coming into sight, by `HeroSighted`, E24 M5
//! T11b; the town lane's `TWN-STUB-13`, a view a Visions holder's reach moved, by `TownChanged`
//! and `GarrisonChanged`, E12 T30; `SRV-STUB-4`, a viewer's own knowledge and its heroes' marks,
//! by `ObjectKnown` and `HeroMarked`, and `SRV-STUB-10`, what a new owner's team sees of an object,
//! by `ObjectOwned`, E24 L5) or the session tells it after a command (E24 M8 T3:
//! the decision views, `SRV-STUB-5`, by `GameDecision`; an own hero's army, `-9`, by
//! `GameArmies`; its details, `-7`, `-8` and `-6`'s own heroes' part, by `GameDetails`; its quest
//! log, which no event changes, by `GameQuests`, E12 T17). A
//! reveal's content comes after
//! the events that a command told the viewer, when the command explored tiles for it
//! ([`GameObservation::reveal`], E16 M5 T5c; `SRV-STUB-1` lifted): the tiles whose sight changed,
//! the heroes, objects, empty boats, towns and (E08 T114b) map garrisons it newly sees. The gate is `tests/game_fold.rs`:
//! over the golden replays the fold equals `observe` after every command for every viewer, but
//! for the parts a stub names.
//!
//! Provisional (E16 M5 part 1's review): the fold's place, what it derives from an event, a
//! reveal folded after the events.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::{
    Adventure, AdventureEvent, AdventureReveal, Amount, ArmyRef, ArmySlot, ArmyStack, ArmyTold,
    Artifact, ArtifactPlace, Boat, Bonuses, DIRECTIONS, DaySpells, Decision, Defeat, DetailsTold,
    FactsTold, GameEvent, GameObservation, GameReveal, Garrison, GarrisonHero, GarrisonStack,
    Guards, HeroChange, HeroDetails, HeroInfo, HeroQuickView, HiredPart, Known, KnownObject,
    KnownPart, LevelUp, LostView, MapGarrison, MapHero, MeetingPart, Monster, Object, ObjectRef,
    OfferLevels, OwnMapHero, Pictures, Pos, PrimarySkill, QuestLogEntry, RevealedArea,
    RevealedView, SkillLevel, StepEnd, TavernHero, TavernPart, Tile, TilePicture, Town,
    TownOwnerFacts,
};
use crate::wire::WireU64;

/// A creature month's monster's masks: its one tile, blocked and visited from its neighbours
/// (`h3_adventure::AdventureEventKind::MonsterAdded`, ADV-MON-014).
const ONE_TILE: u64 = 1;

/// A built boat's facing, the map's boats' (`h3_adventure::AdventureEventKind::BoatBuilt`,
/// ADV-SHY-003; a made one's, `BoatCreated`, ADV-SPL-003).
const BUILT_FACING: u8 = 2;

/// The way a hero faces when it joins the map, right (`h3_adventure::HERO_FACING`, ADV-MOV-017).
const HERO_FACING: u8 = 2;

/// The columns and rows of an object's masks ([`Object::blocked`]).
const MASK_COLUMNS: u16 = 8;
/// See [`MASK_COLUMNS`].
const MASK_ROWS: u16 = 6;

impl GameObservation {
    /// Folds one of the viewer's events (`crate::map::game::events`, in their order) into this
    /// view: what the event carries, nothing the rules derive; the gaps the module names stay as
    /// they were. Since protocol v81 the viewer's list of heroes follows its heroes on the map
    /// ([`Self::keep_list`]), since v169 its list of towns the towns it owns ([`Self::keep_towns`]).
    pub fn fold(&mut self, event: &GameEvent) {
        self.fold_event(event);
        self.keep_list();
        self.keep_towns();
    }

    /// Keeps the viewer's list of heroes ([`GameObservation::hero_list`], GAM-HER-003; E08 T141a)
    /// in step with its heroes on the map: one that left the map leaves the list, the rest closing
    /// up, and one that came onto it joins its end (in id order when several come in one event,
    /// which only the start's snapshot holds).
    fn keep_list(&mut self) {
        let viewer = self.viewer;
        let on_map = |id: u16, heroes: &[MapHero]| {
            heroes
                .iter()
                .any(|hero| hero.id == id && hero.owner == viewer)
        };
        let heroes = &self.adventure.heroes;
        self.hero_list.retain(|&id| on_map(id, heroes));
        for hero in heroes.iter().filter(|hero| hero.owner == viewer) {
            if !self.hero_list.contains(&hero.id) {
                self.hero_list.push(hero.id);
            }
        }
    }

    /// Keeps the viewer's list of towns ([`GameObservation::town_list`], TWN-LST-001) in step with
    /// the towns it owns: one it lost leaves the list, the rest closing up, and one it took joins
    /// its end (one an event: a capture's).
    fn keep_towns(&mut self) {
        let viewer = Some(self.viewer);
        let towns = &self.towns;
        self.town_list
            .retain(|&id| towns.iter().any(|t| t.town == id && t.owner == viewer));
        for town in towns.iter().filter(|town| town.owner == viewer) {
            if !self.town_list.contains(&town.town) {
                self.town_list.push(town.town);
            }
        }
    }

    /// [`Self::fold`]'s event.
    fn fold_event(&mut self, event: &GameEvent) {
        match *event {
            GameEvent::TurnEnded { player } => {
                self.set_acting(player, false);
                // E10 T4 (v92, GAM-END-002): the count-down at the viewer's turn's end, its days
                // lowered by one when above 0; a defeat's end of its turn counts none. A known gap
                // (E16 M7 T1, the review; the fold gate meets none): the engine counts down after
                // the turn's end's check and not when that check ends the game, so after a game
                // that ended at the viewer's turn's end the fold's days are one lower than its
                // snapshot's (a value no longer read once the game is over).
                if player == self.viewer && !self.is_defeated(player) {
                    self.days_without_town = self.days_without_town.map(|d| d.saturating_sub(1));
                }
            }
            GameEvent::DayStarted { day } => {
                // The spell points a new day restores: an own hero's come with the command's
                // `GameDetails` (E24 M8 T3e1, [`Self::details_told`]); a tavern's heroes' are not
                // carried (stub: SRV-STUB-6).
                self.day = day;
                // Today's timed events fire at the viewer's turn start (GAM-CAL-004).
                self.events_today.clear();
            }
            GameEvent::WeekStarted {
                week: _,
                ref kind,
                name,
            } => (self.week, self.week_name) = (kind.clone(), name),
            GameEvent::MonthStarted {
                month: _,
                kind,
                name,
            } => (self.month, self.month_name) = (kind, name),
            GameEvent::TurnStarted { player } => self.start_turn(player),
            GameEvent::TimedEventFired {
                player: _,
                event,
                text: _,
            } => self.events_today.push(event),
            GameEvent::Adventure { ref event } => self.fold_adventure(event),
            GameEvent::ResourceGained {
                player: _,
                resource,
                amount,
            } => {
                if let Some(held) = self.treasury.get_mut(usize::from(resource)) {
                    *held = held.saturating_add(amount);
                }
            }
            GameEvent::ResourceLost {
                player: _,
                resource,
                amount,
            }
            | GameEvent::ResourcePaid {
                player: _,
                resource,
                amount,
            } => {
                if let Some(held) = self.treasury.get_mut(usize::from(resource)) {
                    *held = held.saturating_sub(amount);
                }
            }
            // Their views are not carried (SRV-Q27 (2)): an offer's kind and price, a choice's
            // options, a University's skills and slots, a hire dialog's creatures and costs, a
            // market's window, an Altar's, a Hill Fort's. The session tells them after the
            // command's events (`ServerMessage::GameDecision`, E24 M8 T3a, v123:
            // [`Self::decision_told`]).
            GameEvent::OfferOpened { .. }
            | GameEvent::ChoiceOpened { .. }
            | GameEvent::UniversityOpened { .. }
            | GameEvent::HireOpened { .. }
            | GameEvent::MarketOpened { .. }
            | GameEvent::AltarOpened { .. }
            | GameEvent::HillFortOpened { .. } => {}
            // A message: the treasury could not pay.
            GameEvent::OfferRefused { .. } => {}
            // A Cartographer's type is not carried (stub: SRV-STUB-11).
            GameEvent::OfferAnswered { .. } => self.decision = None,
            // The battle's snapshot follows its start; its events are the battle client's
            // (SRV-Q27 (1)).
            GameEvent::BattleStarted { .. } | GameEvent::Battle { .. } => {}
            // Its survivors in the own heroes' armies come with the command's `GameArmies` (E24
            // M8 T3d, [`Self::armies_told`]).
            GameEvent::BattleEnded { .. } => self.battle = None,
            GameEvent::HeroChanged {
                player: _,
                hero,
                change,
            } => {
                if let Some(details) = self.details_mut(hero) {
                    details.fold(change);
                }
            }
            // Where they join is the rules' (SRV-Q27 (2)): the hero's army comes with the
            // command's `GameArmies` (E24 M8 T3d, [`Self::armies_told`]).
            GameEvent::CreaturesRaised { .. } => {}
            // What of a visit goes on (E24 L4): its own events tell it.
            GameEvent::VisitResumed { .. } => {}
            GameEvent::LevelUpOpened {
                player: _,
                hero,
                level,
                primary,
                offers,
                levels,
            } => {
                self.decision = Some(Decision::LevelUp {
                    level_up: LevelUp {
                        hero,
                        level,
                        primary,
                        offers,
                        levels,
                    },
                });
            }
            GameEvent::LevelGained {
                player: _,
                hero,
                level,
                primary,
                skill,
            } => {
                // The levels at which Wisdom and a school were last offered come with the
                // command's `GameDetails` (E24 M8 T3e1, [`Self::details_told`]).
                if matches!(&self.decision, Some(Decision::LevelUp { level_up }) if level_up.hero == hero)
                {
                    self.decision = None;
                }
                if let Some(details) = self.details_mut(hero) {
                    details.gain_level(level, primary, skill);
                }
            }
            GameEvent::StackChanged {
                player: _,
                at,
                stack,
            } => self.set_stack(at, stack),
            // E12 T32 (v146, ADV-INF-007): another player's hero's quick view, its stacks following;
            // a hero the view does not hold yet (newly explored: its reveal comes after the
            // events, with the view) is skipped. Replaces E10 T3b2's `HeroStackSeen` (GAM-TEM-004:
            // the team's army by slot is the view's).
            GameEvent::HeroGlanced {
                player: _,
                hero,
                level,
                facts,
                slots,
            } => {
                if let Some(info) = self.heroes.iter_mut().find(|info| info.id == hero) {
                    info.quick = Some(HeroQuickView {
                        level,
                        stacks: Vec::new(),
                        facts,
                        army: slots.then(Vec::new),
                    });
                }
            }
            GameEvent::HeroStackGlanced {
                player: _,
                hero,
                stack,
                slot,
            } => {
                let info = self.heroes.iter_mut().find(|info| info.id == hero);
                if let Some(quick) = info.and_then(|info| info.quick.as_mut()) {
                    quick.see(stack, slot);
                }
            }
            GameEvent::FormationSet {
                player: _,
                hero,
                formation,
            } => {
                if let Some(own) = self.own_mut(hero) {
                    own.formation = formation;
                }
            }
            GameEvent::TacticsSet {
                player: _,
                hero,
                on,
            } => {
                if let Some(own) = self.own_mut(hero) {
                    own.tactics = on;
                }
            }
            GameEvent::MeetingOpened { player: _, heroes } => {
                self.decision = Some(Decision::Meeting { heroes });
            }
            // E10 T3b1 (v89, GAM-TEM-003): the meeting's ally's hero, part by part, until the
            // meeting closes (`close_decision`).
            GameEvent::MeetingPartSeen {
                player: _,
                hero,
                part,
            } => self.see_met(hero, part),
            GameEvent::ArmyDialogOpened {
                player: _,
                hero,
                stack,
            } => self.open_group(hero, stack),
            GameEvent::LeaveGuardsOpened {
                player: _,
                hero,
                object_type,
                anchor,
            } => {
                self.decision = Some(Decision::ArmyDialog {
                    hero,
                    group: Vec::new(),
                    mine: Some(ObjectRef {
                        object_type,
                        anchor,
                    }),
                });
            }
            GameEvent::ExchangeOpened {
                player: _,
                hero,
                object_type,
                anchor,
                removable,
            } => {
                self.decision = Some(Decision::Exchange {
                    hero,
                    object: ObjectRef {
                        object_type,
                        anchor,
                    },
                    removable,
                    army: Vec::new(),
                });
            }
            // E09 T39a: the Tavern's view whole (its offers are the tavern heroes').
            GameEvent::TavernOpened {
                player: _,
                hero,
                object_type,
                anchor,
            } => {
                self.decision = Some(Decision::Tavern {
                    hero,
                    object: ObjectRef {
                        object_type,
                        anchor,
                    },
                });
            }
            // F5 (v112): the walk in progress, its hero alone.
            GameEvent::WalkOpened { player: _, hero } => {
                self.decision = Some(Decision::Walk { hero });
            }
            GameEvent::DecisionClosed { player: _ } => self.close_decision(),
            // Told after its dialog closed, with its group.
            GameEvent::GroupLost { .. } => {}
            // The viewer's whole view of the town but its anchor, faction and name; its stacks
            // and its income lines follow (E09 T18b2a); since E12 T30 also after a change of a
            // Visions holder's reach.
            GameEvent::TownChanged {
                player: _,
                town,
                owner,
                fort,
                capitol,
                built_today,
                level,
                slots,
                hall,
                garrison_hero,
                ref buildings,
            } => {
                if let Some(view) = self.town_mut(town) {
                    view.owner = owner;
                    view.fort = fort;
                    view.capitol = capitol;
                    view.built_today = built_today;
                    view.garrison = Garrison {
                        level,
                        stacks: Vec::new(),
                        army: slots.then(Vec::new),
                    };
                    view.owner_facts = hall.map(|hall| TownOwnerFacts {
                        hall,
                        income: Vec::new(),
                        garrison_hero,
                    });
                    view.buildings.clone_from(buildings);
                }
            }
            GameEvent::TownStackSeen {
                player: _,
                town,
                stack,
                slot,
            } => {
                if let Some(view) = self.town_mut(town) {
                    view.garrison.see(stack, slot);
                }
            }
            GameEvent::TownIncomeSeen {
                player: _,
                town,
                resource,
                amount,
            } => {
                let view = self.town_mut(town);
                if let Some(facts) = view.and_then(|view| view.owner_facts.as_mut()) {
                    facts.income.push(Amount { resource, amount });
                }
            }
            // The viewer's tavern hero in a slot, its parts following (E09 T37a, TWN-TAV-002):
            // the slot's view replaced, its lists empty until its parts come.
            GameEvent::TavernOffered {
                player: _,
                slot,
                hero,
            } => {
                let view = self.tavern.get_mut(usize::from(slot));
                view.into_iter().for_each(|view| {
                    *view = hero.map(|hero| TavernHero {
                        hero,
                        army: Vec::new(),
                        skills: Vec::new(),
                        artifacts: Vec::new(),
                    });
                });
            }
            GameEvent::TavernPartSeen {
                player: _,
                slot,
                part,
            } => {
                let view = self.tavern.get_mut(usize::from(slot));
                if let Some(view) = view.and_then(Option::as_mut) {
                    view.see(part);
                }
            }
            // A hire (E09 T38a1, TWN-TAV-003): the hero on the map as the viewer sees it; its
            // owner's view of it the slot's, its details completed by the parts following, its
            // points by the command's `MovementChanged`.
            GameEvent::HeroHired {
                player,
                hero,
                hero_type,
                slot,
                pos,
            } => {
                let held = slot.and_then(|slot| self.tavern.get_mut(usize::from(slot)));
                let view = held.and_then(Option::take);
                self.hire(
                    MapHero {
                        id: hero,
                        owner: player,
                        pos,
                        boat: None,
                        facing: HERO_FACING,
                        own: None,
                    },
                    hero_type,
                    view,
                );
            }
            GameEvent::HiredPartSeen {
                player: _,
                hero,
                part,
            } => {
                // Its patrol (v154, E12 T40) is its own view's on the map, not its details'.
                if let (HiredPart::Patrol { patrol }, Some(own)) = (part, self.own_mut(hero)) {
                    own.patrol = Some(patrol);
                }
                let details = self.details_mut(hero);
                details.into_iter().for_each(|details| details.see(part));
            }
            // A freed prisoner (E08 T141a, ADV-PRI-002): as a hire, its owner's view the event's
            // head with its lists following as `PrisonerPartSeen`, its other parts as
            // `HiredPartSeen`, its points as the command's `MovementChanged`.
            GameEvent::PrisonerFreed {
                player,
                hero,
                hero_type,
                pos,
                view,
            } => {
                let view = view.map(|hero| TavernHero {
                    hero,
                    army: Vec::new(),
                    skills: Vec::new(),
                    artifacts: Vec::new(),
                });
                self.hire(
                    MapHero {
                        id: hero,
                        owner: player,
                        pos,
                        boat: None,
                        facing: HERO_FACING,
                        own: None,
                    },
                    hero_type,
                    view,
                );
            }
            GameEvent::PrisonerPartSeen {
                player: _,
                hero,
                part,
            } => self.see_freed(hero, part),
            // What a full or an emptied Prison's visit tells is the client's message; an emptied
            // Prison's removal came as its `ObjectRemoved`.
            GameEvent::PrisonFull { .. } | GameEvent::PrisonEmptied { .. } => {}
            // A cast on the map (E08 T142a): its spell points come as the `HeroChanged` after it,
            // its day spells as the command's `DaySpellsChanged`.
            GameEvent::SpellCast { .. } => {}
            // A failure (E08 T143a): the client's message; its points, if spent, come as above.
            GameEvent::CastFailed { .. } => {}
            // A Den of Thieves' Thieves' Guild (E09 T39b2): a snapshot, not in the observation (a
            // client makes it with `ThievesGuild::see`).
            GameEvent::ThievesGuildSeen { .. } | GameEvent::GuildPartSeen { .. } => {}
            // The viewer's whole view of a map garrison, its stacks following (E08 T114b,
            // ADV-GAR-006): put in its place, a garrison the viewer did not see yet too; since E12
            // T30 also after a change of a Visions holder's reach.
            GameEvent::GarrisonChanged {
                player: _,
                object_type,
                anchor,
                owner,
                level,
                slots,
                removable,
            } => {
                let view = MapGarrison {
                    object_type,
                    anchor,
                    owner,
                    garrison: Garrison {
                        level,
                        stacks: Vec::new(),
                        army: slots.then(Vec::new),
                    },
                    removable,
                };
                put_garrison(&mut self.garrisons, view);
            }
            GameEvent::GarrisonStackSeen {
                player: _,
                object_type,
                anchor,
                stack,
                slot,
            } => {
                let seen = self
                    .garrisons
                    .iter_mut()
                    .find(|view| (view.object_type, view.anchor) == (object_type, anchor));
                if let Some(view) = seen {
                    view.garrison.see(stack, slot);
                }
            }
            // What a building changes in its town's view comes as the owner's `TownChanged`
            // after it; its price came as `ResourcePaid`.
            GameEvent::TownBuilt { .. } => {}
            // A town event's message is the client's; what it gave came as `ResourceGained` and
            // `ResourceLost` before it, what it built as `TownBuilt` and `TownChanged` after it.
            GameEvent::TownEventFired { .. } => {}
            // The trade (v161, GAM-TEM-005): the visited hero's owner's view of the visitor ends
            // with it, the visitor's owner's of the visited hero with its decision.
            GameEvent::TradeOpened { player: _, trade } => self.trade = Some(trade),
            GameEvent::TradePassed { player: _, visited } => {
                if let Some(trade) = &mut self.trade {
                    trade.visited = visited;
                }
            }
            GameEvent::TradeClosed { player: _ } => self.close_trade(),
            // An ally's hero's lesson (v166): the hero's details come with the meeting's parts.
            GameEvent::MeetingTaught { .. } => {}
            // Who sent it (v161): its gain came before it.
            GameEvent::ResourceSent { .. } | GameEvent::ResourceAsked { .. } => {}
            // The new counts come as the owner's `TownChanged` after it.
            GameEvent::TownCreaturesAdded { .. } => {}
            // E10 T4 (v92, GAM-END-002): the viewer's days, told to it alone. Set to 7 by a
            // check; one told after the viewer ended its turn in its group's running turn is its
            // turn end's check (the game's first, which follows no check), the count-down after
            // it lowering them at once.
            GameEvent::LastTownLost { player } => {
                let ended = !self.acting(player) && self.turn_group.contains(&player);
                self.days_without_town = Some(if ended { 6 } else { 7 });
            }
            GameEvent::DaysLeft { player: _, days } => self.days_without_town = Some(days),
            // E24 M8 T6c (v148, GAM-BAT-017): the viewer's own setting, told to it alone.
            GameEvent::QuickCombatSet { player: _, on } => self.quick_combat = on,
            // E10 T4 (v92, GAM-END-003): the defeat at the fold's day, the check's; its turn's
            // end, its ownables' and its heroes' come as their own events.
            GameEvent::PlayerDefeated { player, why } => {
                let day = self.day;
                if let Some(view) = self.players.get_mut(usize::from(player)) {
                    view.defeated = Some(Defeat { day, why });
                }
            }
            // E10 T4 (v92, GAM-END-007): the result; the check that ended the game ended the
            // acting players' turns and dropped every open decision without their events.
            // E10 T10c (v100, GAM-SCO-001, -002): the viewer's score with it; E24 M8 T10 (v163):
            // the town it names.
            GameEvent::GameOver {
                result,
                score,
                ref town,
            } => {
                self.result = Some(result);
                self.score = score;
                self.end_town.clone_from(town);
                self.players.iter_mut().for_each(|view| view.acting = false);
                let decision = self.decision.take();
                self.forget_met(decision.as_ref());
                self.close_trade();
                self.battle = None;
            }
            // E10 T6a (v94, GAM-END-008): the player a computer from then; its turn, decisions
            // and pieces stay.
            GameEvent::PlayerHandedOver { player } => {
                if let Some(view) = self.players.get_mut(usize::from(player)) {
                    view.human = false;
                }
            }
            // E12 T9b (v124, GAM-END-009): the player a human from then, the hand-over's
            // reverse; its turn, decisions and pieces stay.
            GameEvent::PlayerTakenOver { player } => {
                if let Some(view) = self.players.get_mut(usize::from(player)) {
                    view.human = true;
                }
            }
        }
    }

    /// Folds an adventure event.
    fn fold_adventure(&mut self, event: &AdventureEvent) {
        match *event {
            // A hero coming into sight was told first, `HeroSighted` (SRV-Q26 (c), E24 M5 T11b);
            // the mover's movement points come as `MovementChanged`, the command's last events
            // (a step's points, v112, F5, are for a client's walk as it goes: the command's own
            // tell is the view's).
            // It faces its step's way (v163, ADV-MOV-017); one come into sight faces it already.
            AdventureEvent::HeroStepped {
                hero,
                from,
                to,
                points: _,
                unseen,
            } => {
                // Out of the viewer's sight: held no longer, its tile told all the same (v173).
                self.hero_at(hero, to.filter(|_| unseen != Some(StepEnd::To)));
                let facing = from.zip(to).and_then(|(from, to)| step_facing(from, to));
                if let Some((seen, facing)) = self.adventure.hero_mut(hero).zip(facing) {
                    seen.facing = facing;
                }
            }
            // A jump keeps the way it faced.
            AdventureEvent::HeroTeleported { hero, from: _, to } => self.hero_at(hero, to),
            // E24 M5 T11b (v104; SRV-Q26 (c)): a hero came into sight, told just before the
            // step, jump or garrison exit that brings it there: its view and its type, each put
            // in its place in id order as a reveal's heroes are.
            AdventureEvent::HeroSighted {
                hero,
                hero_type,
                owner,
                pos,
                boat,
                facing,
            } => {
                let seen = MapHero {
                    id: hero,
                    owner,
                    pos,
                    boat,
                    facing,
                    own: None,
                };
                put(&mut self.adventure.heroes, seen, |seen| seen.id);
                if let Some(hero_type) = hero_type {
                    // Its quick view comes after the command's events (`HeroGlanced`).
                    let info = HeroInfo {
                        id: hero,
                        hero_type,
                        details: None,
                        quick: None,
                        facts: None,
                    };
                    put(&mut self.heroes, info, |info| info.id);
                }
            }
            // E24 M8 T10 (v163, ADV-MOV-017): turned toward what it visits from beside.
            AdventureEvent::HeroTurned { hero, facing } => {
                if let Some(seen) = self.adventure.hero_mut(hero) {
                    seen.facing = facing;
                }
            }
            AdventureEvent::ObjectRemoved {
                object_type,
                anchor,
            } => self.adventure.remove_object(ObjectRef {
                object_type,
                anchor,
            }),
            // Its tiles' content, as a step's reveal, comes after the events
            // (`GameObservation::reveal`, SRV-Q26 (a)).
            AdventureEvent::TilesRevealed { .. } => {}
            // E09 T69b: the tiles a team lost, as their views, and what it no longer sees come
            // with the reveal after the events (`GameObservation::reveal`, [`LostView`]).
            AdventureEvent::TilesHidden { .. } => {}
            AdventureEvent::KeyGained { key } => {
                self.adventure.keys |= 1_u8.checked_shl(u32::from(key)).unwrap_or(0);
            }
            AdventureEvent::HeroRemoved { hero, pos: _ } => self.remove_hero(hero),
            // E09 T28a (v64): the owner moves its own view into its garrison heroes, every other
            // viewer sees the hero leave the map.
            AdventureEvent::GarrisonEntered { hero, town, pos: _ } => {
                let at = self
                    .adventure
                    .heroes
                    .iter()
                    .position(|seen| seen.id == hero);
                let own = at.and_then(|at| self.adventure.heroes[at].own.clone().map(|o| (at, o)));
                match own {
                    Some((at, own)) => {
                        self.adventure.heroes.remove(at);
                        let held = &mut self.adventure.garrison_heroes;
                        let place = held.partition_point(|g| g.town < town);
                        held.insert(
                            place,
                            GarrisonHero {
                                town,
                                id: hero,
                                own,
                            },
                        );
                    }
                    None => self.remove_hero(hero),
                }
            }
            // The owner moves its own view back onto the map; another viewer is told a hero
            // coming into sight (`HeroSighted`, then `HeroStepped`, or this one by name for an
            // ally since v163; SRV-Q26 (c), E24 M5 T11b, E24 M8 T10).
            AdventureEvent::GarrisonLeft { hero, town: _, pos } => {
                let held = &mut self.adventure.garrison_heroes;
                if let Some(at) = held.iter().position(|g| g.id == hero) {
                    let GarrisonHero { own, .. } = held.remove(at);
                    let seen = MapHero {
                        id: hero,
                        owner: self.adventure.viewer,
                        pos,
                        boat: None,
                        facing: HERO_FACING,
                        own: Some(own),
                    };
                    let heroes = &mut self.adventure.heroes;
                    let place = heroes.partition_point(|h| h.id < hero);
                    heroes.insert(place, seen);
                }
            }
            // Where they join is the rules' (SRV-Q27 (2)): the hero's army comes with the
            // command's `GameArmies` (E24 M8 T3d, [`GameObservation::armies_told`]).
            AdventureEvent::CreaturesJoined { .. } => {}
            // Messages: nothing the view holds changes. What a visit teaches is told after them
            // (`ObjectKnown`, `HeroMarked`; SRV-Q26 (d), `SRV-STUB-4` lifted at E24 L5, v171).
            AdventureEvent::EventFired { .. }
            | AdventureEvent::MessageRead { .. }
            | AdventureEvent::QuestShown { .. }
            | AdventureEvent::QuestCompleted { .. }
            | AdventureEvent::ObjectEmpty { .. }
            | AdventureEvent::ShipyardBlocked { .. }
            | AdventureEvent::NoneToRecruit { .. }
            | AdventureEvent::JoinRefused { .. }
            | AdventureEvent::LeadsNowhere { .. }
            | AdventureEvent::NothingGained { .. } => {}
            // E12 T34b (v147): a world view lasts only while shown (no explored tile, no mark).
            AdventureEvent::WorldViewed { .. } => {}
            // E09 T80a (v118): an Obelisk's visit, told to the visitor's team; since E09 T81b1
            // (v125, TWN-VEW-007) a marking one adds one to the team's count (a mark is the whole
            // team's at once).
            AdventureEvent::ObeliskVisited { first, .. } => {
                if first {
                    let count = &mut self.obelisks;
                    count.visited = count.visited.saturating_add(1);
                }
            }
            // E08 T115b: a kind mark the viewer's team learned (ADV-BON-009).
            AdventureEvent::KindKnown { object_type } => {
                let kinds = &mut self.adventure.kinds;
                if let Err(at) = kinds.binary_search(&object_type) {
                    kinds.insert(at, object_type);
                }
            }
            // E08 T115b: the Stables' upgrade of a stack, its count kept (ADV-BON-005).
            AdventureEvent::CreaturesUpgraded { hero, slot, to, .. } => {
                if let Some(own) = self.own_mut(hero) {
                    own.army
                        .iter_mut()
                        .filter(|stack| stack.slot == slot)
                        .for_each(|stack| stack.creature = to);
                }
            }
            AdventureEvent::MonsterChanged {
                object_type,
                anchor,
                count_word,
            } => {
                let at = ObjectRef {
                    object_type,
                    anchor,
                };
                if let Some(monster) = self
                    .adventure
                    .object_mut(at)
                    .and_then(|object| object.monster.as_mut())
                {
                    monster.count_word = count_word;
                }
            }
            AdventureEvent::Boarded { hero, boat, at } => {
                self.adventure.boats.retain(|empty| empty.tile != at);
                if let Some(seen) = self.adventure.hero_mut(hero) {
                    seen.boat = Some(boat);
                }
            }
            AdventureEvent::Landed {
                hero,
                boat,
                at,
                facing,
            } => {
                self.adventure.add_boat(Boat {
                    tile: at,
                    kind: boat,
                    facing,
                });
                if let Some(seen) = self.adventure.hero_mut(hero) {
                    seen.boat = None;
                }
            }
            // It left with its hero (`HeroRemoved` before).
            AdventureEvent::BoatRemoved { .. } => {}
            // What its new owner's team sees (a mine's production, a Shipyard's boat tile;
            // ADV-OWN-003) comes just after (`ObjectOwned`, `SRV-STUB-10` lifted at E24 L5, v171);
            // what a team it left saw of it goes.
            AdventureEvent::ObjectFlagged {
                object_type,
                anchor,
                owner,
            } => {
                let ours = self.is_ally(owner);
                let at = ObjectRef {
                    object_type,
                    anchor,
                };
                if let Some(object) = self.adventure.object_mut(at) {
                    object.owner = Some(owner);
                    if !ours {
                        object.production = None;
                        object.boat_tile = None;
                        if let Some(guards) = object.guards.as_mut() {
                            guards.army = None;
                        }
                    }
                }
            }
            AdventureEvent::ObjectOwned {
                object_type,
                anchor,
                production,
                boat_tile,
            } => {
                let at = ObjectRef {
                    object_type,
                    anchor,
                };
                if let Some(object) = self.adventure.object_mut(at) {
                    (object.production, object.boat_tile) = (production, boat_tile);
                }
            }
            // E24 L5 (v171): a once-per-hero mark an own hero took.
            AdventureEvent::HeroMarked {
                hero,
                object_type,
                anchor,
            } => {
                let at = ObjectRef {
                    object_type,
                    anchor,
                };
                if let Some(own) = self.own_mut(hero)
                    && !own.marks.contains(&at)
                {
                    own.marks.push(at);
                }
            }
            // E10 T4 (v92, GAM-END-003): an ownable made neutral by its owner's defeat, its map
            // garrison's view too: no team owns it, so what only the owner's team sees of it (a
            // mine's production and its guards' stacks, a Shipyard's boat tile; ADV-OWN-003)
            // nobody sees, its guards' hint kept.
            AdventureEvent::ObjectFreed {
                object_type,
                anchor,
            } => {
                let at = ObjectRef {
                    object_type,
                    anchor,
                };
                if let Some(object) = self.adventure.object_mut(at) {
                    object.owner = None;
                    object.production = None;
                    object.boat_tile = None;
                    if let Some(guards) = object.guards.as_mut() {
                        guards.army = None;
                    }
                }
                let place = |view: &&mut MapGarrison| {
                    (view.object_type, view.anchor) == (object_type, anchor)
                };
                if let Some(view) = self.garrisons.iter_mut().find(place) {
                    view.owner = None;
                }
            }
            // Its view after the capture comes as each viewer's `TownChanged` (E09 T18b2a); a
            // capture by the viewer gives it a town, so its days without one end (E10 T4, v92,
            // GAM-END-002: the capture's check clears them).
            AdventureEvent::TownCaptured {
                town,
                anchor: _,
                owner,
            } => {
                if owner == self.viewer {
                    self.days_without_town = None;
                }
                if let Some(view) = self.town_mut(town) {
                    view.owner = Some(owner);
                }
                let objects = &mut self.adventure.objects;
                if let Some(object) = objects.iter_mut().find(|o| o.town == Some(town)) {
                    object.owner = Some(owner);
                }
            }
            AdventureEvent::GuardsChanged {
                object_type,
                anchor,
                creature,
                count_word,
            } => {
                let at = ObjectRef {
                    object_type,
                    anchor,
                };
                if let Some(object) = self.adventure.object_mut(at) {
                    object.guards = match (count_word, object.guards.take()) {
                        (None, _) => None,
                        (Some(count_word), held) => Some(Guards {
                            creature,
                            count_word,
                            army: held.and_then(|guards| guards.army),
                        }),
                    };
                }
            }
            AdventureEvent::ObjectMarked {
                object_type,
                anchor,
            } => {
                let at = ObjectRef {
                    object_type,
                    anchor,
                };
                if let Some(object) = self.adventure.object_mut(at) {
                    object.visited = true;
                }
            }
            AdventureEvent::BoatBuilt { tile, boat_type } => self.adventure.add_boat(Boat {
                tile,
                kind: boat_type,
                facing: BUILT_FACING,
            }),
            // E09 T82 (v128): a dig's Hole lies on its tile, never blocked nor visited from.
            AdventureEvent::Dug {
                hole: Some(object_type),
                at,
                ..
            } => self.adventure.add_hole(ObjectRef {
                object_type,
                anchor: at,
            }),
            AdventureEvent::Dug { hole: None, .. } => {}
            AdventureEvent::MonsterAdded {
                object_type,
                anchor,
                creature,
                count_word,
            } => self.adventure.add_monster(
                ObjectRef {
                    object_type,
                    anchor,
                },
                Monster {
                    creature,
                    count_word,
                },
            ),
            // The command's last events (SRV-Q26 (b)): the owner's hero's points and maximum.
            AdventureEvent::MovementChanged {
                hero,
                movement,
                max_movement,
                can_move,
            } => {
                if let Some(own) = self.own_mut(hero) {
                    own.movement = movement;
                    own.max_movement = max_movement;
                    own.can_move = can_move;
                }
            }
            // Then its day spells (v82, E08 T142a).
            AdventureEvent::DaySpellsChanged { hero, spells } => {
                if let Some(own) = self.own_mut(hero) {
                    own.spells = spells;
                }
            }
            // The boat spells (v83, E08 T143a): a summoned boat leaves the tile the viewer saw it
            // on and lies where it sees it now; a made one as a built one; a sunk one goes.
            AdventureEvent::BoatSummoned {
                boat,
                from,
                to,
                facing,
            } => {
                if let Some(from) = from {
                    self.adventure.boats.retain(|empty| empty.tile != from);
                }
                if let Some(to) = to {
                    self.adventure.add_boat(Boat {
                        tile: to,
                        kind: boat,
                        facing,
                    });
                }
            }
            AdventureEvent::BoatCreated { tile, boat_type } => self.adventure.add_boat(Boat {
                tile,
                kind: boat_type,
                facing: BUILT_FACING,
            }),
            AdventureEvent::BoatScuttled { tile, boat: _ } => {
                self.adventure.boats.retain(|empty| empty.tile != tile);
            }
            // E10 T3b2 (v91): a part of what an ally's visit taught the viewer (ADV-VIS-006).
            AdventureEvent::ObjectKnown {
                object_type,
                anchor,
                part,
            } => self.adventure.learn(object_type, anchor, part),
            // Then its battle bonuses and timed marks (v57, E08 T115a): the marks dropped, the
            // sums, the marks gained, each kept sorted.
            AdventureEvent::BonusChanged { hero, morale, luck } => {
                if let Some(own) = self.own_mut(hero) {
                    own.bonuses.morale = morale;
                    own.bonuses.luck = luck;
                }
            }
            AdventureEvent::OnceMarkChanged { hero, bonus, held } => {
                if let Some(own) = self.own_mut(hero) {
                    let once = &mut own.bonuses.once;
                    match (once.binary_search_by_key(&bonus.mark, |b| b.mark), held) {
                        (Err(at), true) => once.insert(at, bonus),
                        (Ok(at), false) => {
                            once.remove(at);
                        }
                        _ => {}
                    }
                }
            }
            AdventureEvent::TimedMarkChanged {
                hero,
                object_type,
                held,
            } => {
                if let Some(own) = self.own_mut(hero) {
                    let timed = &mut own.timed;
                    match (timed.binary_search(&object_type), held) {
                        (Err(at), true) => timed.insert(at, object_type),
                        (Ok(at), false) => {
                            timed.remove(at);
                        }
                        _ => {}
                    }
                }
            }
            // E08 T115b: the Sirens' loss as the Whirlpool's (ADV-BON-008; a stack never empties).
            AdventureEvent::WhirlpoolLoss {
                hero,
                slot,
                creature: _,
                count,
            }
            | AdventureEvent::SirensLoss {
                hero,
                slot,
                creature: _,
                count,
            } => {
                if let Some(own) = self.own_mut(hero) {
                    let left = own
                        .army
                        .iter()
                        .find(|stack| stack.slot == slot)
                        .map(|stack| stack.count.saturating_sub(count));
                    match left {
                        Some(0) => own.army.retain(|stack| stack.slot != slot),
                        Some(left) => own
                            .army
                            .iter_mut()
                            .filter(|stack| stack.slot == slot)
                            .for_each(|stack| stack.count = left),
                        None => {}
                    }
                }
            }
        }
    }

    /// Takes the viewer's open decision as the session told it (`ServerMessage::GameDecision`,
    /// E24 M8 T3a, v123): after the events and the reveal of the command that changed it, it
    /// replaces whatever the events left, the views no event carries among them (an offer's, a
    /// choice's, a University's, a hire's, a market's, an Altar's, a Hill Fort's).
    pub fn decision_told(&mut self, decision: Option<&Decision>) {
        self.decision = decision.cloned();
    }

    /// Takes the viewer's quest log as the session told it (`ServerMessage::GameQuests`, E12 T17,
    /// v136; ADV-QST-011): after the events and the reveal of the command that changed it, it
    /// replaces the view's whole. No event's fold touches the log (`QuestShown` and
    /// `QuestCompleted` fold to nothing): another player's completion removes a quest from it with
    /// no event told to the viewer.
    pub fn quests_told(&mut self, quests: &[QuestLogEntry]) {
        self.quests.clear();
        self.quests.extend_from_slice(quests);
    }

    /// Takes the viewer's own heroes' facts as the session told them (`ServerMessage::GameFacts`,
    /// E24 M8 T3c, v127; `MCL-STUB-100` lifted), since v133 its open meeting's ally's hero's too
    /// (E24 M6 T4b3a, GAM-TEM-003): after the events, the reveal and the decision of the command
    /// that changed them, each into its hero's [`HeroInfo::facts`] (a hero the view does not hold
    /// takes none).
    pub fn facts_told(&mut self, told: &[FactsTold]) {
        for FactsTold { hero, facts } in told {
            if let Some(info) = self.heroes.iter_mut().find(|h| h.id == *hero) {
                info.facts.clone_from(facts);
            }
        }
    }

    /// Takes the viewer's own heroes' armies as the session told them (`ServerMessage::GameArmies`,
    /// E24 M8 T3d, v129; `SRV-STUB-9` lifted): after the events, the reveal, the decision and the
    /// facts of the command that changed them, each into its hero's [`OwnMapHero::army`] (a hero
    /// the view does not hold as its own takes none).
    pub fn armies_told(&mut self, told: &[ArmyTold]) {
        for ArmyTold { hero, army } in told {
            if let Some(own) = self.own_mut(*hero) {
                own.army.clone_from(army);
            }
        }
    }

    /// Takes the viewer's own heroes' details as the session told them
    /// (`ServerMessage::GameDetails`, E24 M8 T3e1, v130; `SRV-STUB-7`, `-8` lifted, `-6` for an
    /// own hero): after the events, the reveal, the decision, the facts and the armies of the
    /// command that changed them, each into its hero's [`HeroInfo::details`] whole (a hero the
    /// view does not hold takes none).
    pub fn details_told(&mut self, told: &[DetailsTold]) {
        for DetailsTold { hero, details } in told {
            if let Some(info) = self.heroes.iter_mut().find(|info| info.id == *hero) {
                match &mut info.details {
                    Some(held) => held.clone_from(details),
                    none => *none = Some(details.clone()),
                }
            }
        }
    }

    /// Folds what the viewer newly sees (E16 M5 T5c; SRV-Q26 (a)), after the events of the
    /// command that explored tiles for it: the tiles whose sight changed with their views, the
    /// heroes with their types, the objects and empty boats it newly sees and its views of the
    /// towns it newly explored, each put in its place in the view or replacing the one there.
    pub fn reveal(&mut self, reveal: &GameReveal) {
        let GameReveal {
            adventure,
            heroes,
            towns,
            garrisons,
            lost,
        } = reveal;
        self.adventure.reveal(adventure);
        for info in heroes {
            put(&mut self.heroes, info.clone(), |info| info.id);
        }
        for view in towns {
            put(&mut self.towns, view.clone(), |view| view.town);
        }
        for view in garrisons {
            put_garrison(&mut self.garrisons, view.clone());
        }
        self.lose(lost);
    }

    /// Drops what the viewer no longer sees (E09 T69b, TWN-COV-001: a Cover of Darkness's hide;
    /// [`LostView`]), after the reveal's tiles took their views: a lost tile as one never
    /// explored. What it learned by visits stays.
    fn lose(&mut self, lost: &LostView) {
        let LostView {
            heroes,
            objects,
            boats,
            towns,
            garrisons,
        } = lost;
        for &hero in heroes {
            self.remove_hero(hero);
        }
        let adventure = &mut self.adventure;
        adventure.objects.retain(|object| {
            !objects
                .iter()
                .any(|at| (object.object_type, object.anchor) == (at.object_type, at.anchor))
        });
        adventure.boats.retain(|boat| !boats.contains(&boat.tile));
        self.towns.retain(|view| !towns.contains(&view.town));
        self.garrisons.retain(|view| {
            !garrisons
                .iter()
                .any(|at| (view.object_type, view.anchor) == (at.object_type, at.anchor))
        });
    }

    /// Whether `player`'s turn is running.
    fn acting(&self, player: u8) -> bool {
        self.players
            .get(usize::from(player))
            .is_some_and(|view| view.acting)
    }

    /// Whether `player` is of the viewer's team, the viewer itself too (GAM-TEM-001).
    fn is_ally(&self, player: u8) -> bool {
        let team = |player: u8| self.players.get(usize::from(player)).map(|view| view.team);
        team(player) == team(self.viewer)
    }

    /// Whether `player` is defeated (E10 T4, GAM-END-003).
    fn is_defeated(&self, player: u8) -> bool {
        self.players
            .get(usize::from(player))
            .is_some_and(|view| view.defeated.is_some())
    }

    /// Sets whether `player`'s turn is running.
    fn set_acting(&mut self, player: u8, acting: bool) {
        if let Some(view) = self.players.get_mut(usize::from(player)) {
            view.acting = acting;
        }
    }

    /// A player's turn started: the first of its group's ends the group before (each of whose
    /// players had ended its turn).
    fn start_turn(&mut self, player: u8) {
        if !self.turn_group.iter().any(|&p| self.acting(p)) {
            self.turn_group.clear();
        }
        if !self.turn_group.contains(&player) {
            self.turn_group.push(player);
        }
        self.set_acting(player, true);
    }

    /// A hero left the viewer's sight or the map.
    fn remove_hero(&mut self, hero: u16) {
        self.adventure.heroes.retain(|seen| seen.id != hero);
        // E09 T28a, T28b2: a garrison hero leaves the game at its town's capture (`TWN-QUIRK-11`)
        // or by its siege.
        self.adventure
            .garrison_heroes
            .retain(|held| held.id != hero);
        self.heroes.retain(|info| info.id != hero);
    }

    /// `hero` stands on `to` now, or went out of the viewer's sight.
    fn hero_at(&mut self, hero: u16, to: Option<Pos>) {
        match to {
            Some(to) => {
                if let Some(seen) = self.adventure.hero_mut(hero) {
                    seen.pos = to;
                }
            }
            None => self.remove_hero(hero),
        }
    }

    /// A hired hero came onto the map (E09 T38a1, TWN-TAV-003): `seen` with its type among the
    /// heroes, in id order; with `view`, the owner's tavern slot's view it was hired from, the
    /// owner's own view of it (its army, formation and tactics flag, its details but what its
    /// [`HiredPart`]s tell, its points none until told).
    fn hire(&mut self, mut seen: MapHero, hero_type: u16, view: Option<TavernHero>) {
        let id = seen.id;
        let details = view.map(|view| {
            let TavernHero {
                hero,
                army,
                skills,
                artifacts,
            } = view;
            seen.own = Some(OwnMapHero {
                army,
                movement: 0,
                max_movement: 0,
                can_move: false,
                formation: hero.formation,
                tactics: hero.tactics,
                marks: Vec::new(),
                bonuses: Bonuses {
                    morale: 0,
                    luck: 0,
                    once: Vec::new(),
                },
                timed: Vec::new(),
                spells: DaySpells::default(),
                patrol: None,
            });
            let mut details = HeroDetails {
                hero_type,
                level: hero.level,
                experience: hero.experience,
                offered: OfferLevels {
                    wisdom: 0,
                    school: 0,
                },
                primary: hero.primary,
                skills,
                worn: Vec::new(),
                backpack: Vec::new(),
                spells: Vec::new(),
                mana: hero.mana,
            };
            // The worn ones by position (the positions after the last told by its parts), then
            // the backpack's first places in order.
            for (place, artifact) in artifacts {
                put_artifact(&mut details, place, artifact);
            }
            details
        });
        let heroes = &mut self.adventure.heroes;
        let at = heroes.partition_point(|h| h.id < id);
        heroes.insert(at, seen);
        let at = self.heroes.partition_point(|h| h.id < id);
        self.heroes.insert(
            at,
            HeroInfo {
                id,
                hero_type,
                details,
                // Another player's hero's view comes after the command's events (`HeroGlanced`).
                quick: None,
                // A hero's facts are the engine's (GAM-HER-004): a hired or freed hero's come
                // with the command's `GameFacts` (E24 M8 T3c, [`Self::facts_told`]).
                facts: None,
            },
        );
    }

    /// Adds a part of a freed prisoner's view after the ones before it (`PrisonerPartSeen`, E08
    /// T141a): a stack to its owner's army, a skill to its details' skills, an artifact at its
    /// place as a hire's view's ([`Self::hire`]).
    fn see_freed(&mut self, hero: u16, part: TavernPart) {
        match part {
            TavernPart::Stack { stack } => {
                if let Some(own) = self.own_mut(hero) {
                    own.army.push(stack);
                }
            }
            TavernPart::Skill { skill } => {
                if let Some(details) = self.details_mut(hero) {
                    details.skills.push(skill);
                }
            }
            TavernPart::Artifact { place, artifact } => {
                if let Some(details) = self.details_mut(hero) {
                    put_artifact(details, place, artifact);
                }
            }
        }
    }

    /// The details of the viewer's hero `hero`.
    fn details_mut(&mut self, hero: u16) -> Option<&mut HeroDetails> {
        self.heroes
            .iter_mut()
            .find(|info| info.id == hero)
            .and_then(|info| info.details.as_mut())
    }

    /// What the viewer sees of its hero `hero` on the map beyond the others' view, since E09 T28a
    /// or in a town's garrison.
    fn own_mut(&mut self, hero: u16) -> Option<&mut OwnMapHero> {
        let held = self.adventure.garrison_heroes.iter().any(|g| g.id == hero);
        if held {
            return self
                .adventure
                .garrison_heroes
                .iter_mut()
                .find(|g| g.id == hero)
                .map(|g| &mut g.own);
        }
        self.adventure
            .hero_mut(hero)
            .and_then(|seen| seen.own.as_mut())
    }

    /// The view of the town `town`.
    fn town_mut(&mut self, town: u16) -> Option<&mut Town> {
        self.towns.iter_mut().find(|view| view.town == town)
    }

    /// A stack of an army dialog's group at its opening: the first opens it, for its hero
    /// (after a Leave Guards dialog's opening, its guards).
    fn open_group(&mut self, hero: u16, stack: ArmyStack) {
        match &mut self.decision {
            Some(Decision::ArmyDialog {
                hero: open,
                group,
                mine: _,
            }) if *open == hero => set_slot(group, stack.slot, Some(stack)),
            _ => {
                self.decision = Some(Decision::ArmyDialog {
                    hero,
                    group: alloc::vec![stack],
                    mine: None,
                });
            }
        }
    }

    /// E10 T3b1 (GAM-TEM-003): a meeting with an ally's hero (`decision`, the one that ends) ends
    /// the viewer's view of its details, at its close or the game's end (E16 M7 T1, the review),
    /// and since v133 of its facts (E24 M6 T4b3a); its army stays, as every ally's hero's (v91,
    /// GAM-TEM-004).
    fn forget_met(&mut self, decision: Option<&Decision>) {
        if let Some(&Decision::Meeting { heroes: [_, met] }) = decision
            && self.own_mut(met).is_none()
        {
            self.forget(met);
        }
    }

    /// The viewer's trade ended (v161, GAM-TEM-005), at its close or the game's end: the visited
    /// hero's owner sees the visitor whole no more (the visitor's owner's view of the visited hero
    /// is its decision's).
    fn close_trade(&mut self) {
        let trade = self.trade.take();
        if let Some(trade) = trade.filter(|trade| trade.players[1] == self.viewer) {
            self.forget(trade.heroes[0]);
        }
    }

    /// The details and the facts of the ally's hero `met` seen no more ([`Self::forget_met`]; since
    /// v161 the visitor's at a trade's end, GAM-TEM-005).
    fn forget(&mut self, met: u16) {
        for info in self.heroes.iter_mut().filter(|info| info.id == met) {
            info.details = None;
            info.facts = None;
        }
    }

    /// The viewer's decision closed: a Leave Guards dialog's group stays on its mine as its
    /// guards (GAM-DEC-004 amended, ADV-MIN-002), which the owner's team sees by slot; their hint
    /// is a `GuardsChanged`'s, before or after.
    fn close_decision(&mut self) {
        let decision = self.decision.take();
        self.forget_met(decision.as_ref());
        let Some(Decision::ArmyDialog {
            hero: _,
            group,
            mine: Some(mine),
        }) = decision
        else {
            return;
        };
        if let Some(object) = self.adventure.object_mut(mine) {
            match &mut object.guards {
                Some(guards) => guards.army = Some(group),
                None if !group.is_empty() => {
                    object.guards = Some(Guards {
                        creature: None,
                        count_word: 0,
                        army: Some(group),
                    });
                }
                None => {}
            }
        }
    }

    /// A part of the meeting's ally's hero after the ones before it (`MeetingPartSeen`, E10 T3b1,
    /// GAM-TEM-003): the head makes its details and an empty army, a stack goes to its army, a
    /// skill, an artifact at its place and a spell to its details.
    fn see_met(&mut self, hero: u16, part: MeetingPart) {
        let Some(info) = self.heroes.iter_mut().find(|info| info.id == hero) else {
            return;
        };
        match part {
            MeetingPart::Head {
                level,
                experience,
                primary,
                mana,
                offered,
                positions,
            } => {
                info.details = Some(HeroDetails {
                    hero_type: info.hero_type,
                    level,
                    experience,
                    offered,
                    primary,
                    skills: Vec::new(),
                    worn: alloc::vec![None; usize::from(positions)],
                    backpack: Vec::new(),
                    spells: Vec::new(),
                    mana,
                });
                // Since v146 the army is the ally's hero's quick view's (GAM-TEM-004).
                (info.quick.iter_mut()).for_each(|quick| quick.army = Some(Vec::new()));
            }
            MeetingPart::Stack { stack } => (info.quick.iter_mut())
                .filter_map(|quick| quick.army.as_mut())
                .for_each(|army| set_slot(army, stack.slot, Some(stack))),
            MeetingPart::Skill { skill } => info
                .details
                .iter_mut()
                .for_each(|details| details.skills.push(skill)),
            MeetingPart::Artifact { place, artifact } => info
                .details
                .iter_mut()
                .for_each(|details| put_artifact(details, place, artifact)),
            MeetingPart::Spell { spell } => info
                .details
                .iter_mut()
                .for_each(|details| details.spells.push(spell)),
        }
    }

    /// A slot of an army changed: since E10 T3b1 the meeting's ally's hero's too (its army in
    /// the viewer's [`HeroInfo`], GAM-TEM-003).
    fn set_stack(&mut self, at: ArmySlot, stack: Option<ArmyStack>) {
        let ArmySlot { army, slot } = at;
        let held = match army {
            ArmyRef::Hero { hero } if self.own_mut(hero).is_none() => self
                .heroes
                .iter_mut()
                .find(|info| info.id == hero)
                .and_then(|info| info.quick.as_mut())
                .and_then(|quick| quick.army.as_mut()),
            ArmyRef::Hero { hero } => self.own_mut(hero).map(|own| &mut own.army),
            ArmyRef::Group {} => match &mut self.decision {
                Some(Decision::ArmyDialog { group, .. }) => Some(group),
                _ => None,
            },
            ArmyRef::Garrison { town } => self
                .town_mut(town)
                .and_then(|view| view.garrison.army.as_mut()),
            // E08 T114a2: the open exchange's garrison (its stacks at the opening, then its
            // commands' changes); every viewer's view of it (`garrisons`) changes by its
            // `GarrisonChanged` (E08 T114b).
            ArmyRef::MapGarrison {} => match &mut self.decision {
                Some(Decision::Exchange { army, .. }) => Some(army),
                _ => None,
            },
        };
        if let Some(held) = held {
            set_slot(held, slot, stack);
        }
    }
}

/// Sets an army's slot: its stacks stay in slot order.
fn set_slot(army: &mut Vec<ArmyStack>, slot: u8, stack: Option<ArmyStack>) {
    army.retain(|held| held.slot != slot);
    if let Some(stack) = stack {
        let at = army.partition_point(|held| held.slot < slot);
        army.insert(at, ArmyStack { slot, ..stack });
    }
}

/// The way a step from `from` to its neighbour `to` faces (ADV-MOV-017), an index into
/// [`DIRECTIONS`]; none for no step.
fn step_facing(from: Pos, to: Pos) -> Option<u8> {
    let after = |at: u16, step: i8| i32::from(at) + i32::from(step);
    (0_u8..)
        .zip(DIRECTIONS)
        .find(|&(_, (x, y))| (after(from.x, x), after(from.y, y)) == (to.x.into(), to.y.into()))
        .map(|(facing, _)| facing)
}

/// Puts `item` into `list`, ordered by `key`: in its place, or in place of the one with its key.
fn put<T>(list: &mut Vec<T>, item: T, key: impl Fn(&T) -> u16) {
    match list.binary_search_by_key(&key(&item), &key) {
        Ok(at) => list[at] = item,
        Err(at) => list.insert(at, item),
    }
}

/// Puts the map garrison `view` in its place among `list`, in their places' order
/// ([`MapGarrison::place`]), replacing the one there.
fn put_garrison(list: &mut Vec<MapGarrison>, view: MapGarrison) {
    match list.binary_search_by_key(&view.place(), MapGarrison::place) {
        Ok(at) => list[at] = view,
        Err(at) => list.insert(at, view),
    }
}

/// Puts a view's artifact at its place in `details` (a hire's, E09 T38a1; a freed prisoner's, E08
/// T141a): a worn one at its position (the worn list grown to it), a backpack's after the ones
/// before it.
fn put_artifact(details: &mut HeroDetails, place: ArtifactPlace, artifact: Artifact) {
    match place {
        ArtifactPlace::Worn { position } => {
            let at = usize::from(position);
            let len = details.worn.len().max(at + 1);
            details.worn.resize(len, None);
            details.worn[at] = Some(artifact);
        }
        ArtifactPlace::Backpack { index: _ } => details.backpack.push(artifact),
    }
}

impl TavernHero {
    /// Adds a part of its view after the ones before it (`TavernPartSeen`, E09 T37a): to the list
    /// of its kind.
    pub(crate) fn see(&mut self, part: TavernPart) {
        match part {
            TavernPart::Stack { stack } => self.army.push(stack),
            TavernPart::Skill { skill } => self.skills.push(skill),
            TavernPart::Artifact { place, artifact } => self.artifacts.push((place, artifact)),
        }
    }
}

impl HeroQuickView {
    /// Adds a stack as the viewer's level shows it, after the ones before it
    /// (`HeroStackGlanced`, v146): to the army by slot too, with its slot and count, for a viewer
    /// that sees it so.
    fn see(&mut self, stack: GarrisonStack, slot: Option<u8>) {
        self.stacks.push(stack);
        if let (Some(army), Some(slot)) = (self.army.as_mut(), slot) {
            army.push(ArmyStack {
                slot,
                creature: stack.creature,
                count: stack.count.unwrap_or_default(),
            });
        }
    }
}

impl Garrison {
    /// Adds a stack as the viewer's level shows it, after the ones before it (a town's
    /// `TownStackSeen`, a map garrison's `GarrisonStackSeen`): to the garrison by slot too, with
    /// its slot and count, for a viewer that sees it so.
    fn see(&mut self, stack: GarrisonStack, slot: Option<u8>) {
        self.stacks.push(stack);
        if let (Some(army), Some(slot)) = (self.army.as_mut(), slot) {
            army.push(ArmyStack {
                slot,
                creature: stack.creature,
                count: stack.count.unwrap_or_default(),
            });
        }
    }
}

impl Adventure {
    /// Folds the adventure map's part of a reveal ([`GameObservation::reveal`]).
    fn reveal(&mut self, reveal: &AdventureReveal) {
        let AdventureReveal {
            // The view's own viewer.
            viewer: _,
            palette,
            areas,
            heroes,
            objects,
            boats,
            // Their views are the game's part's.
            towns: _,
            pictures,
        } = reveal;
        if !areas.is_empty() {
            let mut views: Vec<Tile> = (0..self.tiles.len())
                .map(|i| self.tile(i).copied().unwrap_or(Tile::Hidden {}))
                .collect();
            // E24 M8 T2b2: each tile's picture as told; a tile newly shown takes the reveal's
            // next, one hidden again loses its own.
            let mut drawn = self.pictures.unpacked(&views);
            let mut told = pictures.told();
            for (pos, &RevealedView { explored, view }) in revealed(palette, areas) {
                // A tile off the map is no tile of the view.
                let Some((held, picture)) = self
                    .index(pos)
                    .and_then(|i| views.get_mut(i).zip(drawn.get_mut(i)))
                else {
                    continue;
                };
                let hidden = matches!(view, Tile::Hidden {});
                if hidden {
                    *picture = None;
                } else if matches!(held, Tile::Hidden {}) {
                    *picture = told.next().flatten();
                }
                *held = view;
                let fringe = !explored && !matches!(view, Tile::Hidden {});
                // In 64 bits: a hostile view's sides overflow a 32-bit `usize` (a wasm client).
                let row = u64::from(pos.level) * u64::from(self.height) + u64::from(pos.y);
                let word = row * u64::from(self.stride) + u64::from(pos.x / 64);
                let word = usize::try_from(word).ok();
                let bit = 1_u64 << (pos.x % 64);
                for (plane, on) in [(&mut self.explored, explored), (&mut self.fringe, fringe)] {
                    let held = word.and_then(|word| plane.get_mut(word));
                    held.into_iter().for_each(|WireU64(w)| {
                        *w = if on { *w | bit } else { *w & !bit };
                    });
                }
            }
            (self.palette, self.tiles) = pack(&views);
            (self.pictures.palette, self.pictures.tiles) = pack_pictures(
                views
                    .iter()
                    .zip(drawn)
                    .filter(|(view, _)| !matches!(view, Tile::Hidden {}))
                    .map(|(_, picture)| picture),
            );
        }
        self.pictures.add(pictures);
        for hero in heroes {
            put(&mut self.heroes, hero.clone(), |hero| hero.id);
        }
        // An object the events told already is replaced by its view now.
        self.objects
            .retain(|held| !objects.iter().any(|o| o.place() == held.place()));
        for object in objects {
            self.add_object(object.clone());
        }
        for &boat in boats {
            self.add_boat(boat);
        }
    }

    /// An object came into view, in its place ([`Object::place`]).
    fn add_object(&mut self, object: Object) {
        let at = self
            .objects
            .partition_point(|held| held.place() <= object.place());
        self.objects.insert(at, object);
    }

    /// The hero `hero` as the viewer sees it.
    fn hero_mut(&mut self, hero: u16) -> Option<&mut MapHero> {
        self.heroes.iter_mut().find(|seen| seen.id == hero)
    }

    /// The object `at` as the viewer sees it.
    fn object_mut(&mut self, at: ObjectRef) -> Option<&mut Object> {
        self.objects.iter_mut().find(|object| is(object, at))
    }

    /// An empty boat came into view, in tile order.
    fn add_boat(&mut self, boat: Boat) {
        let key = |b: &Boat| (b.tile.level, b.tile.y, b.tile.x);
        self.boats.retain(|empty| empty.tile != boat.tile);
        let at = self.boats.partition_point(|empty| key(empty) < key(&boat));
        self.boats.insert(at, boat);
    }

    /// A part of what the viewer learned of the object of type `object_type` on `anchor` (E10
    /// T3b2, v91; ADV-VIS-006): its entry set to the part, or a price's entry added to the price
    /// it holds (an entry of that resource replaced). A new entry goes last: the observation's
    /// order is the map's, which the fold does not know (`docs/06-security.md`): in the order it learns them.
    fn learn(&mut self, object_type: u16, anchor: Pos, part: KnownPart) {
        let at = self
            .known
            .iter()
            .position(|held| (held.object_type, held.anchor) == (object_type, anchor));
        let known = match (part, at.map(|i| &mut self.known[i].known)) {
            (KnownPart::Price { entry: Some(entry) }, Some(Known::Price { price })) => {
                match price
                    .iter_mut()
                    .find(|held| held.resource == entry.resource)
                {
                    Some(held) => *held = entry,
                    None => price.push(entry),
                }
                return;
            }
            (KnownPart::Price { entry }, _) => Known::Price {
                price: entry.into_iter().collect(),
            },
            (KnownPart::Spell { spell }, _) => Known::Spell { spell },
            (KnownPart::Skill { skill }, _) => Known::Skill { skill },
            (KnownPart::Emptied { emptied }, _) => Known::Emptied { emptied },
            (KnownPart::Visited, _) => Known::Visited,
            (KnownPart::Seer { seer }, _) => Known::Seer { seer },
            (KnownPart::Offered { skill }, Some(Known::Skills { skills })) => {
                if !skills.contains(&skill) {
                    skills.push(skill);
                }
                return;
            }
            (KnownPart::Offered { skill }, _) => Known::Skills {
                skills: alloc::vec![skill],
            },
        };
        match at {
            Some(i) => self.known[i].known = known,
            None => self.known.push(KnownObject {
                object_type,
                anchor,
                known,
            }),
        }
    }

    /// An object left the map (ADV-OBJ-005): what the viewer knew of it goes, and the seen tiles
    /// it covered that no other object it sees covers become free (an object covering a seen tile
    /// is seen, ADV-FOG-004).
    fn remove_object(&mut self, at: ObjectRef) {
        let Some(index) = self.objects.iter().position(|object| is(object, at)) else {
            return;
        };
        let removed = self.objects.remove(index);
        self.known
            .retain(|known| (known.object_type, known.anchor) != (at.object_type, at.anchor));
        self.retile(
            removed.anchor,
            removed.blocked.0 | removed.visitable.0,
            |objects, pos, blocked, visitable| {
                *blocked &= objects.iter().any(|o| covers(o.anchor, o.blocked.0, pos));
                *visitable &= objects.iter().any(|o| covers(o.anchor, o.visitable.0, pos));
            },
        );
    }

    /// A creature month's monster came onto the map (ADV-MON-014): an object in its place, its
    /// tile blocked and visited from.
    fn add_monster(&mut self, at: ObjectRef, monster: Monster) {
        self.add_object(Object {
            object_type: at.object_type,
            anchor: at.anchor,
            blocked: WireU64(ONE_TILE),
            visitable: WireU64(ONE_TILE),
            drawn: WireU64(0),
            monster: Some(monster),
            owner: None,
            production: None,
            guards: None,
            visited: false,
            boat_tile: None,
            artifact: None,
            town: None,
        });
        self.retile(at.anchor, ONE_TILE, |_, _, blocked, visitable| {
            *blocked = true;
            *visitable = true;
        });
    }

    /// A dig's Hole came onto the map (TWN-DIG-001, E09 T82): an object in its place drawn on its
    /// one tile, which holds a hole from now on (no landing onto it, ADV-SEA-003).
    fn add_hole(&mut self, at: ObjectRef) {
        self.add_object(Object {
            object_type: at.object_type,
            anchor: at.anchor,
            blocked: WireU64(0),
            visitable: WireU64(0),
            drawn: WireU64(ONE_TILE),
            monster: None,
            owner: None,
            production: None,
            guards: None,
            visited: false,
            boat_tile: None,
            artifact: None,
            town: None,
        });
        let mut tiles: Vec<Tile> = (0..self.tiles.len())
            .map(|i| self.tile(i).copied().unwrap_or(Tile::Hidden {}))
            .collect();
        if let Some(Tile::Seen { hole, .. }) = self.index(at.anchor).and_then(|i| tiles.get_mut(i))
        {
            *hole = true;
        }
        (self.palette, self.tiles) = pack(&tiles);
    }

    /// Changes the objects' flags of the seen tiles of `mask` anchored at `anchor` by `change`,
    /// then packs the palette anew, in the order the tiles first use its views.
    fn retile(
        &mut self,
        anchor: Pos,
        mask: u64,
        change: impl Fn(&[Object], Pos, &mut bool, &mut bool),
    ) {
        let mut tiles: Vec<Tile> = (0..self.tiles.len())
            .map(|i| self.tile(i).copied().unwrap_or(Tile::Hidden {}))
            .collect();
        for bit in (0..MASK_COLUMNS * MASK_ROWS).filter(|bit| mask >> bit & 1 == 1) {
            // A tile left of the map's first column or above its first row wraps beyond its
            // last: off the map.
            let pos = Pos {
                x: anchor.x.wrapping_sub(bit % MASK_COLUMNS),
                y: anchor.y.wrapping_sub(bit / MASK_COLUMNS),
                level: anchor.level,
            };
            if let Some(Tile::Seen {
                blocked, visitable, ..
            }) = self.index(pos).and_then(|i| tiles.get_mut(i))
            {
                change(&self.objects, pos, blocked, visitable);
            }
        }
        (self.palette, self.tiles) = pack(&tiles);
    }

    /// The index of the tile `pos` in tile order; none off the map, or beyond a `usize`.
    fn index(&self, pos: Pos) -> Option<usize> {
        (pos.x < self.width && pos.y < self.height && pos.level < self.levels)
            .then(|| {
                // In 64 bits, as the planes' words (`reveal`).
                (u64::from(pos.level) * u64::from(self.height) + u64::from(pos.y))
                    * u64::from(self.width)
                    + u64::from(pos.x)
            })
            .and_then(|i| usize::try_from(i).ok())
    }
}

/// The tiles of a reveal's areas whose sight changed, each with its view: an index beyond the
/// palette names none, a tile beyond the sides a position can hold is none.
pub(crate) fn revealed<'a>(
    palette: &'a [RevealedView],
    areas: &'a [RevealedArea],
) -> impl Iterator<Item = (Pos, &'a RevealedView)> + 'a {
    areas
        .iter()
        .filter(|area| area.width > 0)
        .flat_map(move |area| {
            let width = usize::from(area.width);
            area.tiles.iter().enumerate().filter_map(move |(i, &n)| {
                let at = usize::try_from(n).ok().and_then(|n| n.checked_sub(1));
                let view = at.and_then(|at| palette.get(at))?;
                let x = u16::try_from(usize::from(area.corner.x) + i % width).ok()?;
                let y = u16::try_from(usize::from(area.corner.y) + i / width).ok()?;
                let level = area.corner.level;
                Some((Pos { x, y, level }, view))
            })
        })
}

/// Whether `object` is the one named `at`.
fn is(object: &Object, at: ObjectRef) -> bool {
    object.object_type == at.object_type && object.anchor == at.anchor
}

/// Whether the mask `mask` anchored at `anchor` covers the tile `pos` ([`Object::blocked`]'s
/// layout: bit `row × 8 + column` the tile `column` columns left of and `row` rows above the
/// anchor).
fn covers(anchor: Pos, mask: u64, pos: Pos) -> bool {
    let (column, row) = (anchor.x.wrapping_sub(pos.x), anchor.y.wrapping_sub(pos.y));
    pos.level == anchor.level
        && column < MASK_COLUMNS
        && row < MASK_ROWS
        && mask >> (row * MASK_COLUMNS + column) & 1 == 1
}

/// The tiles' views as a palette in first-use order and an index per tile ([`Adventure::tiles`]).
/// The pictures of a view's shown tiles in tile order as [`Pictures`] packs them (E24 M8 T2b2):
/// their distinct pictures in first use, each tile's place there from 1 (0 none), the trailing
/// ones without a picture left out. The session packs a snapshot's so too, and since E12 T34b a
/// world view's ground and pictures (`super::WorldView`).
pub(crate) fn pack_pictures<T: Ord + Copy>(
    pictures: impl IntoIterator<Item = Option<T>>,
) -> (Vec<T>, Vec<u32>) {
    let mut index = BTreeMap::new();
    let mut palette = Vec::new();
    let mut tiles: Vec<u32> = pictures
        .into_iter()
        .map(|picture| {
            picture.map_or(0, |picture| {
                *index.entry(picture).or_insert_with(|| {
                    palette.push(picture);
                    // At most one per tile, which a map's `u16` sides and `u8` levels bound.
                    u32::try_from(palette.len()).unwrap_or(u32::MAX)
                })
            })
        })
        .collect();
    let told = tiles
        .iter()
        .rposition(|&n| n != 0)
        .map_or(0, |last| last + 1);
    tiles.truncate(told);
    (palette, tiles)
}

impl Adventure {
    /// Each tile's pictures as the view was told them (E24 M8 T2b3a: what a client draws), in
    /// tile order: a shown tile's ([`Pictures::tiles`] in turn), none for a hidden one or one
    /// past the told.
    #[must_use]
    pub fn tile_pictures(&self) -> Vec<Option<TilePicture>> {
        let count = self.tiles.len();
        let views: Vec<Tile> = (0..count)
            .map(|i| self.tile(i).copied().unwrap_or(Tile::Hidden {}))
            .collect();
        self.pictures.unpacked(&views)
    }
}

impl Pictures {
    /// Each tile's picture as these pictures tell it for a view whose tiles are `views`: the
    /// shown tiles take [`Self::tiles`]' in tile order, past its end none.
    fn unpacked(&self, views: &[Tile]) -> Vec<Option<TilePicture>> {
        let mut told = self.told();
        views
            .iter()
            .map(|view| {
                if matches!(view, Tile::Hidden {}) {
                    None
                } else {
                    told.next().flatten()
                }
            })
            .collect()
    }

    /// [`Self::tiles`]' pictures in their order (an index past the palette is none).
    fn told(&self) -> impl Iterator<Item = Option<TilePicture>> + '_ {
        self.tiles.iter().map(|&n| {
            let at = usize::try_from(n).ok().and_then(|n| n.checked_sub(1));
            at.and_then(|at| self.palette.get(at)).copied()
        })
    }

    /// Adds a reveal's templates (numbered on after these) and objects, each at its place
    /// ([`Pictures::places`]: the map's order among them, E24 M8 T2b3b1); one without a place, or
    /// with one past the objects held, after them.
    fn add(&mut self, revealed: &Self) {
        self.templates.extend(revealed.templates.iter().cloned());
        let mut places = revealed.places.iter();
        for &object in &revealed.objects {
            let held = self.objects.len();
            let at = places.next().map_or(held, |&place| {
                usize::try_from(place).map_or(held, |place| place.min(held))
            });
            self.objects.insert(at, object);
        }
    }
}

fn pack(tiles: &[Tile]) -> (Vec<Tile>, Vec<u32>) {
    let mut index = BTreeMap::new();
    let mut palette = Vec::new();
    let packed = tiles
        .iter()
        .map(|&view| {
            *index.entry(view).or_insert_with(|| {
                // Below the tile count, which a map's `u16` sides and `u8` levels bound.
                let next = u32::try_from(palette.len()).unwrap_or(u32::MAX);
                palette.push(view);
                next
            })
        })
        .collect();
    (palette, packed)
}

impl HeroDetails {
    /// Folds a change of the hero's details, as `h3_heroes` applies it but for what the rules
    /// derive (SRV-Q27 (2)): where an added artifact lands, a gain's cap (the experience's level
    /// limit, the primary skills' most), a placed Titan's Thunder's Spell Book.
    fn fold(&mut self, change: HeroChange) {
        match change {
            HeroChange::GainExperience { amount } => {
                self.experience = self.experience.saturating_add(amount);
            }
            HeroChange::SetSpellPoints { points } => self.mana = points,
            // Where it lands is the rules': the hero's details come with the command's
            // `GameDetails` (E24 M8 T3e1, [`GameObservation::details_told`]).
            HeroChange::AddArtifact { artifact: _ } => {}
            HeroChange::RemoveArtifact { place } => self.remove_artifact(place),
            HeroChange::PlaceArtifact { artifact, at } => self.place_artifact(artifact, at),
            HeroChange::LearnSpell { spell } => self.spells.push(spell),
            HeroChange::GainLevel {
                primary,
                learned,
                offered,
            } => {
                let level = self.level.saturating_add(1);
                self.gain_level(level, primary, learned);
                self.offered = offered;
            }
            HeroChange::GainPrimary { primary } => {
                for (base, gain) in self.primary.iter_mut().zip(primary) {
                    *base = base.saturating_add(gain);
                }
            }
            HeroChange::RaiseSkill { skill, level } => {
                match self.skills.iter_mut().find(|known| known.skill == skill) {
                    Some(known) => known.level = known.level.max(level),
                    None => self.skills.push(SkillLevel { skill, level }),
                }
            }
        }
    }

    /// The hero gained its level `level`: one more of `primary`, the skill learned (a known one a
    /// level up, a new one at Basic after the others). The levels at which Wisdom and a school
    /// were last offered are a [`HeroChange::GainLevel`]'s only.
    fn gain_level(&mut self, level: u8, primary: PrimarySkill, skill: Option<u16>) {
        self.level = level;
        let [attack, defense, power, knowledge] = &mut self.primary;
        let base = match primary {
            PrimarySkill::Attack => attack,
            PrimarySkill::Defense => defense,
            PrimarySkill::Power => power,
            PrimarySkill::Knowledge => knowledge,
        };
        *base = base.saturating_add(1);
        if let Some(skill) = skill {
            match self.skills.iter_mut().find(|known| known.skill == skill) {
                Some(known) => known.level = known.level.saturating_add(1),
                None => self.skills.push(SkillLevel { skill, level: 1 }),
            }
        }
    }

    /// The artifact at `place` left: a position is left empty, the backpack's later artifacts
    /// move up.
    fn remove_artifact(&mut self, place: ArtifactPlace) {
        match place {
            ArtifactPlace::Worn { position } => {
                if let Some(worn) = self.worn.get_mut(usize::from(position)) {
                    *worn = None;
                }
            }
            ArtifactPlace::Backpack { index } => {
                let index = usize::from(index);
                if index < self.backpack.len() {
                    self.backpack.remove(index);
                }
            }
        }
    }

    /// A part of a hired hero's details its tavern slot's view did not show (`HiredPartSeen`, E09
    /// T38a1), after the ones before it: the offered levels and the worn positions' count (the
    /// positions the view named kept), a backpack's artifact after the others, a learned spell;
    /// its patrol is no detail.
    fn see(&mut self, part: HiredPart) {
        match part {
            HiredPart::Details { offered, positions } => {
                self.offered = offered;
                self.worn.resize(usize::from(positions), None);
            }
            HiredPart::Carried { artifact } => self.backpack.push(artifact),
            HiredPart::Spell { spell } => self.spells.push(spell),
            HiredPart::Patrol { .. } => {}
        }
    }

    /// `artifact` was put at `place`: worn there, or inserted into the backpack there.
    fn place_artifact(&mut self, artifact: Artifact, place: ArtifactPlace) {
        match place {
            ArtifactPlace::Worn { position } => {
                if let Some(worn) = self.worn.get_mut(usize::from(position)) {
                    *worn = Some(artifact);
                }
            }
            ArtifactPlace::Backpack { index } => {
                let index = usize::from(index).min(self.backpack.len());
                self.backpack.insert(index, artifact);
            }
        }
    }
}
