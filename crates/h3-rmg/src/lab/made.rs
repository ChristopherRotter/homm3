//! Steps 4 to 15 on one layout as often as asked (feature `lab`; E30 increment 6's research): the
//! map at step 3's end ([`LabPainted`]), then a map under way ([`LabMap`]) that goes on step by step,
//! each from any state of the original's stream. The steps are the ported ones; only who calls them
//! is the lab's, so a map made here from the run's own state is the run's.

use alloc::vec;
use alloc::vec::Vec;

use h3_content::{
    RMG_BORDER_GUARD_BOTH_SIDES, RMG_COSMETIC, RMG_DELTA_BOUND, RMG_KEYMASTER_COLOUR_UNSET,
    RMG_LEAST_TOWN_SKIPPED, RMG_MONOLITH_CHANNELS_SHARED, RMG_NEUTRAL_TOWN_VALUE,
    RMG_PILE_GUARD_SHIFT, RMG_PILE_UNGUARDED, RMG_PILE_WAY_IN_OTHER_ZONE,
    RMG_ROADS_ONE_WAY_MONOLITHS, RMG_SHIPYARD_SITES_REPEATED, RMG_TOWN_COUNT_BY_ZONE,
    RMG_UNDERGROUND_WIDE_WALLED, RMG_WALLED_SEA_UNKEPT,
};
use h3_kernel::rng::CrtRand;

use crate::cells::Cells;
use crate::choose::ChooseInput;
use crate::generate::{Frame, GenerateError, GeneratedMap, NoTrace, StepState, Stream};
use crate::generators::{GeneratorInput, ObjectGenerators};
use crate::guards::guard_value;
use crate::hooks::quest_artifacts;
use crate::junctions::{JunctionInput, junctions};
use crate::layout::ZoneGenerator;
use crate::mines::{MineInput, Mined, mines};
use crate::objects::Objects;
use crate::obstacles::{ObstacleFill, ObstacleInput, ObstaclePlan, obstacles};
use crate::part::GUARD_STRENGTHS;
use crate::partition::Partition;
use crate::plan::{Connected, PlanInput, plan, rejoin};
use crate::rivers::{RiverInput, rivers};
use crate::roads::{RoadInput, roads};
use crate::rock::{shores, underground};
use crate::teams::{Colours, Teams, TeamsInput, colours, teams};
use crate::template::KeptTemplate;
use crate::towns::{Placed, TownCounts, TownInput, counted, towns};
use crate::treasures::{PileInput, TreasureInput, Treasured, treasures};

/// The map at step 3's end, its towns to come.
#[derive(Clone, Copy)]
#[allow(missing_debug_implementations)] // What the steps read of the run says nothing printed.
pub struct LabPainted<'a> {
    pub(crate) frame: &'a Frame<'a>,
    pub(crate) rand: CrtRand,
    pub(crate) template: &'a KeptTemplate,
    pub(crate) zones: &'a [ZoneGenerator],
    pub(crate) cells: &'a Cells,
    pub(crate) partition: &'a Partition,
}

impl<'a> LabPainted<'a> {
    /// The map to go on with, the stream where the run has it.
    pub fn map(&self) -> LabMap<'a> {
        let frame = self.frame;
        let (part, tables, run) = (frame.part, frame.tables, frame.run);
        let mut objects = Objects::new(
            part.object_templates(),
            &tables.object_settings,
            run.format,
            self.zones.len(),
        );
        let generators = ObjectGenerators::new(
            &tables.objects,
            &GeneratorInput {
                format: run.format,
                creatures: frame.guards.creatures,
                spells: frame.spells,
                neutral_town_value: frame.quirks.is_enabled(RMG_NEUTRAL_TOWN_VALUE),
            },
            &mut objects,
        );
        let name = part.templates().get(self.template.index);
        LabMap {
            frame,
            rand: self.rand,
            step: 3,
            map: GeneratedMap {
                settings: *run,
                report: None,
                seed: frame.seed,
                template: self.template.clone(),
                template_name: name.map_or_else(Default::default, |t| t.name.clone()),
                positions: *frame.positions,
                banned_heroes: tables.banned_heroes(run.format),
                cells: self.cells.clone(),
                zones: self.zones.to_vec(),
                partition: self.partition.clone(),
                objects,
                placed: Placed::default(),
                connected: Connected::default(),
                mined: Mined::default(),
                town_counts: TownCounts::default(),
                generators,
                treasured: Treasured::default(),
                colours: Colours::default(),
                teams: Teams::default(),
            },
        }
    }
}

/// What a finished map holds of what its template promises, per zone generator.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LabHeld {
    /// Its towns; its mines by resource; its piles' value, as they were filled, and its land.
    pub towns: Vec<u32>,
    /// The mines.
    pub mines: Vec<[u32; 7]>,
    /// The piles' value.
    pub value: Vec<i64>,
    /// The land cells.
    pub land: Vec<u32>,
    /// The guards whose count is outside what the original may draw for what they guard, those of
    /// piles whose value asks for another guard than they were made for, and all.
    pub guards: [u32; 3],
    /// The piles without a guard whose value asks for one.
    pub bare: u32,
    /// The towns, mines and treasures no start reaches, and all.
    pub lost: [u32; 2],
}

/// The counts the original may give a guard monster (RMG-CON-021): the guarded value's worth of
/// creatures, up to a quarter more or less.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Counts {
    pub middle: i32,
    pub spread: i32,
}

impl Counts {
    /// For a guard of `value` by creatures of AI value `ai`; none without one.
    pub fn of(value: i32, ai: i32) -> Option<Self> {
        let middle = value.wrapping_add(ai / 2).checked_div(ai)?;
        Some(Self {
            middle,
            spread: middle / 4,
        })
    }
}

/// A map under way: what steps 1 to [`LabMap::step`] made, the rest empty.
#[derive(Clone)]
#[allow(missing_debug_implementations)]
pub struct LabMap<'a> {
    pub(super) frame: &'a Frame<'a>,
    pub(super) rand: CrtRand,
    pub(super) step: u8,
    pub(super) map: GeneratedMap,
}

impl<'a> LabMap<'a> {
    /// What step 13 reads of the part.
    fn obstacle_input(&self) -> ObstacleInput<'a> {
        let part = self.frame.part;
        ObstacleInput {
            templates: part.object_templates(),
            rows: part.obstacles(),
            cosmetic: self.frame.quirks.is_enabled(RMG_COSMETIC),
        }
    }
}

impl LabMap<'_> {
    /// The last step made.
    pub const fn step(&self) -> u8 {
        self.step
    }

    /// The map so far. From step 4 on it knows its starts, so it can be measured.
    pub const fn map(&self) -> &GeneratedMap {
        &self.map
    }

    /// The steps to come draw from `seed`.
    pub const fn reseed(&mut self, seed: u32) {
        self.rand = CrtRand::new(seed);
    }

    /// The steps up to `last`, 15 the last there is; with it the teams' draw.
    ///
    /// # Errors
    ///
    /// The step's own, as [`crate::generate`]'s.
    pub fn to(&mut self, last: u8) -> Result<(), GenerateError> {
        while self.step < last.min(15) {
            let mut trace = NoTrace;
            let mut stream = Stream::from(self.rand, &mut trace);
            self.next(&mut stream)?;
            self.step += 1;
            self.rand = stream.rand();
        }
        Ok(())
    }

    /// The next step.
    fn next(&mut self, stream: &mut Stream<'_, NoTrace>) -> Result<(), GenerateError> {
        let Frame {
            tables,
            quirks,
            run,
            guards,
            positions,
            pictures,
            ..
        } = *self.frame;
        let input = self.obstacle_input();
        let m = &mut self.map;
        let cosmetic = quirks.is_enabled(RMG_COSMETIC);
        match self.step + 1 {
            step @ (4 | 5) => {
                let input = TownInput {
                    zones: &m.template.zones,
                    positions,
                    format: run.format,
                    least_town_skipped: quirks.is_enabled(RMG_LEAST_TOWN_SKIPPED),
                };
                let (zones, cells) = (&mut m.zones, &mut m.cells);
                towns(
                    stream,
                    &input,
                    step,
                    zones,
                    cells,
                    &mut m.objects,
                    &mut m.placed,
                )?;
                m.colours = colours(&TeamsInput {
                    generators: &m.zones,
                    zones: &m.template.zones,
                    positions,
                    settings: run,
                })
                .map_err(|error| GenerateError::Positions {
                    template: m.template.index,
                    error,
                })?;
            }
            6 => {
                m.connected = plan(
                    stream,
                    &mut PlanInput {
                        zones: &m.template.zones,
                        connections: &m.template.connections,
                        gens: &m.zones,
                        objects: &mut m.objects,
                        road_targets: &mut m.placed.road_targets,
                        pictures,
                        cosmetic,
                        guards,
                        shipyard_sites_repeated: quirks.is_enabled(RMG_SHIPYARD_SITES_REPEATED),
                        underground_wide_walled: quirks.is_enabled(RMG_UNDERGROUND_WIDE_WALLED),
                        monolith_channels_shared: quirks.is_enabled(RMG_MONOLITH_CHANNELS_SHARED),
                        border_guard_both_sides: quirks.is_enabled(RMG_BORDER_GUARD_BOTH_SIDES),
                        keymaster_colour_unset: quirks.is_enabled(RMG_KEYMASTER_COLOUR_UNSET),
                        walled_sea_unkept: quirks.is_enabled(RMG_WALLED_SEA_UNKEPT),
                    },
                    &mut m.cells,
                )?;
            }
            7 => junctions(
                stream,
                &JunctionInput {
                    zones: &m.template.zones,
                    gens: &m.zones,
                    passages: &m.connected.passages,
                    objects: &m.objects,
                },
                &mut m.cells,
            )?,
            8 => {
                let input = MineInput {
                    zones: &m.template.zones,
                    gens: &m.zones,
                    guards,
                };
                m.mined = mines(stream, &input, &mut m.cells, &mut m.objects)?;
                self.count_towns();
            }
            9 => rejoin(stream, &m.zones, &mut m.objects, &mut m.cells)?,
            10 => {
                let (limits, quests) = (tables.type_limits(), quest_artifacts(self.frame.core));
                m.treasured = treasures(
                    stream,
                    &TreasureInput {
                        zones: &m.template.zones,
                        connections: &m.template.connections,
                        gens: &m.zones,
                        pile: PileInput {
                            choose: ChooseInput {
                                generators: &m.generators,
                                limits: &limits,
                                towns: &m.town_counts,
                            },
                            guards,
                            pile_unguarded: quirks.is_enabled(RMG_PILE_UNGUARDED),
                            pile_guard_shift: quirks.is_enabled(RMG_PILE_GUARD_SHIFT),
                            pile_way_in_other_zone: quirks.is_enabled(RMG_PILE_WAY_IN_OTHER_ZONE),
                        },
                        quests: &quests,
                    },
                    &mut m.cells,
                    &mut m.objects,
                    &mut m.banned_heroes,
                )?;
            }
            11 if run.two_levels => {
                underground(stream, pictures, cosmetic, &m.zones, &mut m.cells)?;
            }
            11 => {}
            12 => shores(&mut m.cells),
            13 => obstacles(stream, &input, &mut m.cells, &mut m.objects)?,
            14 => roads(
                stream,
                &RoadInput {
                    targets: &m.placed.road_targets,
                    one_way: &m.connected.one_way,
                    two_way: &m.connected.two_way,
                    cosmetic,
                    one_way_monoliths: quirks.is_enabled(RMG_ROADS_ONE_WAY_MONOLITHS),
                },
                &m.objects,
                &mut m.cells,
            )?,
            _ => {
                rivers(
                    stream,
                    &RiverInput {
                        delta_bound: quirks.is_enabled(RMG_DELTA_BOUND),
                        cosmetic,
                        // As the lab's runs, the original's generator on another layout.
                        leaves_out: false,
                    },
                    &mut m.objects,
                    &mut m.cells,
                )?;
                m.teams = teams(stream, run, &m.colours)?;
            }
        }
        Ok(())
    }

    /// What the map holds, as a trace gets it at a step's end.
    pub fn state(&self) -> StepState<'_> {
        let m = &self.map;
        let connected = (self.step >= 6).then_some(&m.connected);
        StepState::new(
            &m.template,
            &m.cells,
            &m.zones,
            m.objects.placed(),
            connected,
        )
    }

    /// The obstacles' plan at step 10's end ([`crate::Trace::plan_obstacles`]).
    pub fn obstacle_plan(&mut self) -> ObstaclePlan<'_> {
        ObstaclePlan::new(&mut self.map.cells, self.map.objects.placed())
    }

    /// The obstacles as step 13 or 14 left them, for `then` to change
    /// ([`crate::Trace::refine_obstacles`]).
    pub(super) fn obstacle_fill(&mut self, then: &mut dyn FnMut(&mut ObstacleFill<'_>)) {
        let input = self.obstacle_input();
        let mut fill = ObstacleFill::new(&input, &mut self.map.cells, &mut self.map.objects);
        then(&mut fill);
        fill.finish();
    }

    /// The guards' counts as `other` has them, a map of the same objects.
    pub(super) fn count_as(&mut self, other: &Self) {
        let (m, o) = (&mut self.map, &other.map);
        m.connected.monsters.clone_from(&o.connected.monsters);
        m.mined.monsters.clone_from(&o.mined.monsters);
        m.treasured.monsters.clone_from(&o.treasured.monsters);
    }

    /// Every guard monster's count drawn again from `seed` as the original draws it, its creature,
    /// its place and the value it guards kept.
    pub fn redraw_guards(&mut self, seed: u32) {
        self.redraw_some_guards(seed, 1);
    }

    /// The same of one guard in `part`, which ones drawn too.
    pub(super) fn redraw_some_guards(&mut self, seed: u32, part: u32) {
        let mut rand = CrtRand::new(seed);
        for (range, monster) in self.guards() {
            let mut draw = || rand.rand().cast_signed() % (range.spread + 1);
            let count = range.middle + draw() - draw();
            if part <= 1 || rand.rand().is_multiple_of(part) {
                *monster = count;
            }
        }
    }

    /// What the map holds of its template's promises, and whether all of it can be reached.
    pub fn held(&self, travels: &crate::Travels) -> LabHeld {
        let m = &self.map;
        let zones = m.zones.len();
        let mut out = LabHeld {
            towns: vec![0; zones],
            mines: vec![[0; 7]; zones],
            value: vec![0; zones],
            land: vec![0; zones],
            ..LabHeld::default()
        };
        for c in m.cells.cells() {
            let zone = usize::from(c.zone_byte());
            if let Some(land) = out.land.get_mut(zone).filter(|_| c.land() < 8) {
                *land += 1;
            }
        }
        for t in &m.placed.towns {
            out.towns[t.zone] += 1;
        }
        let at = |object: usize| {
            let o = m.objects.placed()[object];
            let shape = m.objects.prototypes()[o.prototype].shape;
            let [x, y, z] = o.position;
            let cell = m
                .cells
                .get(x - shape.entrance[0], y - shape.entrance[1], z)?;
            Some(usize::from(cell.zone_byte())).filter(|&z| z < zones)
        };
        for &mine in &m.mined.mines {
            if let Some(zone) = at(mine) {
                out.mines[zone][m.objects.placed()[mine].subclass as usize % 7] += 1;
            }
        }
        let creatures = self.frame.guards.creatures;
        let lists = [
            &m.connected.monsters,
            &m.mined.monsters,
            &m.treasured.monsters,
        ];
        for g in lists.into_iter().flatten() {
            out.guards[2] += 1;
            let creature = m.objects.placed()[g.object].subclass as usize;
            let ai = creatures.get(creature).map_or(0, |c| c.ai_value);
            let value = m.objects.guard_value(g.serial);
            let pile = m.treasured.groups.piles().iter();
            let pile = pile.rev().find(|p| p.guard == Some(g.object));
            let asked = pile.and_then(|p| Some(self.asked(p.value(), at(g.object)?)));
            if asked.is_some() && asked != value {
                out.guards[1] += 1;
            }
            let counts = asked.or(value).and_then(|v| Counts::of(v, ai));
            let far = counts.is_none_or(|c| (g.count - c.middle).abs() > c.spread);
            let fits = creatures
                .get(creature)
                .zip(asked.or(value))
                .is_some_and(|(c, v)| {
                    let middle = (c.counts[0] + c.counts[1]) / 2;
                    ai.wrapping_mul(middle) <= v && v <= ai.wrapping_mul(100)
                });
            if far || !fits {
                out.guards[0] += 1;
            }
        }
        for p in m.treasured.groups.piles() {
            let Some(zone) = p.treasures.first().and_then(|t| at(t.0)) else {
                continue;
            };
            out.value[zone] += i64::from(p.value());
            out.bare += u32::from(p.guard.is_none() && self.asked(p.value(), zone) > 0);
        }
        for s in &travels.sites {
            out.lost[0] += u32::from(s.times.iter().all(|&t| t == crate::NEVER));
            out.lost[1] += 1;
        }
        out
    }

    /// The guard value a pile of `value` asks for in zone generator `zone` (RMG-TRS-006); 0 none.
    pub(super) fn asked(&self, value: i32, zone: usize) -> i32 {
        let zone = &self.map.template.zones[self.map.zones[zone].zone];
        let guards = &self.frame.guards;
        match zone.strength.value() {
            0 => 0,
            strength => {
                let index = (strength + guards.strength - 3).clamp(0, GUARD_STRENGTHS as i32 - 1);
                guard_value(value, index, guards.values)
            }
        }
    }

    /// Every guard monster made: what counts the original's rule may give it, and its count.
    fn guards(&mut self) -> impl Iterator<Item = (Counts, &mut i32)> {
        let m = &mut self.map;
        let (objects, creatures) = (&m.objects, self.frame.guards.creatures);
        let lists = [
            &mut m.connected.monsters,
            &mut m.mined.monsters,
            &mut m.treasured.monsters,
        ];
        lists.into_iter().flatten().filter_map(|g| {
            let value = objects.guard_value(g.serial)?;
            let creature = objects.placed().get(g.object)?.subclass as usize;
            let counts = Counts::of(value, creatures.get(creature)?.ai_value)?;
            Some((counts, &mut g.count))
        })
    }

    /// The towns counted after step 8, which step 10 reads.
    pub(super) fn count_towns(&mut self) {
        let m = &mut self.map;
        m.town_counts = counted(
            &m.zones,
            &m.placed.towns,
            m.objects.placed(),
            self.frame.quirks.is_enabled(RMG_TOWN_COUNT_BY_ZONE),
        );
    }
}
