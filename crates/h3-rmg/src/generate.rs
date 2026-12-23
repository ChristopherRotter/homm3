//! `generate`'s frame (ADR-0029 points 2, 7 and 8; survey `docs/rules/surveys/E14-generator.md`
//! §1.2 to §1.5): the run's adjustments, the seed, water's Random, the templates kept and drawn,
//! the banned heroes and the positions, the generator's map, then the steps (step 1 since E14
//! T3c, step 2 since T3d, step 3 since T3e), each draw and each step's end reported to a
//! [`Trace`]. Steps 4 and 5, the towns, since T4b; step 6's obstacle plan (the lanes, the zone
//! walls, the cells of no zone, the islets, the joining, the shores' seal) since T4c, its
//! connections since T4d1 (by land, by a shipyard, by gates, by monoliths), their Border Guards
//! since T4d2; step 7, the junction zones, since T4e; step 8, the mines, the towns counted and
//! step 9, the joining again, since T5b; step 10, the treasures, since T5d (its placed hooks
//! since T5e); step 11, the underground's rock, step 12, the shores, and step 13, the obstacles,
//! since T6b; step 14, the roads, since T6c; step 15, the rivers, since T6d1; the teams' draw, the
//! writer's draws, since T6d2; the writer's content comes with increment 7.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use h3_content::{
    Quirks, RMG_BORDER_GUARD_BOTH_SIDES, RMG_COSMETIC, RMG_DELTA_BOUND, RMG_EDGE_WALK_CHORD,
    RMG_FILL_START_ON_BORDER, RMG_FORMAT_CONTENT, RMG_KEYMASTER_COLOUR_UNSET,
    RMG_LEAST_TOWN_SKIPPED, RMG_MONOLITH_CHANNELS_SHARED, RMG_NEUTRAL_TOWN_VALUE,
    RMG_PARTITION_UNITS, RMG_PILE_GUARD_SHIFT, RMG_PILE_UNGUARDED, RMG_PILE_WAY_IN_OTHER_ZONE,
    RMG_ROADS_ONE_WAY_MONOLITHS, RMG_ROE_GUARD_WALK, RMG_ROE_MONSTER_TOWN_BYTE,
    RMG_SHIPYARD_SITES_REPEATED, RMG_TERRAIN_TOWNS_COUNT, RMG_TOWN_COUNT_BY_ZONE,
    RMG_UNDERGROUND_WIDE_WALLED, RMG_UNOWNED_START_SEVENTH, RMG_WALLED_SEA_UNKEPT,
    RMG_ZONE_MEMORY_MODEL, Ruleset,
};
use h3_kernel::rng::CrtRand;

use crate::attempts::{FinishedReport, attempts, unseated};
use crate::cells::Cells;
use crate::choose::ChooseInput;
use crate::generators::{GeneratorInput, GeneratorSpell, ObjectGenerators, generator_spells};
use crate::guards::{GuardInput, guard_creatures};
use crate::hooks::quest_artifacts;
use crate::junctions::{JunctionFault, JunctionInput, junctions};
use crate::layout::{LayoutInput, ZoneGenerator, lay_out};
use crate::mines::{MineInput, Mined, mines};
use crate::objectives::{Generator, LayoutReport, Objectives};
use crate::objects::{Object, ObjectFault, Objects};
use crate::obstacles::{ObstacleInput, PlanMark, obstacles};
use crate::painter::{PaintFault, Pictures};
use crate::part::{GeneratorTables, RmgRuleset};
use crate::partition::{
    MemoryZone, Partition, PartitionFault, PartitionInput, ZoneMemory, partition,
};
use crate::placement::{Placement, Probe};
use crate::plan::{Connected, PlanInput, plan, rejoin};
use crate::repair::Repair;
use crate::rivers::{RiverFault, RiverInput, rivers};
use crate::roads::{RoadFault, RoadInput, roads};
use crate::rock::{shores, underground};
use crate::settings::{COLOURS, Settings, SettingsError, Water};
use crate::teams::{Colours, Teams, TeamsInput, colours, teams};
use crate::template::{Fit, KeptTemplate, PositionError, kept_templates, positions};
use crate::terrain::{TerrainFault, TerrainInput, paint};
use crate::thicket::{Held, Thicket, guards, hold, starts};
use crate::towns::{Placed, TownCounts, TownInput, counted, towns};
use crate::treasures::{PileInput, TreasureInput, Treasured, treasures};

/// The generator's version (ADR-0029 point 7): bumped whenever the same rmg part, profile,
/// settings and seed can give another map (2: E14 T7e, `strict-fixed`'s maps: an RoE map's
/// Conflux choice Random, RMG-QUIRK-32; a monolith's Border Guard marks no cell holding an object,
/// RMG-QUIRK-27; the templates kept by their owned starts, RMG-QUIRK-24).
pub const RMG_GENERATOR_VERSION: u32 = 2;

/// The call site of water's Random draw (`rmg_generator_create`, `rmg_water_draw`).
pub const SITE_WATER: u32 = 0x0053_7C89;

/// The call site of the template's draw (`rmg_generate_map`, `rmg_template_draw`).
pub const SITE_TEMPLATE: u32 = 0x0054_9975;

/// What the generation holds at a step's end, as the comparison seam reads it (ADR-0029 point
/// 8): the generator's map and its placed objects (the oracle's dump of that step,
/// [`StepState::dump`]) and the zone generators (its `layout.txt` after step 1; none before); the
/// template and step 6's connections with them, for the objectives' measure
/// ([`crate::LayoutMeasure`]).
#[derive(Debug, Clone, Copy)]
pub struct StepState<'a> {
    /// The drawn template as kept (from step 2 on its water zones and their connections
    /// appended).
    pub template: &'a KeptTemplate,
    /// Each start position's colour (RMG-TPL-008).
    pub positions: &'a [Option<u8>; COLOURS],
    /// The generator's map.
    pub cells: &'a Cells,
    /// The zone generators.
    pub zones: &'a [ZoneGenerator],
    /// The placed objects (the generator's +0xEC4; none before step 4).
    pub objects: &'a [Object],
    /// What step 6's connections left (none before step 6).
    pub connected: Option<&'a Connected>,
}

impl<'a> StepState<'a> {
    pub(crate) const fn new(
        template: &'a KeptTemplate,
        positions: &'a [Option<u8>; COLOURS],
        cells: &'a Cells,
        zones: &'a [ZoneGenerator],
        objects: &'a [Object],
        connected: Option<&'a Connected>,
    ) -> Self {
        Self {
            template,
            positions,
            cells,
            zones,
            objects,
            connected,
        }
    }

    /// The phase oracle's dump of the map and the placed objects after `step` ([`Cells::dump`]).
    pub fn dump(&self, step: u8) -> Vec<u8> {
        self.cells.dump(step, self.objects)
    }
}

/// Where the generation reports its draws and steps (ADR-0029 point 8): the comparison seam with
/// the phase oracle (`docs/lanes/rmg/ORACLE.md`). [`NoTrace`] in play.
pub trait Trace {
    /// A `rand()` drawn at `site` (the call's address in `Heroes3.exe`) that returned `value`,
    /// as the phase oracle's log line `<site> <value>` gives it.
    fn draw(&mut self, site: u32, value: u32);
    /// The end of `step` and what it left: 0 the frame before step 1 (the setup, the template,
    /// the positions; the oracle's dump 0), 1 to 15 the steps.
    fn step_end(&mut self, step: u8, state: StepState<'_>);
    /// The bytes step 2's `index`-th zone (in the call order, from 0: each level's temporary
    /// zone, then its water zones) holds unwritten (RMG-QUIRK-1, in `faithful` only): none, the
    /// oracle model's own ([`ZoneMemory::TEMPORARY`], [`ZoneMemory::WATER`]). The comparison
    /// with the phase oracle gives the measured ones (`zones.txt`).
    fn zone_memory(&mut self, _kind: MemoryZone, _index: usize) -> Option<ZoneMemory> {
        None
    }
    /// What repairs a map [`Trace::lay_out`] has laid out (feature `lab`), as it does an objective
    /// one's; none, the original's borders.
    #[cfg(feature = "lab")]
    fn repair(&self) -> Option<crate::LabRepair> {
        None
    }
    /// The lab's own layout (feature `lab`, off in play; E30 decision 4): step 1's zone generators
    /// scaled to the map, before their terrains are drawn, whose positions, levels and sizes a
    /// variant may replace. Nothing checks what it leaves: each position on the map and, on its
    /// level, no other zone's. `probe` draws any layout's map without the run noticing.
    #[cfg(feature = "lab")]
    fn lay_out(
        &mut self,
        _input: crate::LabInput<'_>,
        _zones: &mut [ZoneGenerator],
        _probe: &mut crate::LabProbe<'_>,
    ) {
    }
    /// The objective generator's attempt `number` (from 0) begins, a whole run whose tries and steps
    /// follow (RMG-AIM-029). The original's generator has no attempts.
    fn attempt_begins(&mut self, _number: u8) {}
    /// The objective generator's try `number` (from 0) begins with its `layout`, a placement per
    /// zone (ADR-0032 point 3): the draws and the ends of steps 1 to 6 up to the next try or
    /// [`Trace::try_kept`] are its own. `probe` draws any layout's map without the run noticing.
    /// The original's generator has no tries.
    fn try_begins(&mut self, _number: u8, _layout: &[Placement], _probe: &mut dyn Probe) {}
    /// An objective map about to be repaired: what `step`, 2 or with islands 3 too, drew as the
    /// original's does. In step 2 that is what the probe shows of the layout; in step 3 it is not where
    /// step 2's repair has changed the islands' zones, by pockets no fill reached or a gate's ground.
    /// The step's end follows with the repair in it.
    fn before_repair(&mut self, _step: u8, _cells: &Cells, _zones: &[ZoneGenerator]) {}
    /// The try the run goes on from, once every one was made: steps 7 to 15 are its own.
    fn try_kept(&mut self, _report: &LayoutReport) {}
    /// The objective generator's redraw `number` (from 1) on the layout of the try kept begins: steps
    /// 4 to 15 once more, from the end of its step 3 (RMG-AIM-030). The recounts after the last draw
    /// nothing the original draws and are not told.
    fn redraw_begins(&mut self, _number: u8) {}
    /// The lab's own obstacle plan (feature `lab`, off in play; E30's phase 2): which cells step 13
    /// grows obstacles from (step 11 makes the underground's rock) and which stay free, as step 10
    /// left them. Nothing checks what it leaves: the objects may be cut off.
    #[cfg(feature = "lab")]
    fn plan_obstacles(&mut self, _plan: &mut crate::ObstaclePlan<'_>) {}
    /// The step after whose end the run stops with [`GenerateError::Stopped`]: none in play (every
    /// step runs); a test stops where its check ends (the corpus tests' time, E14 T6c's inbox).
    /// The objective generator stops in its first attempt: in its first try for a step before 6, and
    /// for step 6 once a try is kept.
    fn stop_after(&self) -> Option<u8> {
        None
    }
}

/// The trace that keeps nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoTrace;

impl Trace for NoTrace {
    #[inline]
    fn draw(&mut self, _site: u32, _value: u32) {}
    #[inline]
    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}
}

/// Why a map is not generated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerateError {
    /// The settings are refused.
    Settings(SettingsError),
    /// The rmg part was compiled on another core ruleset.
    Core {
        /// The part's core hash.
        part: u64,
        /// The given core's.
        core: u64,
    },
    /// The rmg part has no generator's tables (a ruleset without `sod`, ADR-0029 point 5).
    NoGenerator,
    /// A limit on the look ([`Objectives::look`]) and a part without the table it is judged by
    /// ([`RmgRuleset::look`]), the original's maps under the ruleset's own rules: the gate would let
    /// every map pass.
    NoLook,
    /// No template fits the settings (the original's code 3, GENRLTXT 752); for the objective
    /// generator also: none that fits has a start zone for every player (RMG-AIM-029).
    NoTemplate,
    /// The template the objective generator was asked for is not among those the settings keep
    /// (ADR-0032 point 2), or not in the table at all.
    TemplateNotKept {
        /// The index asked for.
        template: u16,
    },
    /// The drawn template's start positions index the original's arrays outside (RMG-QUIRK-4).
    Positions {
        /// The template's index in the part's table.
        template: usize,
        /// What went wrong.
        error: PositionError,
    },
    /// Step 1 found no position for a zone (RMG-QUIRK-3: the original's draw divides by zero).
    NoPosition {
        /// The zone's index among the kept zones.
        zone: usize,
    },
    /// Step 1's layout spans nothing (RMG-QUIRK-3: the original's scaling divides by zero).
    LayoutSpan,
    /// Step 2 met on `level` what the original divides by zero at (RMG-QUIRK-3) or reads or
    /// writes outside its arrays or never ends at (RMG-QUIRK-4).
    Partition {
        /// The level.
        level: i32,
        /// What went wrong.
        fault: PartitionFault,
    },
    /// Step 3 met what the original divides by zero at (RMG-QUIRK-3) or reads outside its
    /// arrays or never ends at (RMG-QUIRK-4).
    Terrain(TerrainFault),
    /// A terrain painter after step 3 met what the original divides by zero at (RMG-QUIRK-3) or
    /// never ends at (RMG-QUIRK-4): the first met in the step.
    Paint {
        /// The step.
        step: u8,
        /// What went wrong.
        fault: PaintFault,
    },
    /// A zone generator's box holds no empty cell of its zone to seed its paths from, and no
    /// zone generator before it had one (`rmg_zone_paths_connect` 0x5405D0, steps 6 and 9;
    /// RMG-QUIRK-5: the original seeds them from the stack's bytes).
    NoEmptyCell {
        /// The step.
        step: u8,
        /// The zone generator's index.
        zone: usize,
    },
    /// A step's object placing met what the original divides by zero at (RMG-QUIRK-3), throws at
    /// or reads or writes outside its arrays at (RMG-QUIRK-4): [`Objects::take_fault`] at the
    /// step's end.
    Objects {
        /// The step.
        step: u8,
        /// What went wrong, the first met.
        fault: ObjectFault,
    },
    /// Step 7 met on a junction zone generator's paths what the original divides by zero at
    /// (RMG-QUIRK-3) or reads outside its cells at (RMG-QUIRK-4).
    Junction {
        /// The zone generator's index.
        zone: usize,
        /// What went wrong.
        fault: JunctionFault,
    },
    /// Step 14 met what the original reads or writes outside its arrays at (RMG-QUIRK-4): no
    /// road target, a point off the map, a road painter's fault.
    Roads(RoadFault),
    /// Step 15 met what the original reads or writes outside its arrays at (RMG-QUIRK-4): a
    /// point off the map, a river painter's fault.
    Rivers(RiverFault),
    /// The teams' draw found no team with room for `colour` (RMG-QUIRK-3: the original's draw
    /// divides by zero): a colour playing both human and computer only, a human start's and a
    /// computer start's towns at its position.
    Teams {
        /// The colour, 0 red.
        colour: u8,
    },
    /// So many of the players asked for have no main town of their own on any map the objective
    /// generator made ([`crate::Refusal::NoStart`]), or could have on none it would make: their
    /// positions are no start zone's (RMG-QUIRK-24), or one's without a town of its player's.
    NoStart {
        /// How many, on the first map.
        players: u8,
    },
    /// The trace stopped the run after `step`'s end ([`Trace::stop_after`]; tests only).
    Stopped {
        /// The last step that ended.
        step: u8,
    },
}

impl From<SettingsError> for GenerateError {
    fn from(e: SettingsError) -> Self {
        Self::Settings(e)
    }
}

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Settings(e) => write!(f, "settings: {e}"),
            Self::Core { part, core } => write!(
                f,
                "the rmg part was compiled on core {part:#018x}, not on {core:#018x}"
            ),
            Self::NoGenerator => f.write_str("the rmg part has no generator's tables"),
            Self::NoLook => f.write_str(
                "a limit on the look, and no table of the original's maps under these rules",
            ),
            Self::NoTemplate => f.write_str("no template fits the settings"),
            Self::TemplateNotKept { template } => {
                write!(f, "template {template} does not fit the settings")
            }
            Self::Positions { template, error } => match error {
                PositionError::Outside { zone, position } => write!(
                    f,
                    "template {template}: zone {zone}'s start position {position} is outside 0 to 7"
                ),
                PositionError::Exhausted => write!(
                    f,
                    "template {template}: fewer start positions than the players and computers"
                ),
            },
            Self::NoPosition { zone } => write!(f, "step 1: no position for zone {zone}"),
            Self::LayoutSpan => f.write_str("step 1: the layout spans nothing"),
            Self::Partition { level, fault } => write!(f, "step 2, level {level}: {fault:?}"),
            Self::Terrain(fault) => write!(f, "step 3: {fault:?}"),
            Self::Paint { step, fault } => write!(f, "step {step}, the terrain painter: {fault:?}"),
            Self::NoEmptyCell { step, zone } => write!(
                f,
                "step {step}: zone generator {zone}'s box holds no empty cell of its zone"
            ),
            Self::Objects { step, fault } => write!(f, "step {step}, an object: {fault:?}"),
            Self::Junction { zone, fault } => {
                write!(f, "step 7, junction zone generator {zone}: {fault:?}")
            }
            Self::Roads(fault) => write!(f, "step 14, the roads: {fault:?}"),
            Self::Rivers(fault) => write!(f, "step 15, the rivers: {fault:?}"),
            Self::Teams { colour } => write!(f, "the teams: no team with room for colour {colour}"),
            Self::NoStart { players } => {
                write!(f, "no start for {players} of the players on any map")
            }
            Self::Stopped { step } => write!(f, "stopped by the trace after step {step}"),
        }
    }
}

/// A generated map: what the frame, steps 1 to 15 and the teams' draw make; `h3_map::generated`
/// writes it as the original's file (E14 T7c).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedMap {
    /// The settings as the generator ran them: water drawn, and under two players in all one
    /// player and one computer (RMG-SET-005).
    pub settings: Settings,
    /// What the objective generator says of the layout it kept (ADR-0032 point 9); none by the
    /// original's.
    pub report: Option<LayoutReport>,
    /// What it says of the finished map and of the attempts it took (RMG-AIM-029); none by the
    /// original's, whose maps are taken as they come.
    pub finished: Option<FinishedReport>,
    /// The seed.
    pub seed: u32,
    /// The drawn template as kept.
    pub template: KeptTemplate,
    /// Its name, line breaks as read.
    pub template_name: String,
    /// Each start position's colour.
    pub positions: [Option<u8>; COLOURS],
    /// Each hero's ban, by id (+0xF88: RMG-SET-008's, then step 10's prisons' heroes).
    pub banned_heroes: Vec<bool>,
    /// The generator's map after the last step ported.
    pub cells: Cells,
    /// The zone generators after the last step ported (step 2's water zones appended).
    pub zones: Vec<ZoneGenerator>,
    /// Step 2's polygons and distances.
    pub partition: Partition,
    /// The prototypes and the placed objects (none placed before step 4).
    pub objects: Objects,
    /// Steps 4 and 5's towns and the road targets (+0x14B0).
    pub placed: Placed,
    /// Step 6's passages (+0x404), guard monsters and monoliths (+0x14C0, +0x14D0).
    pub connected: Connected,
    /// Step 8's mines and their guard monsters.
    pub mined: Mined,
    /// The towns counted after step 8 (+0xF60, +0xF64), which step 10 reads.
    pub town_counts: TownCounts,
    /// The object generators (+0x10F0) step 10 chooses among (E14 T5c).
    pub generators: ObjectGenerators,
    /// Step 10's treasures and their guard monsters.
    pub treasured: Treasured,
    /// What step 13 was asked besides the original's rules (E30 increment 5); none by the
    /// original's generator.
    pub thicket: Option<Thicket>,
    /// The colours as the header's player block takes them (the teams' draw's, RMG-WRT-004).
    pub colours: Colours,
    /// The teams the writer draws (RMG-WRT-004).
    pub teams: Teams,
}

/// The stream: `CrtRand` seeded once, each draw reported with its call site. The objective
/// generator's tries start again from one state of `rand`.
pub(crate) struct Stream<'t, T: Trace> {
    pub(crate) rand: CrtRand,
    pub(crate) trace: &'t mut T,
}

impl<'t, T: Trace> Stream<'t, T> {
    pub(crate) fn draw(&mut self, site: u32) -> u32 {
        let value = self.rand.rand();
        self.trace.draw(site, value);
        value
    }

    pub(crate) fn zone_memory(&mut self, kind: MemoryZone, index: usize) -> Option<ZoneMemory> {
        self.trace.zone_memory(kind, index)
    }

    /// The trace, for the lab's layout and its repair ([`Trace::lay_out`], [`Trace::repair`]).
    #[cfg(feature = "lab")]
    pub(crate) fn lab(&mut self) -> &mut T {
        self.trace
    }

    /// A stream going on from `rand`, reporting to `trace` (the probe).
    pub(crate) const fn from(rand: CrtRand, trace: &'t mut T) -> Self {
        Self { rand, trace }
    }

    /// `step`'s end reported with what it left; the run stops here if the trace asks.
    fn end(&mut self, step: u8, state: StepState<'_>) -> Result<(), GenerateError> {
        self.trace.step_end(step, state);
        self.stop(step)
    }

    /// Stops the run after `step` if the trace asks.
    fn stop(&self, step: u8) -> Result<(), GenerateError> {
        match self.trace.stop_after() {
            Some(last) if step >= last => Err(GenerateError::Stopped { step }),
            _ => Ok(()),
        }
    }

    /// A stream seeded with `seed` reporting to `trace` (the steps' unit tests).
    #[cfg(test)]
    pub(crate) fn new(seed: u32, trace: &'t mut T) -> Self {
        Self {
            rand: CrtRand::new(seed),
            trace,
        }
    }
}

/// What the steps read besides the stream and what the steps before them left.
pub(crate) struct Frame<'a> {
    core: &'a Ruleset,
    /// The template's name.
    name: &'a str,
    pub(crate) part: &'a RmgRuleset,
    tables: &'a GeneratorTables,
    quirks: Quirks,
    pub(crate) run: &'a Settings,
    pub(crate) seed: u32,
    pub(crate) positions: &'a [Option<u8>; COLOURS],
    spells: &'a [GeneratorSpell],
    pictures: &'a Pictures,
    guards: GuardInput<'a>,
}

/// What steps 1 to 3 leave: the layout drawn and painted, nothing on it yet. The objective generator
/// makes every map of one layout from it.
#[derive(Clone)]
pub(crate) struct Painted {
    /// The template with step 2's water zones and their connections.
    pub(crate) template: KeptTemplate,
    pub(crate) cells: Cells,
    pub(crate) zones: Vec<ZoneGenerator>,
    partition: Partition,
}

/// What steps 1 to 6 leave: the state a run goes on from, one per try of the objective generator.
pub(crate) struct Laid {
    /// The template with step 2's water zones and their connections.
    pub(crate) template: KeptTemplate,
    pub(crate) cells: Cells,
    pub(crate) zones: Vec<ZoneGenerator>,
    partition: Partition,
    objects: Objects,
    generators: ObjectGenerators,
    placed: Placed,
    connected: Connected,
}

impl Laid {
    /// The map as the comparison seam reads it from step 6's end on.
    pub(crate) fn state<'a>(&'a self, positions: &'a [Option<u8>; COLOURS]) -> StepState<'a> {
        StepState::new(
            &self.template,
            positions,
            &self.cells,
            &self.zones,
            self.objects.placed(),
            Some(&self.connected),
        )
    }
}

impl Frame<'_> {
    /// What step 13 reads besides the map.
    pub(crate) fn obstacles(&self) -> ObstacleInput<'_> {
        ObstacleInput {
            templates: self.part.object_templates(),
            rows: self.part.obstacles(),
            cosmetic: self.quirks.is_enabled(RMG_COSMETIC),
        }
    }

    /// An objective map's plan for step 13, its passages made to hold if the configuration asks;
    /// none for the original's. Before step 11 some rock underground is not yet ground.
    fn thicket(
        &self,
        template: &KeptTemplate,
        zones: &[ZoneGenerator],
        connected: &Connected,
        objects: &Objects,
        cells: &mut Cells,
    ) -> Option<Thicket> {
        let Generator::Objective(objectives) = &self.run.generator else {
            return None;
        };
        let [mut walled, mut kept] = [0; 2];
        #[cfg(feature = "lab")]
        let mut round = Default::default();
        if objectives.passages_hold {
            // One the header refuses ends the run after step 15.
            let colours = colours(&TeamsInput {
                generators: zones,
                zones: &template.zones,
                positions: self.positions,
                settings: self.run,
            })
            .unwrap_or_default();
            let held = Held {
                objects,
                guards: &guards(connected, objects),
                starts: &starts(&colours, cells),
                boats: objectives.fairness.pace.boats,
            };
            #[cfg(feature = "lab")]
            {
                round = crate::thicket::why(cells, &held);
            }
            [walled, kept] = hold(cells, &held);
        }
        Some(Thicket {
            marks: cells.cells().iter().map(PlanMark::of).collect(),
            walled,
            kept,
            placed: objects.placed().len(),
            sought: None,
            #[cfg(feature = "lab")]
            round,
        })
    }

    /// Step 1's input for `template`.
    pub(crate) fn layout_input<'a>(&'a self, template: &'a KeptTemplate) -> LayoutInput<'a> {
        LayoutInput {
            zones: &template.zones,
            connections: &template.connections,
            positions: self.positions,
            towns: &self.run.towns,
            side: self.run.size.side(),
            levels: 1 + i32::from(self.run.two_levels),
            water: self.run.water,
            format: self.run.format,
            tables: self.tables,
            all_four: self.quirks.is_enabled(RMG_TERRAIN_TOWNS_COUNT),
            #[cfg(feature = "lab")]
            partition: self.partition_input(),
        }
    }

    /// Step 2's input.
    pub(crate) fn partition_input(&self) -> PartitionInput<'_> {
        let quirks = self.quirks;
        PartitionInput {
            levels: 1 + i32::from(self.run.two_levels),
            water: self.run.water,
            tables: self.tables,
            memory_model: quirks.is_enabled(RMG_ZONE_MEMORY_MODEL),
            partition_units: quirks.is_enabled(RMG_PARTITION_UNITS),
            fill_start_on_border: quirks.is_enabled(RMG_FILL_START_ON_BORDER),
            edge_walk_chord: quirks.is_enabled(RMG_EDGE_WALK_CHORD),
            connects_water: true,
        }
    }

    /// From step 1's end to step 3's: `zones` laid out for `template` on the empty map `cells`,
    /// through the ported steps 2 and 3. Both generators' path, an objective map's with its `repair`
    /// after step 2's cells and step 3's coasts.
    pub(crate) fn to_step_3<T: Trace>(
        &self,
        stream: &mut Stream<'_, T>,
        mut template: KeptTemplate,
        mut zones: Vec<ZoneGenerator>,
        mut cells: Cells,
        repair: Option<&Repair>,
    ) -> Result<Painted, GenerateError> {
        let (tables, quirks, run) = (self.tables, self.quirks, self.run);
        stream.end(
            1,
            StepState::new(&template, self.positions, &cells, &zones, &[], None),
        )?;
        #[cfg(feature = "lab")]
        let of_lab = stream.lab().repair();
        #[cfg(feature = "lab")]
        let repair = repair.or(of_lab.as_ref());
        let partition = partition(
            stream,
            &self.partition_input(),
            &mut template.zones,
            &mut template.connections,
            &mut zones,
            &mut cells,
        )?;
        if let Some(repair) = repair {
            stream.trace.before_repair(2, &cells, &zones);
            repair.zones(run.water, &template, &zones, &partition.rock, &mut cells);
        }
        stream.end(
            2,
            StepState::new(&template, self.positions, &cells, &zones, &[], None),
        )?;
        paint(
            stream,
            &TerrainInput {
                water: run.water,
                cosmetic: quirks.is_enabled(RMG_COSMETIC),
                tables,
                zones: &template.zones,
                polygons: &partition.polygons,
                repair,
            },
            &mut zones,
            &mut cells,
        )?;
        stream.end(
            3,
            StepState::new(&template, self.positions, &cells, &zones, &[], None),
        )?;
        Ok(Painted {
            template,
            cells,
            zones,
            partition,
        })
    }

    /// From step 3's end to step 6's, both generators' path; the caller asks the trace whether the run
    /// stops after step 6 ([`Stream::stop`]), since one try of several does not end it.
    pub(crate) fn to_step_6<T: Trace>(
        &self,
        stream: &mut Stream<'_, T>,
        painted: Painted,
    ) -> Result<Laid, GenerateError> {
        let (part, tables, quirks, run) = (self.part, self.tables, self.quirks, self.run);
        let Painted {
            template,
            mut cells,
            mut zones,
            partition,
        } = painted;
        let mut objects = Objects::new(
            part.object_templates(),
            &tables.object_settings,
            run.format,
            zones.len(),
        );
        let generators = ObjectGenerators::new(
            &tables.objects,
            &GeneratorInput {
                format: run.format,
                creatures: self.guards.creatures,
                spells: self.spells,
                neutral_town_value: quirks.is_enabled(RMG_NEUTRAL_TOWN_VALUE),
            },
            &mut objects,
        );
        let mut placed = Placed::default();
        let town_input = TownInput {
            zones: &template.zones,
            positions: self.positions,
            format: run.format,
            least_town_skipped: quirks.is_enabled(RMG_LEAST_TOWN_SKIPPED),
        };
        for step in [4, 5] {
            towns(
                stream,
                &town_input,
                step,
                &mut zones,
                &mut cells,
                &mut objects,
                &mut placed,
            )?;
            stream.end(
                step,
                StepState::new(
                    &template,
                    self.positions,
                    &cells,
                    &zones,
                    objects.placed(),
                    None,
                ),
            )?;
        }
        let connected = plan(
            stream,
            &mut PlanInput {
                zones: &template.zones,
                connections: &template.connections,
                gens: &zones,
                objects: &mut objects,
                road_targets: &mut placed.road_targets,
                pictures: self.pictures,
                cosmetic: quirks.is_enabled(RMG_COSMETIC),
                guards: self.guards,
                shipyard_sites_repeated: quirks.is_enabled(RMG_SHIPYARD_SITES_REPEATED),
                underground_wide_walled: quirks.is_enabled(RMG_UNDERGROUND_WIDE_WALLED),
                monolith_channels_shared: quirks.is_enabled(RMG_MONOLITH_CHANNELS_SHARED),
                border_guard_both_sides: quirks.is_enabled(RMG_BORDER_GUARD_BOTH_SIDES),
                keymaster_colour_unset: quirks.is_enabled(RMG_KEYMASTER_COLOUR_UNSET),
                walled_sea_unkept: quirks.is_enabled(RMG_WALLED_SEA_UNKEPT),
            },
            &mut cells,
        )?;
        let laid = Laid {
            template,
            cells,
            zones,
            partition,
            objects,
            generators,
            placed,
            connected,
        };
        stream.trace.step_end(6, laid.state(self.positions));
        Ok(laid)
    }
}

/// Generates a map from the rmg part `part` compiled on `core` (whose profile's flags apply), the
/// settings and the seed (the original's `time()` in seconds), reporting to `trace`. Pure; never
/// panics.
///
/// The frame, as `rmg_generate_and_write` 0x54BF60, `rmg_generator_create` 0x537B10 and
/// `rmg_generate_map` 0x549930 run it: under two players in all, one player and one computer;
/// `srand(seed)`; water's Random `rand() % 3` (0x537C89); the templates kept for the size
/// index and the counts; the heroes banned; the template `rand() % kept` (0x549975); the
/// positions; the generator's map (`rmg_map_init`); step 1, the zones laid out
/// (`rmg_zones_lay_out` 0x53BCB0); steps 2 and 3; the prototypes (`rmg_objects_read` 0x536200,
/// read by the constructor; nothing draws there) for the steps that place objects and the object
/// generators (`rmg_object_generators_create` 0x538B10, the constructor's too: no draw, a
/// creature reward's fault reported at step 4's end); steps 4 and
/// 5, the towns (`rmg_zone_first_town` 0x544A50, `rmg_zone_towns_place` 0x544AE0 per zone
/// generator); step 6 (`rmg_paths_and_connections` 0x544920: the lanes, the zone walls, the
/// cells of no zone, the islets, the joining, the shores' seal, the connections by land, by a
/// shipyard, by gates and by monoliths, their Border Guards and guard monsters); step 7, the
/// junction zones' paths (per junction zone generator not of water, `rmg_junction_zone_paths`
/// 0x5446A0), reported to the trace whether a junction zone ran or not (the phase oracle records
/// step 7 only when one did); step 8, the mines (`rmg_mines_place` 0x545F60); the towns counted
/// (inline, no draw); step 9, the zones' free cells joined again (`rmg_zone_paths_connect`
/// 0x5405D0 once more, its carves placing the pending Border Guards they cross); step 10, the
/// treasures (`rmg_zone_treasures_place` 0x547360 per zone generator: the bands, the piles built,
/// guarded, placed and committed, their placed hooks run: the seer huts and the Keymaster's
/// Tents' guarded piles in near zones); step 11, with two levels the underground's cells left
/// for obstacles made rock (`rmg_underground_rock_paint` 0x5439E0), reported to the trace on one
/// level too (the phase oracle records no step 11 there, where the port draws nothing); step 12,
/// the land beside water marked a shore (`rmg_map_shores_mark` 0x531310); step 13, the obstacles
/// grown from the cells marked for them, then every cell left passable kept free
/// (`rmg_obstacles_fill` 0x537970); step 14, the roads (`rmg_roads_lay` 0x548290: the road type
/// drawn, every pair of road targets joined along a least-cost flood); step 15, the rivers
/// (`rmg_rivers_lay` 0x549870: the sources and ends marked, then per Water Wheel a course up to
/// a source and one down to the sea or the border, RMG-QUIRK-2's bound as read); then the teams'
/// draw (`rmg_write_header` 0x549CB0, `rmg_teams_draw` 0x54AB40: the writer's only draws, after
/// every draw of the generation; the colours from the start zones with towns, a team per
/// flagged colour among those with room).
///
/// The objective generator ([`Generator::Objective`], ADR-0032) makes its tries of steps 2 to 6, step
/// 2 with its borders repaired and with islands step 3 with their coasts, and goes on from the best;
/// step 15 leaves out a river it cannot finish. It may make steps 4 to 15 more than once on that
/// layout and the guards' counts after them, and keeps the fairest. A finished map its gates refuse is
/// made again ([`crate::FinishedReport`]).
///
/// # Errors
///
/// A [`GenerateError`]: refused settings, a part of another core or without the generator's tables
/// or, with a limit on the look, without its table, no template kept, the drawn template's
/// positions outside the original's arrays, the steps' divisions by zero (RMG-QUIRK-3), reads and
/// writes outside the original's arrays (RMG-QUIRK-4), step 6's zone without an empty cell before
/// any had one (RMG-QUIRK-5) and its object faults, step 7's junction faults, step 8's object
/// faults, step 9's zone without an empty cell before any had one (RMG-QUIRK-5) and its object
/// faults, step 10's object faults, step 11's terrain painter's faults, step 13's object faults,
/// step 14's faults, step 15's faults and object faults, the teams' draw's colour without room
/// (RMG-QUIRK-3); by the objective generator a player without a start on every map made.
// rule: RMG-SET-005, RMG-SET-006, RMG-SET-007, RMG-SET-010, RMG-TPL-007
pub fn generate<T: Trace>(
    core: &Ruleset,
    part: &RmgRuleset,
    settings: &Settings,
    seed: u32,
    trace: &mut T,
) -> Result<GeneratedMap, GenerateError> {
    settings.check()?;
    if part.core_hash() != core.content_hash() {
        return Err(GenerateError::Core {
            part: part.core_hash(),
            core: core.content_hash(),
        });
    }
    let tables = part.generator().ok_or(GenerateError::NoGenerator)?;
    if let Generator::Objective(Objectives { look: Some(_), .. }) = settings.generator
        && part.look().is_none()
    {
        return Err(GenerateError::NoLook);
    }
    let quirks = core.quirks();
    let mut run = *settings;
    run.towns = run.towns_in_format(quirks.is_enabled(RMG_FORMAT_CONTENT));
    if run.players + run.computers < 2 {
        run.players = 1;
        run.computers = 1;
    }
    let mut stream = Stream {
        rand: CrtRand::new(seed),
        trace,
    };
    if run.water == Water::Random {
        run.water = match stream.draw(SITE_WATER) % 3 {
            0 => Water::None,
            1 => Water::Normal,
            _ => Water::Islands,
        };
    }
    let fit = Fit {
        unowned_starts: quirks.is_enabled(RMG_UNOWNED_START_SEVENTH),
        ..Fit::new(
            run.size.side(),
            1 + i32::from(run.two_levels),
            run.water,
            i32::from(run.players),
            i32::from(run.computers),
        )
    };
    let kept = kept_templates(part.templates(), fit);
    let seated = |index: usize| {
        let template = KeptTemplate::new(
            index,
            &part.templates()[index],
            fit,
            run.format,
            quirks.is_enabled(RMG_ROE_MONSTER_TOWN_BYTE),
        );
        let positions = positions(
            &template.zones,
            &run.humans,
            usize::from(run.players),
            usize::from(run.computers),
            quirks.is_enabled(RMG_UNOWNED_START_SEVENTH),
        );
        (template, positions)
    };
    let (asked, drawn_from) = match run.generator {
        // rule: RMG-AIM-029
        Generator::Objective(Objectives { template: None, .. }) => {
            let seats = |&index: &usize| {
                let (template, positions) = seated(index);
                positions.is_ok_and(|positions| unseated(&template.zones, &positions) == 0)
            };
            (None, kept.iter().copied().filter(seats).collect())
        }
        Generator::Objective(Objectives { template, .. }) => (template, kept.clone()),
        Generator::Original => (None, kept.clone()),
    };
    if drawn_from.is_empty() {
        return Err(GenerateError::NoTemplate);
    }
    // `rand()` is at most 0x7FFF; the kept indices are of the part's table. The draw is made for a
    // template asked for too, and is one whatever was left out, so the later draws depend on neither.
    let drawn = drawn_from[stream.draw(SITE_TEMPLATE) as usize % drawn_from.len()];
    let index = match asked {
        Some(template) => (kept.iter().copied())
            .find(|&k| k == usize::from(template))
            .ok_or(GenerateError::TemplateNotKept { template })?,
        None => drawn,
    };
    let source = &part.templates()[index];
    let (template, positions) = seated(index);
    let positions = positions.map_err(|error| GenerateError::Positions {
        template: index,
        error,
    })?;
    let levels = 1 + i32::from(run.two_levels);
    let cells = Cells::new(run.size.side(), levels);
    stream.end(
        0,
        StepState::new(&template, &positions, &cells, &[], &[], None),
    )?;
    let creatures = guard_creatures(core);
    let spells = generator_spells(core);
    let pictures = Pictures::new(tables);
    let guards = GuardInput {
        creatures: &creatures,
        format: run.format,
        strength: run.monsters.strength(),
        values: &tables.guards,
        roe_guard_walk: quirks.is_enabled(RMG_ROE_GUARD_WALK),
    };
    let frame = Frame {
        core,
        name: &source.name,
        part,
        tables,
        quirks,
        run: &run,
        seed,
        positions: &positions,
        spells: &spells,
        pictures: &pictures,
        guards,
    };
    // Steps 1 to 6, by either generator; from here on both run the same steps on what they left.
    match &run.generator {
        Generator::Original => {
            let zones = lay_out(&mut stream, &frame.layout_input(&template))?;
            let painted = frame.to_step_3(&mut stream, template, zones, cells, None)?;
            let laid = frame.to_step_6(&mut stream, painted)?;
            finish(stream, &frame, laid, None)
        }
        Generator::Objective(objectives) => attempts(stream, &frame, objectives, &template, &cells),
    }
}

/// Steps 7 to 15 and the teams' draw on what steps 1 to 6 left in `laid`, both generators': an
/// objective map with the `report` of its layout.
pub(crate) fn finish<T: Trace>(
    mut stream: Stream<'_, T>,
    frame: &Frame<'_>,
    laid: Laid,
    report: Option<LayoutReport>,
) -> Result<GeneratedMap, GenerateError> {
    let Frame {
        core,
        tables,
        quirks,
        guards,
        ..
    } = *frame;
    let (run, positions) = (*frame.run, *frame.positions);
    let levels = 1 + i32::from(run.two_levels);
    let mut banned_heroes = tables.banned_heroes(run.format);
    stream.stop(6)?;
    let Laid {
        template,
        mut cells,
        zones,
        partition,
        mut objects,
        generators,
        placed,
        connected,
    } = laid;
    let done = junctions(
        &mut stream,
        &JunctionInput {
            zones: &template.zones,
            gens: &zones,
            passages: &connected.passages,
            objects: &objects,
        },
        &mut cells,
    )
    .and_then(|()| {
        stream.end(
            7,
            StepState::new(
                &template,
                &positions,
                &cells,
                &zones,
                objects.placed(),
                Some(&connected),
            ),
        )?;
        mines(
            &mut stream,
            &MineInput {
                zones: &template.zones,
                gens: &zones,
                guards,
            },
            &mut cells,
            &mut objects,
        )
    })
    .and_then(|mined| {
        stream.end(
            8,
            StepState::new(
                &template,
                &positions,
                &cells,
                &zones,
                objects.placed(),
                Some(&connected),
            ),
        )?;
        let town_counts = counted(
            &zones,
            &placed.towns,
            objects.placed(),
            quirks.is_enabled(RMG_TOWN_COUNT_BY_ZONE),
        );
        rejoin(&mut stream, &zones, &mut objects, &mut cells).map(|()| (mined, town_counts))
    })
    .and_then(|(mined, town_counts)| {
        stream.end(
            9,
            StepState::new(
                &template,
                &positions,
                &cells,
                &zones,
                objects.placed(),
                Some(&connected),
            ),
        )?;
        let limits = tables.type_limits();
        let quests = quest_artifacts(core);
        treasures(
            &mut stream,
            &TreasureInput {
                zones: &template.zones,
                connections: &template.connections,
                gens: &zones,
                pile: PileInput {
                    choose: ChooseInput {
                        generators: &generators,
                        limits: &limits,
                        towns: &town_counts,
                    },
                    guards,
                    pile_unguarded: quirks.is_enabled(RMG_PILE_UNGUARDED),
                    pile_guard_shift: quirks.is_enabled(RMG_PILE_GUARD_SHIFT),
                    pile_way_in_other_zone: quirks.is_enabled(RMG_PILE_WAY_IN_OTHER_ZONE),
                },
                quests: &quests,
            },
            &mut cells,
            &mut objects,
            &mut banned_heroes,
        )
        .map(|treasured| (mined, town_counts, treasured))
    })
    .and_then(|done| {
        stream.end(
            10,
            StepState::new(
                &template,
                &positions,
                &cells,
                &zones,
                objects.placed(),
                Some(&connected),
            ),
        )?;
        #[cfg(feature = "lab")]
        stream
            .lab()
            .plan_obstacles(&mut crate::ObstaclePlan::new(&mut cells, objects.placed()));
        let cosmetic = quirks.is_enabled(RMG_COSMETIC);
        let painted = if levels > 1 {
            underground(&mut stream, frame.pictures, cosmetic, &zones, &mut cells)
        } else {
            Ok(())
        };
        painted.and_then(|()| {
            stream.end(
                11,
                StepState::new(
                    &template,
                    &positions,
                    &cells,
                    &zones,
                    objects.placed(),
                    Some(&connected),
                ),
            )?;
            Ok(done)
        })
    });
    done.and_then(|(mined, town_counts, treasured)| {
        shores(&mut cells);
        stream.end(
            12,
            StepState::new(
                &template,
                &positions,
                &cells,
                &zones,
                objects.placed(),
                Some(&connected),
            ),
        )?;
        let thicket = frame.thicket(&template, &zones, &connected, &objects, &mut cells);
        obstacles(
            &mut stream,
            // The search over the finished map's obstacles reads the same.
            &frame.obstacles(),
            &mut cells,
            &mut objects,
        )
        .and_then(|()| {
            stream.end(
                13,
                StepState::new(
                    &template,
                    &positions,
                    &cells,
                    &zones,
                    objects.placed(),
                    Some(&connected),
                ),
            )?;
            roads(
                &mut stream,
                &RoadInput {
                    targets: &placed.road_targets,
                    one_way: &connected.one_way,
                    two_way: &connected.two_way,
                    cosmetic: quirks.is_enabled(RMG_COSMETIC),
                    one_way_monoliths: quirks.is_enabled(RMG_ROADS_ONE_WAY_MONOLITHS),
                },
                &objects,
                &mut cells,
            )
        })
        .and_then(|()| {
            stream.end(
                14,
                StepState::new(
                    &template,
                    &positions,
                    &cells,
                    &zones,
                    objects.placed(),
                    Some(&connected),
                ),
            )?;
            rivers(
                &mut stream,
                &RiverInput {
                    delta_bound: quirks.is_enabled(RMG_DELTA_BOUND),
                    cosmetic: quirks.is_enabled(RMG_COSMETIC),
                    leaves_out: report.is_some(),
                },
                &mut objects,
                &mut cells,
            )
        })
        .and_then(|()| {
            stream.end(
                15,
                StepState::new(
                    &template,
                    &positions,
                    &cells,
                    &zones,
                    objects.placed(),
                    Some(&connected),
                ),
            )?;
            let colours = colours(&TeamsInput {
                generators: &zones,
                zones: &template.zones,
                positions: &positions,
                settings: &run,
            })
            .map_err(|error| GenerateError::Positions {
                template: template.index,
                error,
            })?;
            teams(&mut stream, &run, &colours).map(|teams| GeneratedMap {
                settings: run,
                report,
                finished: None,
                seed: frame.seed,
                template,
                template_name: frame.name.into(),
                positions,
                banned_heroes,
                cells,
                zones,
                partition,
                objects,
                placed,
                connected,
                mined,
                town_counts,
                generators,
                treasured,
                thicket,
                colours,
                teams,
            })
        })
    })
}
