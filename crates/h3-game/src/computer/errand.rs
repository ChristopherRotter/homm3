//! The frame's errands (E31 T3a; CPU-TRN-006): a routine the original runs inside one call,
//! changing the game as it goes (the payment with its trades, `ai_pay_with_trades` 0x42A470; the
//! army plan's run with its purchases, `ai_army_plan_run` 0x42D690; the formation,
//! `ai_army_arrange` 0x42D8E0), which the engine takes as a sequence of the human's commands, one
//! a call. An [`Errand`] is the turn's memory (`super::memory::Turn::errand`, beside the walk): the
//! frame resumes it first, before an open decision's answer and the passes ([`super::turn::errand`]),
//! and it gives the next command computed on the state as it stands at that call, or ends. It
//! keeps only the continuation the original keeps in its locals and plan (the scan's position, the
//! best so far, the plan's copies, the balance), never a copy of the game, and the short batch of
//! commands ([`Step`]) one state gave (a payment's trades after its balance, a purchase's recruit
//! and moves), which only those commands change.
//!
//! Every command is one `apply` accepts for the player (ADR-0030 point 3): a batch is computed so
//! that it is, and an army command (a move, a split, a dismissal) is asked of the engine's legal
//! listings before it is given (a merge past a stack's most, a hero's last stack): one the engine
//! refuses is dropped with the rest of the errand. Since E31 T3b the defence recruits start runs
//! (`super::defence`, CPU-TWN-006) and an open army dialog starts a join without room
//! (`super::armies::join`, CPU-ARM-008); since T3c the middle's builds are one
//! (`super::build::Builds`, CPU-TWN-010: each choice's payment, purchase and weights); since T3d
//! the middle's hire (`super::hire::Hire`, CPU-TWN-013: the Tavern's build, the hire) and its
//! allies' shares (`super::shares::Shares`, CPU-TWN-015: the market window's transfers); since T3e
//! the town visit (`super::visit::Visit`, CPU-TWN-016: the exchange, the formation, the recruits'
//! runs, the dwelling, the guild, the book, the war machines, the University, the opening); since
//! T3f the visit's Artifact Merchants (their purchases, CPU-TWN-023) and a hero's arrangement of
//! its artifacts after them (`super::equip`, CPU-ART-013: the human's artifact moves); since
//! `AI-STUB-37` was narrowed the builds of the combinations a gain completes and the arrangement
//! after every gain that has one (`super::equip::Held`, CPU-ART-015);
//! since `AI-STUB-38` was narrowed a purchase's preparation before the step onto a map dwelling or a
//! Refugee Camp (`super::shop::ahead`, CPU-ARM-010).

use alloc::vec::Vec;

use h3_adventure::{ArmyCommand, ArmyRef, ArmySlot, SearchFog};
use h3_content::{CreatureTypeId, ResourceId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::{ArtifactPlace, Position};
use h3_towns::{BuildingId, TownArmy, TownCommand};

use super::armies::arrange::Formation;
use super::armies::join::Join;
use super::armies::run::Run;
use super::build::Builds;
use super::hire::Hire;
use super::meeting::Meeting;
use super::memory::{Reader, write_count};
use super::shares::Shares;
use super::shop::Arrange;
use super::shop::ahead::Ahead;
use super::start::Record;
use super::trades::Payment;
use super::visit::Visit;
use crate::{
    Actor, Answer, GameCommand, GameRuleset, GameState, HireAnswer, Manage, MarketAnswer,
    UniversityAnswer, legal_management, legal_town_management, split_range,
};

/// What a call of an errand reads and writes besides the errand: the turn's record, whose weights
/// a payment's trades recompute (`ai_market_trades` 0x42AC20's `ai_resource_weights`), and the
/// towns whose day's mark the policy keeps (`super::build::marked`, CPU-TWN-011); and the variant,
/// which its searches' fog tells ([`super::plan::Planner::fog`]).
pub(super) struct Ctx<'c> {
    pub(super) state: &'c GameState,
    pub(super) rules: &'c GameRuleset,
    pub(super) player: PlayerId,
    pub(super) record: &'c mut Record,
    pub(super) kept: &'c [TownId],
    pub(super) fog: SearchFog,
}

/// An errand in progress (CPU-TRN-006): the commands of its last batch not given yet, in order,
/// and its routine's continuation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Errand {
    /// The batch's commands left, the next first.
    pub(super) queue: Vec<Step>,
    /// The routine.
    pub(super) routine: Routine,
}

/// The routine an errand runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Routine {
    /// A purchase paid with trades (`ai_pay_with_trades` 0x42A470; CPU-TRD-005).
    Payment(Payment),
    /// The army plan's run with its purchases (`ai_army_plan_run` 0x42D690; CPU-ARM-006).
    Run(Run),
    /// A hero's formation (`ai_army_arrange` 0x42D8E0; CPU-ARM-007).
    Formation(Formation),
    /// A join without room (`ai_join_without_room` 0x52BC60; CPU-ARM-008).
    Join(Join),
    /// The middle's builds (`ai_town_build_choice` 0x42AE00 while it builds; CPU-TWN-010).
    Build(Builds),
    /// The middle's hire (`ai_hero_hire` 0x431800's purchase and hire; CPU-TWN-013).
    Hire(Hire),
    /// The middle's gifts to its allies (`ai_ally_resource_share` 0x429110; CPU-TWN-015).
    Shares(Shares),
    /// A hero's town visit (`ai_town_visit` 0x5253D0; CPU-TWN-016).
    Visit(Visit),
    /// A meeting's or a map garrison's exchange (`ai_meeting` 0x525DC0, `ai_garrison_visit`
    /// 0x524370; CPU-ANS-010).
    Meeting(Meeting),
    /// A hero's combinations built and its artifacts arranged after a gain (`ai_artifact_received`
    /// 0x433B40; CPU-ART-015, CPU-ANS-009).
    Arrange(Arrange),
    /// The merges, the trades and the displaced stacks before a visit that buys (`ai_army_plan_run`
    /// 0x42D690 at a map dwelling or a Refugee Camp; CPU-ARM-010).
    Ahead(Ahead),
}

impl Errand {
    /// An errand of `routine` with no command waiting.
    pub(super) const fn of(routine: Routine) -> Self {
        Self {
            queue: Vec::new(),
            routine,
        }
    }

    /// One call of the errand (CPU-TRN-006): the batch's next command, asked of the engine first
    /// when it is an army command ([`Step::accepted`]; refused: the errand ends); with none left
    /// its routine goes on, computing its next batch on the state now, until it gives one or
    /// ends. None: the errand is over.
    // rule: CPU-TRN-006
    pub(super) fn resume(&mut self, ctx: &mut Ctx<'_>) -> Option<GameCommand> {
        loop {
            if !self.queue.is_empty() {
                let step = self.queue.remove(0);
                if step.accepted(ctx) {
                    return Some(step.command());
                }
                // stub: AI-STUB-28
                ctx.record.dropped.note();
                self.queue.clear();
                return None;
            }
            let on = match &mut self.routine {
                Routine::Payment(payment) => payment.next(ctx, &mut self.queue),
                Routine::Run(run) => run.next(ctx, &mut self.queue),
                Routine::Formation(formation) => formation.next(ctx, &mut self.queue),
                Routine::Join(join) => join.next(ctx, &mut self.queue),
                Routine::Build(builds) => builds.next(ctx, &mut self.queue),
                Routine::Hire(hire) => hire.next(ctx, &mut self.queue),
                Routine::Shares(shares) => shares.next(ctx, &mut self.queue),
                Routine::Visit(visit) => visit.next(ctx, &mut self.queue),
                Routine::Meeting(meeting) => meeting.next(ctx, &mut self.queue),
                Routine::Arrange(arrange) => arrange.next(ctx, &mut self.queue),
                Routine::Ahead(ahead) => ahead.next(ctx, &mut self.queue),
            };
            if !on {
                return None;
            }
        }
    }

    /// The errand as [`super::memory::Memory::encode`] writes it: its queue (its length u32, then
    /// each [`Step::encode`]), then its routine's tag (u8: 0 a payment, 1 a run, 2 a formation,
    /// 3 a join, 4 the builds, 5 a hire, 6 the shares, 7 a visit, 8 a meeting, 9 an arrangement, 10 a
    /// purchase's preparation)
    /// and the routine (`Payment::encode`, `Run::encode`, `Formation::encode`, `Join::encode`,
    /// `Builds::encode`, `Hire::encode`, `Shares::encode`, `Visit::encode`, `Meeting::encode`,
    /// `Arrange::encode`, `Ahead::encode`).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        write_count(out, self.queue.len());
        self.queue.iter().for_each(|step| step.encode(out));
        match &self.routine {
            Routine::Payment(payment) => {
                out.push(0);
                payment.encode(out);
            }
            Routine::Run(run) => {
                out.push(1);
                run.encode(out);
            }
            Routine::Formation(formation) => {
                out.push(2);
                formation.encode(out);
            }
            Routine::Join(join) => {
                out.push(3);
                join.encode(out);
            }
            Routine::Build(builds) => {
                out.push(4);
                builds.encode(out);
            }
            Routine::Hire(hire) => {
                out.push(5);
                hire.encode(out);
            }
            Routine::Shares(shares) => {
                out.push(6);
                shares.encode(out);
            }
            Routine::Visit(visit) => {
                out.push(7);
                visit.encode(out);
            }
            Routine::Meeting(meeting) => {
                out.push(8);
                meeting.encode(out);
            }
            Routine::Arrange(arrange) => {
                out.push(9);
                arrange.encode(out);
            }
            Routine::Ahead(ahead) => {
                out.push(10);
                ahead.encode(out);
            }
        }
    }

    /// The errand [`Self::encode`] wrote, if the bytes are one's.
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let count = reader.word()?;
        let mut queue = Vec::new();
        for _ in 0..count {
            queue.push(Step::decode(reader)?);
        }
        let routine = match reader.take()? {
            [0] => Routine::Payment(Payment::decode(reader)?),
            [1] => Routine::Run(Run::decode(reader)?),
            [2] => Routine::Formation(Formation::decode(reader)?),
            [3] => Routine::Join(Join::decode(reader)?),
            [4] => Routine::Build(Builds::decode(reader)?),
            [5] => Routine::Hire(Hire::decode(reader)?),
            [6] => Routine::Shares(Shares::decode(reader)?),
            [7] => Routine::Visit(Visit::decode(reader)?),
            [8] => Routine::Meeting(Meeting::decode(reader)?),
            [9] => Routine::Arrange(Arrange::decode(reader)?),
            [10] => Routine::Ahead(Ahead::decode(reader)?),
            _ => return None,
        };
        Some(Self { queue, routine })
    }
}

/// An army an errand's command names: of the town screen's two bars a hero's (a visitor's or a
/// garrison hero's) or a town's garrison; the open army dialog's group; since E31 T4b a map
/// garrison's in its exchange.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bar {
    /// A hero's army.
    Hero(HeroId),
    /// A town's garrison, no hero holding it.
    Garrison(TownId),
    /// The open army dialog's group (`ArmyRef::Group`).
    Group,
    /// The army of the open exchange's map garrison (`ArmyRef::MapGarrison`).
    MapGarrison,
}

/// A slot of a [`Bar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct At(pub(super) Bar, pub(super) u8);

impl At {
    /// The engine's slot.
    const fn slot(self) -> ArmySlot {
        let army = match self.0 {
            Bar::Hero(hero) => ArmyRef::Hero(hero),
            Bar::Garrison(town) => ArmyRef::Garrison(town),
            Bar::Group => ArmyRef::Group,
            Bar::MapGarrison => ArmyRef::MapGarrison,
        };
        ArmySlot { army, slot: self.1 }
    }

    /// The slot as the encoding writes it: the bar's tag (u8: 0 a hero, 1 a garrison, 2 the
    /// group, 3 the open exchange's map garrison) and a hero's or a garrison's id (u16), then the
    /// slot (u8).
    fn encode(self, out: &mut Vec<u8>) {
        let (tag, id) = match self.0 {
            Bar::Hero(hero) => (0, Some(hero.raw())),
            Bar::Garrison(town) => (1, Some(town.raw())),
            Bar::Group => (2, None),
            Bar::MapGarrison => (3, None),
        };
        out.push(tag);
        id.iter()
            .for_each(|id| out.extend_from_slice(&id.to_le_bytes()));
        out.push(self.1);
    }

    /// The slot [`Self::encode`] wrote.
    fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let [tag] = reader.take()?;
        let mut id = || reader.take().map(u16::from_le_bytes);
        let bar = match tag {
            0 => Bar::Hero(HeroId::new(id()?)),
            1 => Bar::Garrison(TownId::new(id()?)),
            2 => Bar::Group,
            3 => Bar::MapGarrison,
            _ => return None,
        };
        let [slot] = reader.take()?;
        Some(Self(bar, slot))
    }
}

/// A command of an errand's batch: the human's, as the engine takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    /// Builds a building (`TownCommand::Build`).
    Build(TownId, BuildingId),
    /// Opens a town's market window (`TownCommand::Market`).
    Market(TownId),
    /// Trades so many lots of the first resource for the second (`MarketAnswer::Trade`).
    Trade(ResourceId, ResourceId, u32),
    /// Leaves the market window (`MarketAnswer::Leave`).
    Leave,
    /// Opens the hire dialog of a town's building (`TownCommand::Recruit`).
    Recruit(TownId, BuildingId),
    /// Buys so many of a creature in the hire dialog (`HireAnswer::Buy`).
    Buy(CreatureTypeId, u32),
    /// Closes the hire dialog (`HireAnswer::Close`): a map dwelling's of several creatures stays
    /// open (a town's closes after its purchase since E09 T87, GAM-DEC-008).
    Close,
    /// Moves a stack (`ArmyCommand::Move`: into an empty slot, onto its creature's stack, else
    /// the two swap).
    Move(At, At),
    /// Splits a stack, leaving so many in the second slot (`ArmyCommand::Split`).
    Split(At, At, u32),
    /// Dismisses a stack (`ArmyCommand::Dismiss`).
    Dismiss(At),
    /// Closes the open army dialog (`Answer::Close`), losing what its group holds.
    CloseDialog,
    /// Hires the player's tavern hero in a slot at a town (`TownCommand::Hire`).
    Hire(TownId, u8),
    /// Gives so many of a resource to a player (`MarketAnswer::Transfer`).
    Transfer(ResourceId, u32, PlayerId),
    /// Asks a human ally for a resource (`MarketAnswer::Ask`).
    Ask(ResourceId, PlayerId),
    /// Buys a spell book at a town's Mage Guild for its visitor (`TownCommand::BuySpellBook`).
    Book(TownId),
    /// Buys the war machine a town's building sells for its visitor (`TownCommand::BuyWarMachine`).
    Machine(TownId, BuildingId),
    /// Opens a town's Magic University for a hero (`TownCommand::University`).
    University(TownId, HeroId),
    /// Buys the University's skill of a slot (`UniversityAnswer::Buy`).
    Learn(u8),
    /// Leaves the University (`UniversityAnswer::Leave`).
    Graduate,
    /// Opens a town's screen: its buildings visited, its guild's spells learned (`TownCommand::Open`).
    Open(TownId),
    /// Moves an artifact from a place of a hero to a place of a hero (`Manage::Artifact`).
    Artifact((HeroId, ArtifactPlace), (HeroId, ArtifactPlace)),
    /// Buys the open market's stock entry paying in a resource (`MarketAnswer::Buy`).
    Purchase(u8, ResourceId),
    /// Upgrades the stack in a slot of a town's visitor into a creature (`TownCommand::Upgrade`).
    Upgrade(TownId, u8, CreatureTypeId),
    /// Assembles the combination of the part a hero wears at a position (`Manage::Assemble`).
    Assemble(HeroId, Position),
}

impl Step {
    /// The engine's command.
    pub(super) fn command(self) -> GameCommand {
        match self {
            Self::Build(town, building) => GameCommand::Town(TownCommand::Build { town, building }),
            Self::Market(town) => GameCommand::Town(TownCommand::Market { town }),
            Self::Trade(give, take, lots) => {
                GameCommand::Answer(Answer::Market(MarketAnswer::Trade { give, take, lots }))
            }
            Self::Leave => GameCommand::Answer(Answer::Market(MarketAnswer::Leave)),
            Self::Recruit(town, building) => {
                GameCommand::Town(TownCommand::Recruit { town, building })
            }
            Self::Buy(creature, amount) => {
                GameCommand::Answer(Answer::Hire(HireAnswer::Buy { creature, amount }))
            }
            Self::Close => GameCommand::Answer(Answer::Hire(HireAnswer::Close)),
            Self::Move(from, to) => army(ArmyCommand::Move {
                from: from.slot(),
                to: to.slot(),
            }),
            Self::Split(from, to, count) => army(ArmyCommand::Split {
                from: from.slot(),
                to: to.slot(),
                count,
            }),
            Self::Dismiss(at) => army(ArmyCommand::Dismiss { at: at.slot() }),
            Self::CloseDialog => GameCommand::Answer(Answer::Close),
            Self::Hire(town, slot) => GameCommand::Town(TownCommand::Hire { town, slot }),
            Self::Transfer(resource, amount, to) => {
                GameCommand::Answer(Answer::Market(MarketAnswer::Transfer {
                    resource,
                    amount,
                    to,
                }))
            }
            Self::Ask(resource, to) => {
                GameCommand::Answer(Answer::Market(MarketAnswer::Ask { resource, to }))
            }
            Self::Book(town) => GameCommand::Town(TownCommand::BuySpellBook { town }),
            Self::Machine(town, building) => {
                GameCommand::Town(TownCommand::BuyWarMachine { town, building })
            }
            Self::University(town, hero) => {
                GameCommand::Town(TownCommand::University { town, hero })
            }
            Self::Learn(slot) => {
                GameCommand::Answer(Answer::University(UniversityAnswer::Buy(slot)))
            }
            Self::Graduate => GameCommand::Answer(Answer::University(UniversityAnswer::Leave)),
            Self::Open(town) => GameCommand::Town(TownCommand::Open { town }),
            Self::Artifact(from, to) => GameCommand::Manage(Manage::Artifact { from, to }),
            Self::Purchase(entry, pay) => {
                GameCommand::Answer(Answer::Market(MarketAnswer::Buy { entry, pay }))
            }
            Self::Upgrade(town, slot, target) => GameCommand::Town(TownCommand::Upgrade {
                town,
                army: TownArmy::Visitor,
                slot,
                target,
            }),
            Self::Assemble(hero, at) => GameCommand::Manage(Manage::Assemble { hero, at }),
        }
    }

    /// Whether the engine takes the step now: an army command as its legal listings list it (a
    /// move or a dismissal by the management of its stack's bar, `legal_management` of a hero or
    /// of the open army dialog's hero for its group, `legal_town_management` of a garrison; a
    /// split by its range, `split_range`); since E31 T3f an artifact's move and since `AI-STUB-37`
    /// was narrowed an assembly as `legal_management` of its hero lists it; any other step as its
    /// batch computed it.
    fn accepted(self, ctx: &Ctx<'_>) -> bool {
        let actor = Actor::Player(ctx.player);
        let (state, rules) = (ctx.state, ctx.rules);
        let (from, command) = match self {
            Self::Artifact(from, to) => {
                let listed = legal_management(state, rules, actor, from.0);
                return listed.contains(&Manage::Artifact { from, to });
            }
            Self::Assemble(hero, at) => {
                let listed = legal_management(state, rules, actor, hero);
                return listed.contains(&Manage::Assemble { hero, at });
            }
            Self::Move(from, to) => (
                from,
                ArmyCommand::Move {
                    from: from.slot(),
                    to: to.slot(),
                },
            ),
            Self::Dismiss(at) => (at, ArmyCommand::Dismiss { at: at.slot() }),
            Self::Split(from, to, count) => {
                let range = split_range(state, rules, actor, (from.slot(), to.slot()));
                return range.is_some_and(|range| range.contains(&count));
            }
            _ => return true,
        };
        let listed = match from.0 {
            Bar::Hero(hero) => legal_management(state, rules, actor, hero),
            Bar::Garrison(town) => legal_town_management(state, rules, actor, town),
            Bar::Group => state
                .army_dialog(ctx.player)
                .map_or(Vec::new(), |(hero, _)| {
                    legal_management(state, rules, actor, hero)
                }),
            Bar::MapGarrison => state.exchange(ctx.player).map_or(Vec::new(), |exchange| {
                legal_management(state, rules, actor, exchange.hero)
            }),
        };
        listed.contains(&Manage::Army(command))
    }

    /// The step as the encoding writes it: its tag (u8, the variants' order from 0) and its
    /// fields: a town, a hero, a resource and a creature as u16, a building, a slot, a stock entry
    /// and a player as u8, a count and an amount as u32, a slot of a bar as [`At::encode`], an
    /// artifact's place as its hero (u16), its kind (u8: 0 worn, 1 the backpack) and its index (u8),
    /// an assembly's hero (u16) and position (u8).
    fn encode(self, out: &mut Vec<u8>) {
        let tag: u8 = match self {
            Self::Build(..) => 0,
            Self::Market(_) => 1,
            Self::Trade(..) => 2,
            Self::Leave => 3,
            Self::Recruit(..) => 4,
            Self::Buy(..) => 5,
            Self::Close => 6,
            Self::Move(..) => 7,
            Self::Split(..) => 8,
            Self::Dismiss(_) => 9,
            Self::CloseDialog => 10,
            Self::Hire(..) => 11,
            Self::Transfer(..) => 12,
            Self::Book(_) => 13,
            Self::Machine(..) => 14,
            Self::University(..) => 15,
            Self::Learn(_) => 16,
            Self::Graduate => 17,
            Self::Open(_) => 18,
            Self::Artifact(..) => 19,
            Self::Purchase(..) => 20,
            Self::Upgrade(..) => 21,
            Self::Assemble(..) => 22,
            Self::Ask(..) => 23,
        };
        out.push(tag);
        match self {
            Self::Build(town, building)
            | Self::Recruit(town, building)
            | Self::Machine(town, building) => {
                out.extend_from_slice(&town.raw().to_le_bytes());
                out.push(building.raw());
            }
            Self::Market(town) | Self::Book(town) | Self::Open(town) => {
                out.extend_from_slice(&town.raw().to_le_bytes());
            }
            Self::University(town, hero) => {
                out.extend_from_slice(&town.raw().to_le_bytes());
                out.extend_from_slice(&hero.raw().to_le_bytes());
            }
            Self::Learn(slot) => out.push(slot),
            Self::Trade(give, take, lots) => {
                out.extend_from_slice(&give.raw().to_le_bytes());
                out.extend_from_slice(&take.raw().to_le_bytes());
                out.extend_from_slice(&lots.to_le_bytes());
            }
            Self::Buy(creature, amount) => {
                out.extend_from_slice(&creature.raw().to_le_bytes());
                out.extend_from_slice(&amount.to_le_bytes());
            }
            Self::Move(from, to) => {
                from.encode(out);
                to.encode(out);
            }
            Self::Split(from, to, count) => {
                from.encode(out);
                to.encode(out);
                out.extend_from_slice(&count.to_le_bytes());
            }
            Self::Dismiss(at) => at.encode(out),
            Self::Hire(town, slot) => {
                out.extend_from_slice(&town.raw().to_le_bytes());
                out.push(slot);
            }
            Self::Transfer(resource, amount, to) => {
                out.extend_from_slice(&resource.raw().to_le_bytes());
                out.extend_from_slice(&amount.to_le_bytes());
                out.push(to.raw());
            }
            Self::Ask(resource, to) => {
                out.extend_from_slice(&resource.raw().to_le_bytes());
                out.push(to.raw());
            }
            Self::Artifact(from, to) => {
                place(from, out);
                place(to, out);
            }
            Self::Purchase(entry, pay) => {
                out.push(entry);
                out.extend_from_slice(&pay.raw().to_le_bytes());
            }
            Self::Upgrade(town, slot, target) => {
                out.extend_from_slice(&town.raw().to_le_bytes());
                out.push(slot);
                out.extend_from_slice(&target.raw().to_le_bytes());
            }
            Self::Assemble(hero, Position(at)) => {
                out.extend_from_slice(&hero.raw().to_le_bytes());
                out.push(u8::try_from(at).unwrap_or(u8::MAX));
            }
            Self::Leave | Self::Close | Self::CloseDialog | Self::Graduate => {}
        }
    }

    /// The step [`Self::encode`] wrote, if the bytes are one's (a building past the record's
    /// most refused).
    fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let [tag] = reader.take()?;
        let id = |reader: &mut Reader<'_>| reader.take().map(u16::from_le_bytes);
        let building = |reader: &mut Reader<'_>| {
            let [raw] = reader.take()?;
            BuildingId::from_index(raw.into())
        };
        let step = match tag {
            0 | 4 | 14 => {
                let town = TownId::new(id(reader)?);
                let building = building(reader)?;
                match tag {
                    0 => Self::Build(town, building),
                    4 => Self::Recruit(town, building),
                    _ => Self::Machine(town, building),
                }
            }
            1 => Self::Market(TownId::new(id(reader)?)),
            13 => Self::Book(TownId::new(id(reader)?)),
            18 => Self::Open(TownId::new(id(reader)?)),
            15 => Self::University(TownId::new(id(reader)?), HeroId::new(id(reader)?)),
            16 => Self::Learn(reader.take::<1>()?[0]),
            17 => Self::Graduate,
            2 => Self::Trade(
                ResourceId::from_raw(id(reader)?),
                ResourceId::from_raw(id(reader)?),
                reader.word()?,
            ),
            3 => Self::Leave,
            5 => Self::Buy(CreatureTypeId::from_raw(id(reader)?), reader.word()?),
            6 => Self::Close,
            7 => Self::Move(At::decode(reader)?, At::decode(reader)?),
            8 => Self::Split(At::decode(reader)?, At::decode(reader)?, reader.word()?),
            9 => Self::Dismiss(At::decode(reader)?),
            10 => Self::CloseDialog,
            11 => {
                let town = TownId::new(id(reader)?);
                let [slot] = reader.take()?;
                Self::Hire(town, slot)
            }
            12 => {
                let resource = ResourceId::from_raw(id(reader)?);
                let amount = reader.word()?;
                let [to] = reader.take()?;
                Self::Transfer(resource, amount, PlayerId::new(to))
            }
            19 => Self::Artifact(read_place(reader)?, read_place(reader)?),
            20 => {
                let [entry] = reader.take()?;
                Self::Purchase(entry, ResourceId::from_raw(id(reader)?))
            }
            21 => {
                let town = TownId::new(id(reader)?);
                let [slot] = reader.take()?;
                Self::Upgrade(town, slot, CreatureTypeId::from_raw(id(reader)?))
            }
            22 => {
                let hero = reader.hero()?;
                let [at] = reader.take()?;
                Self::Assemble(hero, Position(at.into()))
            }
            23 => {
                let resource = ResourceId::from_raw(id(reader)?);
                let [to] = reader.take()?;
                Self::Ask(resource, PlayerId::new(to))
            }
            _ => return None,
        };
        Some(step)
    }
}

/// An artifact's place as [`Step::encode`] writes it.
fn place((hero, at): (HeroId, ArtifactPlace), out: &mut Vec<u8>) {
    out.extend_from_slice(&hero.raw().to_le_bytes());
    let (kind, index) = match at {
        ArtifactPlace::Worn(Position(index)) => (0, index),
        ArtifactPlace::Backpack(index) => (1, index),
    };
    out.extend_from_slice(&[kind, u8::try_from(index).unwrap_or(u8::MAX)]);
}

/// The place [`place`] wrote.
fn read_place(reader: &mut Reader<'_>) -> Option<(HeroId, ArtifactPlace)> {
    let hero = reader.hero()?;
    let [kind, index] = reader.take()?;
    let at = match kind {
        0 => ArtifactPlace::Worn(Position(index.into())),
        1 => ArtifactPlace::Backpack(index.into()),
        _ => return None,
    };
    Some((hero, at))
}

/// An army command as the game takes it.
fn army(command: ArmyCommand) -> GameCommand {
    GameCommand::Manage(Manage::Army(command))
}

#[cfg(test)]
pub(super) mod tests;
