//! The game's day advance (ADR-0017 point 3; E08 T85b, increment 9's design note §14; survey
//! `E08-economy.md` §7.2 to §7.4, §8, §12, the original's `new_day` 0x4C7FE0): the calendar, the
//! week's and the month's steps on their first days (the towns' growth since E09 T26a1), the
//! month's kind, the players' income and the heroes' spell points, then the adventure's
//! start-of-day step. Day 1 runs none of it: the build calls the adventure's start-of-day step
//! only (the original's start runs no new day, survey §7.1). At each player's turn start, the
//! map's timed events (GAM-CAL-004; survey §7.5, §11), day 1's too.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::{CreatureTypeId, ResourceId};
use h3_contracts::PlayerId;
use h3_kernel::{CanonicalHash, Rng, StateHasher, StreamId};
use h3_towns::WeekKind;

use super::{GameState, income};
use crate::command::{AdventureSink, GameEvent, Sink};
use crate::{GameRuleset, town};

/// A month's kind (GAM-CAL-003, E08 T85b; survey `E08-economy.md` §7.4): drawn on each month's
/// first day after the first (day 29, 57, …); the first month is a normal one. Public, as the
/// original's month's message (`docs/06-security.md`). What the kinds do to the towns' growth is
/// E09's; a creature's month adds its monsters to the map (ADV-MON-014).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MonthKind {
    /// A normal month (the original's draw of 1 to 5 of 10).
    #[default]
    Normal,
    /// The month of a creature (6 to 9), drawn among the part's months' creatures.
    Creature(CreatureTypeId),
    /// The Plague (10).
    Plague,
}

impl CanonicalHash for MonthKind {
    /// 0 a normal month, 1 a creature's with its id, 2 the Plague.
    fn hash_into(&self, h: &mut StateHasher) {
        match self {
            Self::Normal => h.write_u8(0),
            Self::Creature(creature) => {
                h.write_u8(1);
                creature.hash_into(h);
            }
            Self::Plague => h.write_u8(2),
        }
    }
}

/// How many names a normal week has (GAM-CAL-005: ArrayTxt's records 43 to 57, `week_name_draw`
/// 0x4C87A6 `random_between(0, 14)`).
const WEEK_NAMES: u32 = 15;
/// How many names a normal month has (ArrayTxt's records 32 to 41, `month_name_draw` 0x4C8FCC
/// `random_between(0, 9)`).
const MONTH_NAMES: u32 = 10;

/// The names of a normal month and a normal week in one byte (GAM-CAL-005): the month's in its high
/// four bits, the week's in its low ones, [`UNNAMED`] none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Names(u8);

/// No name, past both lists.
const UNNAMED: u8 = 0xF;

impl Default for Names {
    /// None: another kind, or none drawn yet.
    fn default() -> Self {
        Self(UNNAMED << 4 | UNNAMED)
    }
}

impl Names {
    /// The month's.
    pub(super) fn month(self) -> Option<u8> {
        Some(self.0 >> 4).filter(|&name| name != UNNAMED)
    }

    /// The week's.
    pub(super) fn week(self) -> Option<u8> {
        Some(self.0 & UNNAMED).filter(|&name| name != UNNAMED)
    }

    /// These with the month's `name`.
    fn with_month(self, name: Option<u8>) -> Self {
        Self(name.unwrap_or(UNNAMED) << 4 | self.0 & UNNAMED)
    }

    /// These with the week's `name`.
    fn with_week(self, name: Option<u8>) -> Self {
        Self(self.0 & !UNNAMED | name.unwrap_or(UNNAMED))
    }
}

/// A normal week's or month's name of `names` for the first day `day` of a game of `seed`
/// (GAM-CAL-005): its place among them from 0, each with equal chances, from a generator of its
/// own made of the game's stream's first word, the day and the list, so that no stream of the
/// game moves (ADR-0017 point 4) and nothing told of it tells a later draw.
// rule: GAM-CAL-005
fn name_of(seed: u64, day: u32, names: u32) -> Option<u8> {
    let word = Rng::for_stream(seed, StreamId::GAME).next_u64();
    let split = u64::from(day) << 32 | u64::from(names);
    u8::try_from(Rng::from_seed(word ^ split).below(names)).ok()
}

impl GameState {
    /// The day advance (ADR-0017 point 3; GAM-CAL-002; survey `E08-economy.md` §7.2), once a day
    /// for the whole game after its last group's turn, in this order:
    ///
    /// 1. the day + 1, [`GameEvent::DayStarted`];
    /// 2. on a week's first day (days 8, 15, …: `(day − 1) % week_days == 0`), the week's kind
    ///    drawn from the towns' stream (E09 T26a2, TWN-GRO-002: [`h3_towns::draw_week`], by the
    ///    setup's `roe`; E09 decision 75, so the game's stream stays as it was), since E24 L5 a
    ///    normal one's name from no stream (GAM-CAL-005, [`name_of`]; a normal month's alike),
    ///    [`GameEvent::WeekStarted`] with them, then the towns' week (E09 T26a1, TWN-GRO-003: every
    ///    town's counts grown with its inputs and the week's kind, `town::growth`, TWN-GRO-001),
    ///    then since E09 T49a1 every town's Mana Vortex flag set (TWN-GLD-009:
    ///    [`h3_towns::Towns::start_week`], told with the week's views), then since E09 T68b every
    ///    town's Mystic Pond's week from the towns' stream (TWN-PND-001: `town::income::draw_ponds`,
    ///    told with the week's views, paid in the day's income), then since E09 T37a the
    ///    taverns' release and fill from the taverns' stream, each changed
    ///    slot told to its player (TWN-TAV-002: `town::tavern::weekly`), then the adventure's week
    ///    step with the game's stream
    ///    (`h3_adventure::AdventureState::start_week`: the weekly objects refilled, the monsters
    ///    grown; the map's dwellings read no week's kind, ADV-DWL-003), then since E24 M6 T6c1a the
    ///    tavern's rumour from its own stream (GAM-RUM-001: `rumour::weekly`), then the neutral
    ///    towns' garrison week and the Portals of Summoning, both from the towns' stream (E09 T26b,
    ///    TWN-GRO-006, TWN-GRO-007: `town::garrison`, `town::portal`);
    /// 3. on a month's first day (days 29, 57, …: every `month_weeks`-th week's), the month's
    ///    kind drawn from the game's stream ([`Self::draw_month`]: after a building's week its
    ///    level's base creature's, E09 T26a2), [`GameEvent::MonthStarted`], then the towns' month
    ///    (E09 T26a1, TWN-GRO-004: a creature's month doubles, the Plague halves, with the week's
    ///    inputs and kind), then in a creature's month the adventure's month step with the game's
    ///    stream (`start_month`: its monsters added on free land tiles), then since E09 T57 the
    ///    Artifact Merchants' stock drawn anew from the towns' stream (TWN-STK-002, E09 decision
    ///    214: `town::merchants::monthly`);
    /// 4. since E09 T37a every player's returning marks cleared (TWN-TAV-005, decision 126:
    ///    `town::tavern::clear_marks`, after the week's release reads them), then the towns' day
    ///    (E09 T18b1: [`h3_towns::Towns::start_day`], every town's day's mark
    ///    cleared, TWN-BLD-004; the original's `new_day` towns' loop 0x4C8067, before its
    ///    income; since E09 T18b2a the views of the towns built in the day before told to their
    ///    viewers, `town::start_day`; since E09 T26b on a week's first day every view that the
    ///    week, the month or the day changed, TWN-VEW-004), then since E09 T69b every standing
    ///    Cover of Darkness's hide and, after one, every player's re-reveal around its heroes and
    ///    owned objects, each team told the tiles it lost (TWN-COV-001: `town::cover::covers`,
    ///    `h3_adventure::AdventureState::hide_covered`; the original's `new_day` 0x4C8101; never
    ///    on day 1, which starts with no day change), then every player's income
    ///    ([`Self::pay_income`]);
    /// 5. every hero's spell points ([`Self::regain_mana`]; since E09 T49a1 with the towns'
    ///    night: a town with a guild ever built raises its visitor's and its garrison hero's to
    ///    the maximum, TWN-GLD-008);
    /// 6. the adventure's start-of-day step (E08 T40: in `strict-fixed` each hero's reveal,
    ///    ADV-FOG-003).
    // rule: GAM-TRN-002, GAM-CAL-001, GAM-CAL-002, GAM-CAL-003, TWN-BLD-004, TWN-GRO-002
    // rule: TWN-GRO-003, TWN-GRO-004, TWN-GRO-006, TWN-GRO-007, TWN-VEW-004, TWN-TAV-002
    // rule: TWN-TAV-005, TWN-GLD-008, TWN-GLD-009, TWN-STK-002, TWN-PND-001, TWN-COV-001
    // rule: GAM-RUM-001, GAM-CAL-005
    pub(super) fn advance_day<S: Sink>(&mut self, rules: &GameRuleset, sink: &mut S) {
        let (core, part) = (rules.core(), rules.adventure());
        self.day = self.day.saturating_add(1);
        sink.emit(GameEvent::DayStarted { day: self.day });
        let calendar = part.params().calendar();
        let week_days = u32::from(calendar.week_days.get());
        let month_days = week_days.saturating_mul(u32::from(calendar.month_weeks.get()));
        let since = self.day - 1;
        let week_start = since.is_multiple_of(week_days);
        let mut week = None;
        if week_start {
            // A month's first day is a week's.
            let month_start = since.is_multiple_of(month_days);
            self.week = h3_towns::draw_week(
                &self.towns,
                rules.towns(),
                core,
                self.progression.is_roe(),
                month_start,
                &mut self.towns_rng,
            );
            // rule: GAM-CAL-005
            let name = (self.week == WeekKind::Normal)
                .then(|| name_of(self.seed, self.day, WEEK_NAMES))
                .flatten();
            self.names = self.names.with_week(name);
            sink.emit(GameEvent::WeekStarted {
                week: since / week_days + 1,
                kind: self.week,
                name,
            });
            // E09 T26b: every viewer's views of every town before the week's growth, told with
            // the towns' day (TWN-VEW-004); none for a sink that keeps nothing.
            if S::RECORDS {
                let all: Vec<PlayerId> = (0..=u8::MAX)
                    .take(self.players.len())
                    .map(PlayerId::new)
                    .collect();
                week = Some(town::Told::before::<S>(self, rules, &[], &all));
            }
            let inputs = town::growth::inputs(self, rules);
            town::growth::grow_week(self, rules, &inputs);
            // E09 T49a1: every town's Mana Vortex flag set (TWN-GLD-009), told with the week's
            // views.
            self.towns_mut().start_week();
            // E09 T68b: the Mystic Ponds' week from the towns' stream (TWN-PND-001), told with the
            // week's views and paid in the day's income.
            town::income::draw_ponds(self, rules);
            // E09 T37a: the taverns' release and fill (TWN-TAV-002), told to each player.
            town::tavern::weekly(self, rules, sink);
            self.adventure
                .start_week(core, part, &mut self.rng, &mut AdventureSink(sink));
            // E24 M6 T6c1a: the week's rumour, from its own stream (GAM-RUM-001).
            crate::rumour::weekly(self, rules);
            town::garrison::garrison_weeks(self, rules, since / week_days);
            town::portal::weekly(self, rules);
            if month_start {
                self.month = self.draw_month(rules);
                // rule: GAM-CAL-005
                let name = (self.month == MonthKind::Normal)
                    .then(|| name_of(self.seed, self.day, MONTH_NAMES))
                    .flatten();
                self.names = self.names.with_month(name);
                sink.emit(GameEvent::MonthStarted {
                    month: since / month_days + 1,
                    kind: self.month,
                    name,
                });
                town::growth::grow_month(self, rules, self.month, &inputs);
                if let MonthKind::Creature(creature) = self.month {
                    self.adventure.start_month(
                        core,
                        part,
                        creature,
                        &mut self.rng,
                        &mut AdventureSink(sink),
                    );
                }
                // E09 T57: the Artifact Merchants' stock drawn anew from the towns' stream.
                town::merchants::monthly(self, rules);
            }
        }
        // E09 T37a: every player's returning marks (TWN-TAV-005, decision 126).
        town::tavern::clear_marks(self, None);
        town::start_day(self, rules, week, sink);
        // E09 T69b: the Covers of Darkness hide, then every player's objects re-reveal
        // (TWN-COV-001), before the income.
        if let Some((covers, reveals)) = town::cover::covers(&self.towns, rules) {
            self.adventure.hide_covered(
                (core, part),
                &self.heroes,
                (&covers, &reveals),
                &mut AdventureSink(sink),
            );
        }
        self.pay_income(rules, week_start, sink);
        self.regain_mana(rules);
        self.adventure.start_day(core, part, &self.heroes);
    }

    /// The month's kind (GAM-CAL-003; survey `E08-economy.md` §7.4, `new_month` 0x4C8F5E): a draw
    /// of `1..=` the sum of the part's month odds (the original's 1 to 10) from the game's stream,
    /// against the odds in order: up to the first weight a normal month, then a creature's, then
    /// the Plague (5, 4, 1); a creature's month then draws its creature among the months'
    /// creatures with equal chances (the original's twelve). A part without the months'
    /// parameters makes every month a normal one, without a draw. After a building's week (the
    /// month's first: [`h3_towns::WeekKind::Of`], E09 T26a2, design §43) the month is its
    /// level's base creature's, the kind drawn and overwritten, the creature not drawn (the
    /// original's `new_month` 0x4C8F5E draws, 0x4C8F63 to 0x4C8F82 overwrite).
    // rule: GAM-CAL-003
    fn draw_month(&mut self, rules: &GameRuleset) -> MonthKind {
        let building = match self.week {
            WeekKind::Of {
                creatures: [Some(base), ..],
                ..
            } => Some(MonthKind::Creature(base)),
            _ => None,
        };
        let Some(months) = rules.adventure().params().months() else {
            return building.unwrap_or(MonthKind::Normal);
        };
        let [normal, creature, plague] = months.odds.map(u32::from);
        let total = normal + creature + plague;
        let draw = self.rng.range_inclusive(1, total);
        if let Some(month) = building {
            return month;
        }
        if draw <= normal {
            MonthKind::Normal
        } else if draw <= normal + creature {
            // The part has a creature when a creature's month has a weight (its compile's check).
            let count = u32::try_from(months.creatures.len()).unwrap_or(u32::MAX);
            let pick = usize::try_from(self.rng.below(count)).unwrap_or(usize::MAX);
            months
                .creatures
                .get(pick)
                .map_or(MonthKind::Normal, |&c| MonthKind::Creature(c))
        } else {
            MonthKind::Plague
        }
    }

    /// The day's income (GAM-RES-003 to -005; survey `E08-economy.md` §8, `new_day` 0x4C81E2), for
    /// every player in id order but a defeated one (since E10 T4 it leaves the loop, GAM-END-003:
    /// the original's `player_daily_income` 0x4B8B03 reads the defeated bytes; the mines it owned
    /// are neutral by then): the adventure's income of its mines
    /// and, on a week's first day, its armies' weekly resources
    /// (`h3_adventure::AdventureState::income`), plus `h3_heroes::daily_income` of each of its
    /// heroes on the map (artifacts, Estates, specialists) and since E09 T28b1 of each of its
    /// garrison heroes (TWN-ROW-005), plus since E09 T8c1 the day's income of each town it owns
    /// (TWN-INC-001, -002: [`crate::town::add_income`]; since E09 T68a on a week's first day its
    /// Treasuries' gold of its gold before the income, TWN-TRS-001), gained saturating ([`GameState::gain`]:
    /// one [`GameEvent::ResourceGained`] per resource with a non-zero amount, in the core's order,
    /// to the player alone). A mine flagged or a town captured today pays from the next day's
    /// start.
    // rule: GAM-RES-003, GAM-RES-004, GAM-RES-005, TWN-INC-001, TWN-INC-002, TWN-ROW-005
    // rule: GAM-END-003
    fn pay_income<S: Sink>(&mut self, rules: &GameRuleset, week_start: bool, sink: &mut S) {
        for player in (0..=u8::MAX).take(self.players.len()).map(PlayerId::new) {
            if self.defeated(player).is_some() {
                continue;
            }
            let income = self.day_income(rules, player, week_start);
            let gains: Vec<(ResourceId, u32)> = (0..=u16::MAX)
                .map(ResourceId::from_raw)
                .zip(income)
                .filter(|&(_, amount)| amount > 0)
                .collect();
            self.gain(player, &gains, sink);
        }
    }

    /// `player`'s income of a day's start as it stands now (GAM-RES-003 to -005, TWN-INC-001,
    /// -002, TWN-ROW-005; [`Self::pay_income`]'s), by resource in the core's order, saturating:
    /// the adventure's income of its mines and, with `week_start`, its armies' weekly resources,
    /// plus each of its heroes' on the map and its garrison heroes' `h3_heroes::daily_income`,
    /// plus each of its towns' ([`crate::town::add_income`]). Since E10 T15b (increment 3's
    /// design note §47) as the original's `player_daily_income`: then, with the start's
    /// parameters, a computer's factors by the game's difficulty (GAM-DIF-001, -002: a player whose
    /// `human` is unset now, so a hand-over changes them; the quarter's and sevenths' day the
    /// calendar's weekday today) and the handicap's cut (GAM-HCP-002), and last, with
    /// `week_start`, its Treasuries' gold of its gold now (TWN-TRS-001, since E09 T68a) outside
    /// both (TD-33). Since E09 T39b1 factored out of the day's start: the Thieves' Guild's income
    /// row reads its gold (TWN-TAV-008). Public since E31 T2d (`cross-lane`, the ai lane's): the
    /// computer's turn start reads its income (`ai_resource_weights` 0x428740 over
    /// `player_daily_income` 0x4B8AF0's +0x108); both see the raised and cut income, as the
    /// original's.
    // rule: GAM-RES-003, GAM-RES-004, GAM-RES-005, TWN-INC-001, TWN-INC-002, TWN-ROW-005
    // rule: GAM-DIF-001, GAM-DIF-002, GAM-HCP-002
    pub fn day_income(&self, rules: &GameRuleset, player: PlayerId, week_start: bool) -> Vec<u32> {
        let (core, part) = (rules.core(), rules.adventure());
        let mut income = self.adventure.income(core, part, player, week_start);
        // Its heroes on the map, then since E09 T28b1 its garrison heroes (TWN-ROW-005: the
        // original's `count_worn_artifact` 0x4BABD0 and `town_gold_income` read the towns'
        // garrison heroes too).
        let garrisons = self.adventure.town_heroes().iter().map(|(_, hero)| hero);
        let all = self.adventure.heroes().iter().chain(garrisons);
        let heroes = all.filter(|h| h.owner == player);
        for details in heroes.filter_map(|h| self.heroes.get(usize::from(h.id.raw()))) {
            let daily = h3_heroes::daily_income(details, core);
            for (entry, amount) in income.iter_mut().zip(daily) {
                *entry = entry.saturating_add(amount);
            }
        }
        let interest = town::add_income(self, rules.towns(), (player, week_start), &mut income);
        if let (Some(params), Some(state)) =
            (part.params().start(), self.players.get(player.index()))
        {
            let difficulty = usize::from(self.adventure.difficulty());
            let computer = (!state.human)
                .then(|| part.starting_resources().get(difficulty))
                .flatten();
            let weekday = self.weekday(rules);
            income::scale(&mut income, params, (computer, state.handicap), weekday);
        }
        if let Some((at, gold)) = interest
            && let Some(entry) = income.get_mut(at)
        {
            *entry = entry.saturating_add(gold);
        }
        income
    }

    /// The map's timed events at `player`'s turn start (GAM-CAL-004; survey `E08-economy.md` §11,
    /// `map_timed_events` 0x4CD910, `apply_timed_event` 0x4CD710; ADR-0017 point 3), after the
    /// contexts' start-of-turn steps and [`GameEvent::TurnStarted`]: each event in the map's order
    /// that fires for it today ([`crate::TimedEventSetup::fires`], its kind the setup's `human`), its
    /// gains added saturating ([`GameState::gain`]), then its losses taken down to 0
    /// ([`GameState::lose`], the amount actually taken), each told to the player alone, then
    /// [`GameEvent::TimedEventFired`] to it. Day 1's fire as the build starts the first group's
    /// turn, which keeps what they told ([`Self::start_events`], E09 T92a; [`Self::events_today`]
    /// names them too). The original floors each resource's sum at 0 in resource order; the gains
    /// first, then the losses, end in the same treasury.
    // rule: GAM-CAL-004
    pub(super) fn fire_events<S: Sink>(&mut self, player: PlayerId, sink: &mut S) {
        let Some(calendar) = self.calendar.clone() else {
            return;
        };
        let (human, day) = (self.players[player.index()].human, self.day);
        for event in calendar
            .events
            .iter()
            .filter(|e| e.fires(player, human, day))
        {
            let changes = |gain: bool| -> Vec<(ResourceId, u32)> {
                event
                    .resources
                    .iter()
                    .filter(|&&(_, amount)| (amount > 0) == gain)
                    .map(|&(resource, amount)| (resource, amount.unsigned_abs()))
                    .collect()
            };
            self.gain(player, &changes(true), sink);
            self.lose(player, &changes(false), sink);
            sink.emit(GameEvent::TimedEventFired {
                player,
                event: event.message,
            });
        }
    }

    /// The timed events that fired at `player`'s turn start today (GAM-CAL-004, E08 T85b;
    /// increment 9's design note §14, decision 204), by their messages in the map's order; none
    /// before its turn starts today (its group after the running one) and for a player of no
    /// group. Derived from the day and the setup, so a client shows day 1's, which fire inside the
    /// build. The player's own (`docs/06-security.md`). Since E10 T4 none for a defeated player
    /// (GAM-END-003: its turn starts no more) and none once the game is over (GAM-END-007: a
    /// turn start's check that ends it fires no event).
    pub fn events_today(&self, player: PlayerId) -> Vec<u16> {
        let started = self
            .groups
            .iter()
            .position(|group| group.contains(&player))
            .is_some_and(|at| at <= self.group);
        let (Some(state), true) = (self.players.get(player.index()), started) else {
            return Vec::new();
        };
        if state.defeated.is_some() || self.is_over() {
            return Vec::new();
        }
        self.events()
            .iter()
            .filter(|e| e.fires(player, state.human, self.day))
            .map(|e| e.message)
            .collect()
    }

    /// Every hero's spell points after the day's regain (HER-MAN-002; survey `E08-economy.md` §12,
    /// `new_day` 0x4C8237: every hero record, on the map or not), in the store's order:
    /// `h3_heroes::day_mana`, written only where it changes (a write copies the store's list and
    /// that hero's details when a fork shares them). No event: a hero's points show in its
    /// owner's observation.
    ///
    /// Since E09 T49a1 with the towns' night after it (TWN-GLD-008, design note `E09-design.md`
    /// §92: `town::guild::refilled`, a town with a guild ever built): its visitor and its garrison
    /// hero end at their points or their maximum, whichever is more, computed in place of the
    /// regain, which never passes the maximum nor lowers the points (the same result, the maximum
    /// once), and written as `HeroChange::SetSpellPoints` writes them (ADR-0013 point 16.6).
    // rule: HER-MAN-002, TWN-GLD-008
    fn regain_mana(&mut self, rules: &GameRuleset) {
        let core = rules.core();
        // E09 T37a: a tavern record at its maximum since its fill stays as it is (`Away::full`).
        let full = self.pool.full_records();
        let refilled = town::guild::refilled(self, rules);
        let changed: Vec<(usize, u16)> = (0..=u16::MAX)
            .map(h3_contracts::HeroId::new)
            .zip(self.heroes.iter().enumerate())
            .filter(|(id, _)| !full.contains(id))
            .map(|(id, (index, details))| {
                let mana = if refilled.contains(&id) {
                    details.mana.max(h3_heroes::max_mana(details, core))
                } else {
                    h3_heroes::day_mana(details, core)
                };
                (index, mana)
            })
            .filter(|&(index, mana)| self.heroes[index].mana != mana)
            .collect();
        if changed.is_empty() {
            return;
        }
        let store = Arc::make_mut(&mut self.heroes);
        for (index, mana) in changed {
            Arc::make_mut(&mut store[index]).mana = mana;
        }
    }
}
