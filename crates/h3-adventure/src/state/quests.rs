//! The quests' state (ADV-QST-001; E12 T14a, E12's increment 2 design note §18, ADR-0016 point 1's
//! dynamic part): one block indexed by the quest objects' places among the static map's (every
//! Seer's Hut and Quest Guard, in object order, with a quest or none), none for a map without
//! one, so a fork of such a map costs nothing more; else one block the forks share, which a visit
//! or a battle's record copies (E12 T15, T16). Each entry: the quest still held, the players
//! whose heroes visited it, a defeat mission's record. Never shown but as the quest log tells
//! (E12 T17, `docs/06-security.md`): another player's visits and the records are in no view.
//!
//! Since E12 T14b the rules the visit, the computer's search and its value share: a quest's
//! identifiers resolved and checked at the build ([`targets_found`], ADV-QST-009) and the nine
//! missions' check on a visiting hero ([`QuestSetup::met`], ADV-QST-002). The visits, the takes
//! and the Seer's reward since E12 T15a (`visit_quest`, `complete_quest`, ADV-QST-003 to -006);
//! the Quest Guard's visit, its removal and so its passage since T15b (ADV-QST-007). The defeat
//! records since E12 T16 (ADV-QST-008): a hero's type beaten, at the game's battle ends
//! ([`AdventureState::hero_defeated`]), a monster beaten there, let go or joined
//! ([`AdventureState::monster_defeated`]).

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::{
    ArtifactTypeId, CreatureTypeId, HeroTypeId, ResourceId, Ruleset, SEER_REWARD_LOST,
};
use h3_contracts::{ArmyStack, HeroId, PlayerId};
use h3_heroes::{ArtifactPlace, HeroChange, HeroDetails, apply_change, grant, primary_skills};
use h3_kernel::{CanonicalHash, StateHasher};

use super::{AdventureState, MapObject, StaticMap};
use crate::command::{
    AdventureEvent, AdventureEventKind, AdventureOutcome, HeroGains, Offer, OfferKind,
    QuestRefusal, QuestText, Sink, Viewers, bit,
};
use crate::movement::details_of;
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId, Weekday};
use crate::setup::{AdventureSetup, Holds, Mission, Pos, QuestSetup};

/// The rules a quest's visit reads: the core, the part and the game's store of heroes' details.
type Rules<'a> = (&'a Ruleset, &'a AdventureRuleset, &'a [Arc<HeroDetails>]);

/// What a quest object's quest stands at (ADV-QST-001; E12's increment 2 design note §18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestState {
    /// Whether its object holds a quest not yet completed: false for an object without a quest,
    /// cleared for everyone at its completion (E12 T15; a Quest Guard then leaves the map, a
    /// Seer's Hut stays).
    pub held: bool,
    /// The players whose heroes visited it, a bit by player id: set at each of its heroes'
    /// visits, before the check (E12 T15); per player, not per team, as the original's colours.
    pub visited: u8,
    /// A defeat mission's record (ADV-QST-008, E12 T16).
    pub record: QuestRecord,
}

/// A quest's defeat record (ADV-QST-008; E12's increment 2 design note §18, §23), by its mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestRecord {
    /// Not a defeat mission: nothing is recorded.
    Nothing,
    /// A hero mission's (3): the players whose heroes won or drew a battle against a hero of the
    /// quest's, a bit by player id.
    Heroes(u8),
    /// A monster mission's (4): the first player whose hero won or drew the monster's battle, let
    /// it flee or took it into its army; none yet.
    Monster(Option<PlayerId>),
}

impl QuestState {
    /// A quest object's state when the game is built: held when it holds a quest, visited by no
    /// one, its record empty.
    pub(super) fn at_start(holds: &Holds) -> Self {
        let (held, record) = match holds {
            Holds::Quest(quest) => (
                true,
                match quest.mission {
                    Mission::DefeatHero(_) => QuestRecord::Heroes(0),
                    Mission::DefeatMonster(_) => QuestRecord::Monster(None),
                    _ => QuestRecord::Nothing,
                },
            ),
            _ => (false, QuestRecord::Nothing),
        };
        Self {
            held,
            visited: 0,
            record,
        }
    }
}

impl QuestState {
    /// Whether a hero of `player` visited the quest's object (ADV-QST-001): its bit in
    /// [`Self::visited`], which the visit sets (E12 T15) and the computer's search reads (E12
    /// T18a, `pathfinder_quest_guard_case` 0x56ABD3 at 0x56AC1C).
    pub const fn visited_by(&self, player: PlayerId) -> bool {
        self.visited & bit(player) != 0
    }
}

impl CanonicalHash for QuestState {
    /// The held flag, the visited bits, then the record: 0 nothing; 1 and the players' bits; 2,
    /// then 0 for none or 1 and the player.
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_bool(self.held);
        h.write_u8(self.visited);
        match self.record {
            QuestRecord::Nothing => h.write_u8(0),
            QuestRecord::Heroes(players) => {
                h.write_u8(1);
                h.write_u8(players);
            }
            QuestRecord::Monster(first) => {
                h.write_u8(2);
                match first {
                    None => h.write_u8(0),
                    Some(player) => {
                        h.write_u8(1);
                        h.write_u8(player.raw());
                    }
                }
            }
        }
    }
}

impl StaticMap {
    /// Lists the quest objects (E12 T14a): every object of kind [`ObjectKind::SeerHut`] or
    /// [`ObjectKind::QuestGuard`], in object order, with a quest or none.
    pub(super) fn list_quests(&mut self, part: &AdventureRuleset) {
        self.quests = (self.objects.iter().enumerate())
            .filter(|(_, object)| {
                object
                    .object_type
                    .and_then(|id| part.object_type(id))
                    .is_some_and(|ty| {
                        matches!(ty.kind, ObjectKind::SeerHut | ObjectKind::QuestGuard)
                    })
            })
            .map(|(index, _)| index)
            .collect();
    }

    /// The quest objects' indices, in object order (ADV-QST-001; E12 T14a): every Seer's Hut and
    /// Quest Guard, with a quest or none; the state's quests are by their place here
    /// ([`AdventureState::quest`]).
    pub fn quests(&self) -> &[usize] {
        &self.quests
    }

    /// The place of the object at `index` among the quest objects, if it is one.
    pub fn quest_index(&self, index: usize) -> Option<usize> {
        self.quests.binary_search(&index).ok()
    }
}

/// The quests' block when the game is built (ADV-QST-001): each quest object's state at the start
/// ([`QuestState::at_start`]), none for a map without one.
pub(super) fn quests_at_start(map: &StaticMap) -> Option<Arc<[QuestState]>> {
    (!map.quests.is_empty()).then(|| {
        (map.quests.iter())
            .map(|&index| QuestState::at_start(&map.objects[index].holds))
            .collect::<Vec<_>>()
            .into()
    })
}

impl AdventureState {
    /// Whether `visitor` meets the quest of the object at `index` (ADV-QST-002; E12 T14b): its
    /// quest's check ([`QuestSetup::met`]) with the quest's state; false when the object is no
    /// quest object of the static map or holds no quest.
    pub fn quest_met(&self, core: &Ruleset, index: usize, visitor: &QuestVisitor<'_>) -> bool {
        let quest = self.map.objects.get(index).and_then(MapObject::quest);
        quest
            .zip(self.quest(index))
            .is_some_and(|(quest, state)| quest.met(core, state, visitor))
    }

    /// What the quest of the object at `index` stands at (ADV-QST-001; E12 T14a), if the object is
    /// a Seer's Hut or a Quest Guard of the static map ([`StaticMap::quests`]).
    pub fn quest(&self, index: usize) -> Option<&QuestState> {
        self.quests
            .as_deref()
            .zip(self.map.quest_index(index))
            .and_then(|(quests, place)| quests.get(place))
    }

    /// The state of the quest of the object at `index`, to change: the block copied first when a
    /// fork shares it (E12 T15a).
    fn quest_mut(&mut self, index: usize) -> Option<&mut QuestState> {
        let place = self.map.quest_index(index);
        (self.quests.as_mut().map(Arc::make_mut))
            .zip(place)
            .and_then(|(quests, place)| quests.get_mut(place))
    }

    /// Sets `player`'s visited bit of the quest of the object at `index` (ADV-QST-001); the first
    /// time it learns a hut's seer ([`Self::tell_seer`], ADV-QST-014).
    fn quest_visited<S: Sink>(&mut self, index: usize, player: PlayerId, sink: &mut S) {
        let first = self.quest_mut(index).is_some_and(|state| {
            let first = !state.visited_by(player);
            state.visited |= bit(player);
            first
        });
        if first {
            self.tell_seer(index, player, sink);
        }
    }

    /// A quest object's visit by `player`'s hero `hero` (ADV-QST-004, ADV-QST-006; E12's
    /// increment 2 design note §21): a Seer's Hut's (E12 T15a, the original's `seer_hut_visit`
    /// 0x573670), every visit, a `Revisit` too, and a Quest Guard's from beside it or above
    /// (E12 T15b, `quest_guard_visit` 0x572B60), each step told to the visitor's owner alone
    /// ([`AdventureEventKind::QuestShown`]):
    ///
    /// 1. **No quest** (none, or completed) or **expired** (`today`'s day number above its
    ///    deadline: the quest kept, and in the log): a hut sets the player's visited bit and
    ///    tells the empty text; a guard without a quest does nothing (a blocker for ever, none
    ///    shipped), an expired one tells its expired text and returns, **no bit** (it blocks for
    ///    ever: ADV-QST-007; VCMI opens it, not followed).
    /// 2. **The text:** the proposal when the bit is clear, else the progress text when the check
    ///    fails; then the bit is set and a failing check ends the visit. The check is the
    ///    mission's ([`QuestSetup::met`], ADV-QST-002) but for a resources mission's amounts,
    ///    which are the question's price (E12 decision 52); with `ADV-QUIRK-81` fixed
    ///    ([`SEER_REWARD_LOST`] off) a reward the hero could not be given once the take is done
    ///    fails it too (a spell, a secondary skill or an artifact that gives nothing: ADV-QST-005).
    ///    Where the engine's own rule alone fails it, the visit tells which in the progress text's
    ///    place, after a proposal too ([`QuestText::Refused`]; E24 L9b, MCL-Q567 (b)).
    /// 3. **Passing:** the question ([`OfferKind::Quest`]) with the reward and the price. A priced
    ///    question tells its text and sets the bit only once the game knows whether the treasury
    ///    pays ([`Self::quest_priced`]), which weighs its reward then too.
    // rule: ADV-QST-004, ADV-QST-006, ADV-QST-007
    pub(super) fn visit_quest<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        (player, hero): (PlayerId, HeroId),
        (index, object_type): (usize, ObjectTypeId),
        today: Weekday,
        sink: &mut S,
    ) -> AdventureOutcome {
        let map = Arc::clone(&self.map);
        let anchor = map.objects[index].anchor;
        let tell = |shown| AdventureEvent {
            kind: AdventureEventKind::QuestShown {
                hero,
                object_type,
                anchor,
                shown,
            },
            seen_by: Viewers::NONE.with(player),
        };
        let state = self.quest(index).copied();
        let held = (map.objects[index].quest().zip(state)).filter(|(_, state)| state.held);
        let live = held.filter(|(quest, _)| !quest.expired(today.day()));
        let Some((quest, state)) = live else {
            if !is_guard(part, object_type) {
                sink.emit(tell(QuestText::Empty));
                self.quest_visited(index, player, sink);
            } else if held.is_some() {
                let place = map.quest_index(index);
                let variant = place.map_or(0, |place| self.quest_words(place).variant);
                sink.emit(tell(QuestText::Expired { variant }));
            }
            return AdventureOutcome::default();
        };
        let details = details_of(heroes, hero);
        let army = self.hero(hero).map_or(&[][..], |on_map| &on_map.army);
        let visitor = details.map(|details| QuestVisitor {
            owner: player,
            details,
            army,
            resources: &[],
        });
        let priced = matches!(quest.mission, Mission::Resources(_));
        let met =
            (visitor.as_ref()).is_some_and(|visitor| priced || quest.met(core, &state, visitor));
        let price = quest.price();
        if met && !price.is_empty() {
            return asked(hero, (object_type, anchor), quest, price);
        }
        let refused = details.and_then(|details| quest.refused(core, (details, army), met));
        let first = state.visited & bit(player) == 0;
        if first {
            sink.emit(tell(QuestText::Proposal));
        }
        if let Some(why) = refused {
            sink.emit(tell(QuestText::Refused { why }));
        } else if !first && !met {
            let missing = details.map_or(0, |details| quest.missing(core, details, army));
            sink.emit(tell(QuestText::Progress { missing }));
        }
        self.quest_visited(index, player, sink);
        if met && refused.is_none() {
            asked(hero, (object_type, anchor), quest, price)
        } else {
            AdventureOutcome::default()
        }
    }

    /// A priced quest's question ([`OfferKind::Quest`] with a price: a resources mission's,
    /// E12 decision 52) made to `player`, once the game knows whether its treasury pays
    /// (ADR-0017 point 10; `missing` the price's entries it does not pay, a bit each in their order,
    /// 0 for a price paid): its visit's text as [`Self::visit_quest`] tells it, the proposal at
    /// the player's first visit, else the progress text when it does not pay (the original's
    /// failing check: the question does not open, without the game's refusal); a paid one whose
    /// reward the hero could not be given ([`QuestText::Refused`]; the heroes' details `heroes`);
    /// then the player's visited bit. Nothing for an offer whose object is gone or holds no quest.
    /// Whether the question opens. Infallible.
    // rule: ADV-QST-004
    pub fn quest_priced<S: Sink>(
        &mut self,
        (core, heroes): (&Ruleset, &[Arc<HeroDetails>]),
        player: PlayerId,
        (offer, missing): (&Offer, u32),
        sink: &mut S,
    ) -> bool {
        let paid = missing == 0;
        let Some((index, state)) = (self.offer_object(offer))
            .and_then(|index| self.quest(index).map(|state| (index, *state)))
        else {
            return paid;
        };
        let map = Arc::clone(&self.map);
        let facts = map.objects[index]
            .quest()
            .zip(details_of(heroes, offer.hero));
        let refused = facts
            .filter(|_| paid)
            .and_then(|(quest, details)| quest.refused(core, (details, &[]), true));
        let first = state.visited & bit(player) == 0;
        let progress = (!first && !paid).then_some(QuestText::Progress { missing });
        let told = [
            first.then_some(QuestText::Proposal),
            progress,
            refused.map(|why| QuestText::Refused { why }),
        ];
        for shown in told.into_iter().flatten() {
            sink.emit(AdventureEvent {
                kind: AdventureEventKind::QuestShown {
                    hero: offer.hero,
                    object_type: offer.object_type,
                    anchor: offer.anchor,
                    shown,
                },
                seen_by: Viewers::NONE.with(player),
            });
        }
        self.quest_visited(index, player, sink);
        paid && refused.is_none()
    }

    /// Whether the quest of the object at `index` still holds (a quest's question stands while
    /// no one completed it meanwhile: ADR-0017 point 10; nothing of its owner's but its answer
    /// runs while it is open, so its hero still meets the mission).
    pub(super) fn quest_held(&self, index: usize) -> bool {
        self.quest(index).is_some_and(|state| state.held)
    }

    /// An accepted quest's question of `player`'s ([`OfferKind::Quest`]; E12 T15a, E12's
    /// increment 2 design note §20 to §22, the original's completion; the game paid its price, a
    /// resources mission's amounts): the completion told to `player` alone
    /// ([`AdventureEventKind::QuestCompleted`]), the take from the hero (ADV-QST-003: the listed
    /// artifacts as the hero model's removals, the listed creatures from the army), then a Seer's
    /// Hut's reward given as any record ([`Self::give_record`], ADV-QST-005) against the details
    /// the take leaves, or (E12 T15b) a Quest Guard off the map for everyone
    /// ([`Self::take_object`]: `ObjectRemoved` to the players that see it, its tiles freed, the
    /// hero staying beside it where it stood, as a border guard's `Pass`; ADV-QST-007), then the
    /// quest no longer held, for everyone. A reward the hero cannot be given is lost with the
    /// take done (`ADV-QUIRK-81`'s original side; its fixed side asks no question,
    /// [`Self::visit_quest`]). Nothing when the object holds no quest.
    // rule: ADV-QST-003, ADV-QST-004, ADV-QST-005, ADV-QST-007
    pub(super) fn complete_quest<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        player: PlayerId,
        (index, offer): (usize, &Offer),
        sink: &mut S,
    ) -> AdventureOutcome {
        let map = Arc::clone(&self.map);
        let Some(quest) = map.objects[index].quest() else {
            return AdventureOutcome::default();
        };
        let hero = offer.hero;
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::QuestCompleted {
                hero,
                object_type: offer.object_type,
                anchor: offer.anchor,
            },
            seen_by: Viewers::NONE.with(player),
        });
        let details = details_of(heroes, hero);
        let (taken, after) = match (&quest.mission, details) {
            (Mission::Artifacts(artifacts), Some(details)) => {
                let (taken, after) = take_artifacts(core, details, artifacts);
                (taken, Some(after))
            }
            _ => (Vec::new(), details.cloned()),
        };
        if let Mission::Creatures(creatures) = &quest.mission
            && let Some(on_map) = self.heroes.iter_mut().find(|on_map| on_map.id == hero)
        {
            take_creatures(&mut on_map.army, creatures);
        }
        let mut outcome = match &quest.reward {
            Some(reward) => self.give_record_to((core, part), (hero, after.as_ref()), reward, sink),
            None => AdventureOutcome::default(),
        };
        if is_guard(part, offer.object_type) {
            self.take_object(core, (index, offer.object_type), sink);
        }
        if !taken.is_empty() {
            let gains = outcome.hero.get_or_insert_with(|| HeroGains {
                hero,
                changes: Vec::new(),
                experience: 0,
            });
            gains.changes.splice(0..0, taken);
        }
        (self.quest_mut(index).into_iter()).for_each(|state| state.held = false);
        outcome
    }

    /// A hero of type `hero_type` beaten by `by`'s side (ADV-QST-008; E12 T16, E12's increment 2
    /// design note §23; the original's `quests_hero_defeated` 0x505D20, `quest_hero_defeated`
    /// 0x56E550): `by`'s bit in the record of every quest still held whose mission is to defeat a
    /// hero of that type, the target's type read in the game's store of heroes' details `heroes`
    /// (a random hero's drawn type). By the type, not the hero: a retreated, surrendered or
    /// dismissed target stays the target, and every player that beats its type later may complete
    /// the quest. The game calls it at every battle's end (`h3_game`'s `end_battle`, a battle with
    /// no human side too: `ADV-QUIRK-78`); a neutral side records nothing, so it names no player.
    // rule: ADV-QST-008
    pub fn hero_defeated(
        &mut self,
        heroes: &[Arc<HeroDetails>],
        hero_type: HeroTypeId,
        by: PlayerId,
    ) {
        let map = Arc::clone(&self.map);
        self.record(|index, record| match (record, &map.objects[index].holds) {
            (QuestRecord::Heroes(players), Holds::Quest(quest))
                if matches!(quest.mission, Mission::DefeatHero(Some(target))
                    if details_of(heroes, target).is_some_and(|d| d.hero_type == hero_type)) =>
            {
                Some(QuestRecord::Heroes(players | bit(by)))
            }
            _ => None,
        });
    }

    /// The wandering monster at `tile` beaten by `by`'s hero in a battle there, won or drawn
    /// (ADV-QST-008; E12 T16; the original's `adventure_battle_quest_hooks` 0x4AE45A with no
    /// defending hero, `quests_monster_defeated` 0x505D60 with the battle's tile): the game calls
    /// it at the battle's end, before the monster leaves the map ([`Self::monster_defeated`]).
    /// Nothing when no monster stands at `tile` (a guarded object's, a mine's, a town's battle).
    // rule: ADV-QST-008
    pub fn monster_defeated_at(&mut self, part: &AdventureRuleset, tile: Pos, by: PlayerId) {
        let found = (self.tile_object(part, tile))
            .filter(|(_, _, ty)| matches!(ty.kind, ObjectKind::Monster { .. }));
        if let Some((index, ..)) = found {
            self.monster_defeated(index, by);
        }
    }

    /// The wandering monster at object index `index` beaten by `by`'s hero: its battle won or
    /// drawn ([`Self::monster_defeated_at`]), its flight let go or a join, free or for gold
    /// (`monster_flee_offer` 0x4A6EDA, `monster_join_free` 0x4A70EE, `monster_join_for_gold`
    /// 0x4A7444; either player kind). `by` in the record of every quest still held whose mission
    /// is to defeat that object and whose record holds no player yet (`quest_monster_defeated`
    /// 0x56ED40: the first player only). Matched by the object, not the original's tile (E12's
    /// increment 2 design note §23, *agent's call*): a creature month's newcomer is another
    /// object.
    // rule: ADV-QST-008
    pub(super) fn monster_defeated(&mut self, index: usize, by: PlayerId) {
        let map = Arc::clone(&self.map);
        let target = u32::try_from(index).ok();
        self.record(|quest, record| match (record, &map.objects[quest].holds) {
            (QuestRecord::Monster(None), Holds::Quest(setup))
                if matches!(setup.mission, Mission::DefeatMonster(Some(object))
                    if Some(object) == target) =>
            {
                Some(QuestRecord::Monster(Some(by)))
            }
            _ => None,
        });
    }

    /// Sets each defeat record `recorded` changes (ADV-QST-008): it reads each quest still held,
    /// by its object's index and its record, and gives the record after, or none to keep it. The
    /// block is copied (a fork's shared one) only when a record changes; nothing on a map without
    /// quests.
    fn record(&mut self, recorded: impl Fn(usize, QuestRecord) -> Option<QuestRecord>) {
        let map = Arc::clone(&self.map);
        let after = |place: usize, state: &QuestState| {
            (state.held)
                .then(|| recorded(map.quests[place], state.record))
                .flatten()
                .filter(|&after| after != state.record)
        };
        let changes = (self.quests.as_deref().unwrap_or(&[]).iter().enumerate())
            .any(|(place, state)| after(place, state).is_some());
        if let Some(quests) = self.quests.as_mut().filter(|_| changes) {
            for (place, state) in Arc::make_mut(quests).iter_mut().enumerate() {
                state.record = after(place, state).unwrap_or(state.record);
            }
        }
    }

    /// The quests' block in the state's hash (v34, E12 T14a): its number of entries (0 for none),
    /// then each one's ([`QuestState`]'s encoding).
    pub(super) fn hash_quests(&self, h: &mut StateHasher) {
        let quests = self.quests.as_deref().unwrap_or(&[]);
        h.write_len(quests.len());
        quests.iter().for_each(|quest| quest.hash_into(h));
    }
}

impl MapObject {
    /// The quest it holds, if it is a Seer's Hut or a Quest Guard with one (ADV-QST-001; E12
    /// T14b: the setup gives a quest, and only a quest, to an object of those kinds).
    pub fn quest(&self) -> Option<&QuestSetup> {
        match &self.holds {
            Holds::Quest(quest) => Some(quest),
            _ => None,
        }
    }
}

/// Whether a quest's identifiers name what the game has (ADV-QST-009; E12 T14b, E12's increment 2
/// design note §24, E12 decision 47; ADR-0015 point 4), checked when the game is built: a
/// defeat-a-hero mission's hero one of the setup's placed heroes or, since E12 T19 (the user's
/// choice), its prisoners (its record, which a defeat and a re-hire keep, keeps the type the build
/// placed or drew: the original resolves the map's identifier to that type, a prisoner's too,
/// `quest_hero_resolve` 0x56E6F0 seeking every hero record), a
/// defeat-a-monster mission's object a wandering monster of the static map (a random monster's
/// object, whose creature the build draws in place: `quest_monster_resolve` 0x56EF20 keeps its
/// tile), a be-a-player mission's player one of the game's. A mission whose identifier names
/// nothing on the map holds none ([`Mission::DefeatHero`]'s and [`Mission::DefeatMonster`]'s):
/// kept, a quest nothing meets ([`QuestSetup::met`]). A be-a-hero mission's type is checked with
/// the static map (the ruleset's).
// rule: ADV-QST-009
pub(super) fn targets_found(setup: &AdventureSetup, quest: &QuestSetup) -> bool {
    match quest.mission {
        Mission::DefeatHero(Some(hero)) => {
            setup.heroes.iter().any(|placed| placed.id == hero)
                || setup.prisoners.iter().any(|prisoner| prisoner.id == hero)
        }
        Mission::DefeatMonster(Some(index)) => usize::try_from(index)
            .ok()
            .and_then(|index| setup.map.objects.get(index))
            .is_some_and(|object| object.monster.is_some()),
        Mission::Player(player) => player.index() < usize::from(setup.players),
        _ => true,
    }
}

/// The visiting hero as a quest's check reads it (ADV-QST-002; E12 T14b, E12's increment 2 design
/// note §19): its player, its details (the game's store: the hero's derived facts are
/// `h3-heroes`', ADR-0013 point 2), its army and its player's resources (a row the caller reads
/// from the game's treasury, by resource in the core's order: the adventure keeps no treasury and
/// the take crosses by outcome, ADR-0017 point 10). [`QuestVisitor::on_map`] takes the player and
/// the army from a hero on the map.
#[derive(Debug, Clone, Copy)]
pub struct QuestVisitor<'a> {
    /// The hero's player.
    pub owner: PlayerId,
    /// The hero's details.
    pub details: &'a HeroDetails,
    /// Its army, stacks by slot.
    pub army: &'a [ArmyStack],
    /// Its player's resources, by resource in the core's order (a kind past them counts 0).
    pub resources: &'a [u32],
}

impl<'a> QuestVisitor<'a> {
    /// `hero` on the map with its `details` and its player's `resources`: its player and army the
    /// state's.
    pub fn on_map(
        hero: &'a super::HeroOnMap,
        details: &'a HeroDetails,
        resources: &'a [u32],
    ) -> Self {
        Self {
            owner: hero.owner,
            details,
            army: &hero.army,
            resources,
        }
    }
}

/// Whether `object_type` is a Quest Guard's (E12 T15b): its visit and its completion differ from
/// a Seer's Hut's (ADV-QST-004, ADV-QST-007).
pub(super) fn is_guard(part: &AdventureRuleset, object_type: ObjectTypeId) -> bool {
    (part.object_type(object_type)).is_some_and(|ty| matches!(ty.kind, ObjectKind::QuestGuard))
}

/// A quest's question to its visiting hero `hero` (ADV-QST-004): its reward and its price.
fn asked(
    hero: HeroId,
    (object_type, anchor): (ObjectTypeId, Pos),
    quest: &QuestSetup,
    price: Vec<(ResourceId, u32)>,
) -> AdventureOutcome {
    AdventureOutcome {
        offer: Some(Offer {
            hero,
            object_type,
            anchor,
            kind: OfferKind::Quest {
                reward: quest.reward.clone().map(Box::new),
                price,
            },
        }),
        ..AdventureOutcome::default()
    }
}

/// The take of an artifacts mission (ADV-QST-003; E12's increment 2 design note §20, the
/// original's `hero_take_artifact` 0x4E2DD0): per listed type, the first backpack place holding it
/// (the rest shifted up), else the first body position, as the hero model's removals in order;
/// with the details they leave (a part inside a worn combination is neither: the check passed
/// only with each type worn or carried, D-95).
fn take_artifacts(
    core: &Ruleset,
    details: &HeroDetails,
    artifacts: &[ArtifactTypeId],
) -> (Vec<HeroChange>, HeroDetails) {
    let mut after = details.clone();
    let mut taken = Vec::with_capacity(artifacts.len());
    for &artifact in artifacts {
        let carried = (after.backpack.iter())
            .position(|item| item.artifact == artifact)
            .map(ArtifactPlace::Backpack);
        let worn = || {
            (after.worn.iter())
                .position(|item| item.is_some_and(|item| item.artifact == artifact))
                .map(|at| ArtifactPlace::Worn(h3_heroes::Position(at)))
        };
        if let Some(place) = carried.or_else(worn) {
            let change = HeroChange::RemoveArtifact(place);
            apply_change(&mut after, core, change);
            taken.push(change);
        }
    }
    (taken, after)
}

/// The take of a creatures mission from `army` (ADV-QST-003; E12's increment 2 design note §20,
/// the original's 0x5707C0): per listed type, its stacks in slot order emptied while the count
/// left covers them, else lowered by what is left. The check left a creature (A-68, unless the
/// reward is creatures).
fn take_creatures(army: &mut Vec<ArmyStack>, creatures: &[(CreatureTypeId, u32)]) {
    for &(creature, count) in creatures {
        let mut left = count;
        army.retain_mut(|stack| {
            if left == 0 || stack.creature != creature {
                return true;
            }
            let taken = stack.count.min(left);
            left -= taken;
            stack.count -= taken;
            stack.count > 0
        });
    }
}

/// Whether a Seer's Hut's reward would give its hero nothing once its quest's take is done
/// (`ADV-QUIRK-81`; E12 decision 48, E12's increment 2 design note §22): a spell it cannot learn,
/// a secondary skill it cannot learn or raise, an artifact it cannot receive. A reward of
/// nothing, or of another part (partly given at worst), is never lost.
fn reward_lost(core: &Ruleset, details: &HeroDetails, quest: &QuestSetup) -> bool {
    let Some(reward) = &quest.reward else {
        return false;
    };
    let given = &reward.hero;
    if given.skills.is_empty() && given.artifacts.is_empty() && given.spells.is_empty() {
        return false;
    }
    let after = match &quest.mission {
        Mission::Artifacts(artifacts) => take_artifacts(core, details, artifacts).1,
        _ => details.clone(),
    };
    grant(&after, core, given).changes.is_empty()
}

/// Whether a hero of `details` has the artifact type `artifact`, worn or in the backpack
/// (`hero_has_artifact` 0x4D91B0).
fn brings(details: &HeroDetails, artifact: ArtifactTypeId) -> bool {
    (details.worn.iter().flatten())
        .chain(&details.backpack)
        .any(|item| item.artifact == artifact)
}

/// How many creatures of the exact type `creature` the `army` has (`army_count_of_type` 0x44ADC0).
fn count_of(army: &[ArmyStack], creature: CreatureTypeId) -> u64 {
    (army.iter())
        .filter(|stack| stack.creature == creature)
        .map(|stack| u64::from(stack.count))
        .sum()
}

/// The first 32 of `lacks` as bits, the first the lowest.
fn bits(lacks: impl Iterator<Item = bool>) -> u32 {
    (lacks.zip(0..u32::BITS)).fold(0, |bits, (lacks, at)| bits | u32::from(lacks) << at)
}

impl QuestSetup {
    /// Whether the quest has expired on the game's day `day` (counted from 1; ADV-QST-006): its
    /// deadline below the day, none never (the original's `quest_deadline_passed` 0x56CCB0, which
    /// the visit and the computer's search ask, E12 T15a, T18a).
    // rule: ADV-QST-006
    pub fn expired(&self, day: u32) -> bool {
        self.deadline.is_some_and(|last| last < day)
    }

    /// A resources mission's amounts, the price of its question (E12 T15a, E12 decision 52: the
    /// game checks and pays them, ADR-0017 point 10; the setup holds no amount of 0); none for
    /// another mission.
    pub fn price(&self) -> Vec<(ResourceId, u32)> {
        match &self.mission {
            Mission::Resources(resources) => resources.clone(),
            _ => Vec::new(),
        }
    }

    /// What of the mission's list a hero of `details` with `army` does not bring, a bit each entry in
    /// the list's order (the first 32): the primary skills below what is asked, the artifacts it
    /// neither wears nor carries, the creatures too few of that exact type; the original's progress
    /// texts and pictures name these alone (`quest_vtables` +0x10: 0x56DB06, 0x56F90F, 0x570903).
    /// None for a mission without a list and for a resources mission (its price: the game's,
    /// [`AdventureState::quest_priced`]).
    // rule: ADV-QST-004
    pub fn missing(&self, core: &Ruleset, details: &HeroDetails, army: &[ArmyStack]) -> u32 {
        match &self.mission {
            Mission::Primary(skills) => {
                let shown = primary_skills(details, core);
                bits(shown.iter().zip(skills).map(|(shown, asked)| shown < asked))
            }
            Mission::Artifacts(artifacts) => {
                bits((artifacts.iter()).map(|&artifact| !brings(details, artifact)))
            }
            Mission::Creatures(creatures) => bits(
                (creatures.iter())
                    .map(|&(creature, count)| count_of(army, creature) < u64::from(count)),
            ),
            _ => 0,
        }
    }

    /// Which of the engine's own rules refuses the quest to a hero of `details` with `army` that brings
    /// all it asks (E24 L9b, MCL-Q567 (b)), `met` whether its check passed: a creatures mission
    /// failed by the last creature alone (A-68, `ADV-QUIRK-77`), or a reward the hero could not be
    /// given once the take is done (`ADV-QUIRK-81` fixed: [`SEER_REWARD_LOST`] off). None for a hero
    /// who lacks something, and for a quest that goes on.
    // rule: ADV-QST-004
    fn refused(
        &self,
        core: &Ruleset,
        (details, army): (&HeroDetails, &[ArmyStack]),
        met: bool,
    ) -> Option<QuestRefusal> {
        if met {
            let lost =
                !core.quirks().is_enabled(SEER_REWARD_LOST) && reward_lost(core, details, self);
            return lost.then_some(QuestRefusal::Reward);
        }
        let creatures = matches!(&self.mission, Mission::Creatures(asked) if !asked.is_empty());
        (creatures && self.missing(core, details, army) == 0).then_some(QuestRefusal::LastCreature)
    }

    /// Whether `visitor` meets the quest's mission (ADV-QST-002; E12 T14b, E12's increment 2
    /// design note §19, the original's check, vtable +8 of each type), its state `state`: the
    /// one check the visit (E12 T15), the computer's search and its value (T18) share, a pure
    /// function of the record, the state and the hero's facts. Neither the quest's deadline nor
    /// whether it is still held is read: the visit and the computer test those first.
    ///
    /// - **Level:** the hero's level at least the mission's (0x56D490).
    /// - **Primary skills:** each of the four as the adventure map reads it (`h3-heroes`'
    ///   `primary_skills`: worn artifacts included, held to the ruleset's bounds, the original's
    ///   0 to 99 with Spell Power and Knowledge at least 1) at least the mission's (0x56DA70).
    /// - **Defeat a hero:** the hero's player's bit in the quest's record (0x56E3E0); **defeat a
    ///   monster:** the record's player is the hero's (0x56EBD0); neither when the identifier named
    ///   nothing (ADV-QST-009).
    /// - **Artifacts:** a list of at least one, each type worn or in the backpack (0x56F800,
    ///   `hero_has_artifact` 0x4D91B0): a part inside a worn assembled combination is neither
    ///   (D-95, E12 decision 13: the combination is one artifact).
    /// - **Creatures:** a list of at least one, each type's count in the army (that exact type, its
    ///   stacks summed) at least the listed count (0x570760), **and the take leaves a creature**
    ///   (A-68, E12 decision 12: the original's take may empty the army; VCMI's rule) unless the
    ///   reward is creatures, which join the emptied army. A Quest Guard has no reward, so it
    ///   needs one creature beyond the mission.
    /// - **Resources:** each listed amount at most the player's (0x5717B0); an empty list passes.
    /// - **Be a hero:** the hero's type is the mission's (0x571F00); **be a player:** the hero's
    ///   player is the mission's (0x5724F0).
    // rule: ADV-QST-002
    pub fn met(&self, core: &Ruleset, state: &QuestState, visitor: &QuestVisitor<'_>) -> bool {
        let details = visitor.details;
        match &self.mission {
            Mission::Level(level) => u32::from(details.level) >= *level,
            Mission::Primary(skills) => (primary_skills(details, core).iter())
                .zip(skills)
                .all(|(shown, asked)| shown >= asked),
            Mission::DefeatHero(target) => {
                target.is_some()
                    && matches!(state.record, QuestRecord::Heroes(players)
                        if players & bit(visitor.owner) != 0)
            }
            Mission::DefeatMonster(target) => {
                target.is_some() && state.record == QuestRecord::Monster(Some(visitor.owner))
            }
            Mission::Artifacts(artifacts) => {
                !artifacts.is_empty() && artifacts.iter().all(|&held| brings(details, held))
            }
            Mission::Creatures(creatures) => {
                let asked = creatures.iter().map(|&(_, count)| u64::from(count)).sum();
                let joins =
                    (self.reward.as_ref()).is_some_and(|reward| !reward.creatures.is_empty());
                !creatures.is_empty()
                    && creatures.iter().all(|&(creature, count)| {
                        count_of(visitor.army, creature) >= u64::from(count)
                    })
                    && (joins
                        || visitor.army.iter().map(|s| u64::from(s.count)).sum::<u64>() > asked)
            }
            Mission::Resources(resources) => resources.iter().all(|&(resource, amount)| {
                (visitor.resources.get(usize::from(resource.raw())))
                    .is_some_and(|&held| held >= amount)
            }),
            Mission::Hero(hero_type) => details.hero_type == *hero_type,
            Mission::Player(player) => visitor.owner == *player,
        }
    }
}
