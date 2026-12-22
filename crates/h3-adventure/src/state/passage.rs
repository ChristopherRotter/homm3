//! The passage of a flying or water-walking hero (E08 T41; ADV-MOV-007, ADV-MOV-009, ADV-MOV-010;
//! survey `E08-hero-movement.md` §3, the second reading; increment 5's design note §7's table,
//! `E08-log.md`): what a step may enter, whether the hero may stop there or only pass over, and
//! what it visits. One place for `MoveHero` and the reachable-tiles query, so that a later
//! compromise for the unexplored tiles (`ADV-QUIRK-15`, ADR-0016 point 4) changes one row here. A
//! walking hero's steps keep their own checks (`check_step` and the walking search), whose rows
//! this table repeats for walking. Since E08 T73 (increment 8, increment 8's design note §7) the
//! table has a fourth column, a hero in a boat ([`Mode::Sail`]), and the rows of boats: boarding an
//! empty boat, a hero in a boat, a landing onto a free coastal tile, and a water tile an object is
//! visited from closed to a flight (D-46). Since E08 T125a (increment 13's design note §9) a
//! `coast` kind's water entrance, the Shipwreck's, has the empty boat's rows: a visit from a stop
//! node and a flight's pass. Since E08 T142b (increment 15's design note §11.1) the unexplored
//! row is `ADV-QUIRK-15`'s ([`Fog`]). Since E12 T42 the reachable-tiles query knows the rows of a
//! free land tile, plain water, rock and an object's blocked tile by itself (`Ground` in
//! `reach.rs`, once a tile): a change of one of them here is made there too, and the query's
//! tests compare the two. Since E12 T38 a side may move as if every tile were
//! explored ([`Side::revealed`]): the original's computer into the fog (ADV-MOV-015). Since E12 T47
//! a computer's flight passes over the water an object is entered from and a monster's, which this
//! table closes
//! ([`AdventureState::over_entrance`], asked after it by the plan of a move alone).

use h3_content::{FLIGHT_READS_HIDDEN, Ruleset};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::Movement;

use super::{AdventureState, Meets};
use crate::command::AdventureCommandError;
use crate::movement::DIRECTIONS;
use crate::ruleset::{AdventureRuleset, Passage, Visit};
use crate::search::goes_past;
use crate::setup::{Pos, StandError};
use crate::state::StaticTile;

/// How a hero moves over the map (ADR-0016 point 4): walking, flying (a flying level, ADV-MOV-009)
/// or water walking (a water-walking level, ADV-MOV-010); a hero that does both flies. A hero in a
/// boat sails, whatever its levels (ADR-0016 point 3; E08 T73).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Neither level.
    Walk,
    /// A flying level, its flight treating the tiles the owner has not explored by the profile's
    /// setting (E08 T142b: carried here, so that the passage's loop passes nothing more).
    Fly(Fog),
    /// A water-walking level and no flying level.
    WaterWalk,
    /// In the boat of this index (ADV-SEA-004): neither flying nor water walking (the original
    /// clears both levels at a boarding, survey `E08-sea.md` §3.1).
    Sail(u32),
}

impl Mode {
    /// How a hero with these levels moves (`h3_heroes::movement`), in `boat` if it is in one, a
    /// flight by `fog`.
    pub(crate) const fn of(movement: &Movement, boat: Option<u32>, fog: Fog) -> Self {
        match (boat, movement.flying, movement.water_walking) {
            (Some(boat), _, _) => Self::Sail(boat),
            (None, Some(_), _) => Self::Fly(fog),
            (None, None, Some(_)) => Self::WaterWalk,
            (None, None, None) => Self::Walk,
        }
    }

    /// Whether the hero flies.
    pub(crate) const fn flies(self) -> bool {
        matches!(self, Self::Fly(_))
    }
}

/// A moving hero's player with its team's explored layer (GAM-TEM-002, E10 T3a), resolved once a
/// search or a move: the passage's and the walking search's tile tests read the layer as they read
/// the player's before the teams, without the team table at each tile (`bench-check`). Aligned
/// as one 16-bit word, so that the mover tuple copies it as the player alone before. Since E12 T38
/// also the side a move is checked for as if every tile were explored ([`Self::revealed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(2))]
pub(crate) struct Side {
    pub(crate) player: PlayerId,
    /// The index of the team's explored layer: none (`u8::MAX`, or `NO_TEAM` or more) for a
    /// player past the game's, [`Self::EVERY_TILE`] for a side that asks none.
    layer: u8,
}

impl Side {
    /// The layer of a side every tile counts as explored for: no team's, so that a read of it
    /// finds no tile explored and only the unexplored tile's row asks for it.
    const EVERY_TILE: u8 = super::NO_TEAM - 1;

    /// `player` moving as if every tile were explored: the original's computer into the fog
    /// (ADV-MOV-015, [`AdventureState::plan_of_a_computer`]), and [`AdventureState::revealed_fits`]'
    /// check of a step [`Fog::Assumed`] let through against what it reveals.
    pub(crate) const fn revealed(player: PlayerId) -> Self {
        Self {
            player,
            layer: Self::EVERY_TILE,
        }
    }

    /// Whether every tile counts as explored for the side.
    #[inline]
    pub(crate) const fn sees_every_tile(self) -> bool {
        self.layer == Self::EVERY_TILE
    }
}

impl AdventureState {
    /// `player` with its team's explored layer ([`Side`]).
    pub(crate) fn side(&self, player: PlayerId) -> Side {
        let layer = u8::try_from(self.map.layer(player)).unwrap_or(u8::MAX);
        Side { player, layer }
    }

    /// Whether the team of `side` has explored the tile at `pos` ([`Self::is_explored`], read by
    /// the layer resolved once).
    #[inline]
    pub(crate) fn explored_by(&self, side: Side, pos: Pos) -> bool {
        self.explored
            .get(usize::from(side.layer))
            .is_some_and(|grid| grid.get(pos))
    }
}

/// How a flight treats a tile its owner has not explored (`ADV-QUIRK-15`; ADV-MOV-008,
/// ADV-MOV-009; increment 15's design note §11.1, E08 T142b). A hero that does not fly never
/// enters one, whatever the setting; a side every tile counts as explored for has none
/// ([`Side::revealed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fog {
    /// `ADV-QUIRK-15` on (`faithful`, the original's `pathfinder_expand` 0x4B2300): the hidden
    /// truth. Rock is refused (the original tests it before the fog), any other tile is a pass,
    /// never a stop, priced as it is and nothing on it met or visited.
    Truth,
    /// Off (`strict-fixed`, the compromise): assumed flyable whatever lies there, a pass priced as
    /// over a blocked tile ([`StaticTile::HIDDEN`]), never a stop; the step off it never reads its
    /// object either. What the hidden tile is decides only `MoveHero`'s walk, once revealed.
    Assumed,
}

impl Fog {
    /// The setting of `core`'s profile.
    pub(crate) fn of(core: &Ruleset) -> Self {
        if core.quirks().is_enabled(FLIGHT_READS_HIDDEN) {
            Self::Truth
        } else {
            Self::Assumed
        }
    }
}

/// The kind of a node of a move (the original's two nodes per tile, flags bit 10, 0x4B1C4B): one
/// the hero may end a move on and visit from, or one it only passes over (a flight over a blocked
/// tile or water, a water walk over water).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Node {
    /// The hero may stop here. The start of a move is one.
    Stop,
    /// The hero only passes over.
    Pass,
}

/// What a step onto a tile allows (§7's table): a stop, a pass over it, or both.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Entry<'p> {
    /// The tile as it stands now (the live occupancy: the price and the drop read it).
    pub(crate) tile: StaticTile,
    /// The stop the step may make: `Some(None)` the hero stands on the tile (a free land tile, a
    /// border gate whose key its owner holds; a guard then decides), `Some(Some(_))` a visit,
    /// which ends the move (an entered object's, from any node; a neighbour's object or another
    /// player's hero visited from the tile before, which must be a stop node).
    pub(crate) stop: Option<Option<Meets<'p>>>,
    /// Whether the hero may pass over the tile, its flight or water walk going on. Never together
    /// with a stop on the tile (`Some(None)`): a stop node goes on too.
    pub(crate) pass: bool,
}

impl AdventureState {
    /// What a step of `player`'s hero `mover`, moving by `mode` (not [`Mode::Walk`]: a walking
    /// hero's step is `check_step`'s), allows from `from`, a node of kind `node`, onto `pos` in
    /// `direction` (§7's table; ADV-MOV-007, ADV-MOV-009, ADV-MOV-010), or why it may not be made
    /// (`step` names the step in the error). In order:
    ///
    /// - off the map: rejected; an unexplored tile by `fog` ([`Self::hidden_passage`],
    ///   `ADV-QUIRK-15`, E08 T142b): never but for a flight, which passes over it, its rock
    ///   refused with [`Fog::Truth`], whatever lies there with [`Fog::Assumed`]; as an explored
    ///   one for a side that asks none ([`Side::revealed`], ADV-MOV-015, E12 T38); then a step down
    ///   onto the visitable tile of an object not visited from above (never): rejected; a step up
    ///   off such a tile is a flight's only (ADV-OBJ-004), its tile then read as below (since F4:
    ///   a stop where the tile allows, 0x4B2693), but off a tile [`Fog::Assumed`] let through,
    ///   whose object the step does not read;
    /// - another team's hero on a town's entrance (E09 T8a2, TWN-VIS-002): the town's siege
    ///   against it from a stop node (E09 T8b2b, as a neighbour's object), and a flight passes it;
    ///   since E09 T67b only the town's visitor (`AdventureState::visits_town`), another a hero;
    /// - a hero in a boat ([`Mode::Sail`]): [`Self::sail_entry`]'s rows;
    /// - rock: never; water (E08 T73, ADR-0016 point 4): a hero in a boat is visited from a stop
    ///   node and a flight passes it; an empty boat is boarded from a stop node
    ///   ([`Meets::Board`], ADV-SEA-002) and a flight passes it, a water walk never steps onto it
    ///   from water; so is a `coast` kind's water entrance (the Shipwreck's, E08 T125a:
    ///   [`AdventureState::coast_visit`]), visited instead of boarded; a tile any other object is
    ///   visited from (a pickup's, a monster's, a water Cartographer's, a blocker's, the Derelict
    ///   Ship's) neither (D-46, confirmed by batch E8c: a flight neither ends on nor passes over
    ///   it); a flight passes the rest, a water walk plain water (no object);
    /// - land: another hero is visited from a stop node (another player's in a battle,
    ///   GAM-BAT-004; an own one in a meeting, GAM-MET-001, E08 T50) and a flight passes it, but
    ///   since E12 T8a another owner's on a Sanctuary's entrance is met by none (ADV-OBJ-011,
    ///   [`Self::refuge`]; since E12 decision 43 rejected as a blocked tile, no flight passes
    ///   it); a tile an object blocks a flight passes; an object's visitable tile whose visit is
    ///   not built a flight passes; a border
    ///   gate whose key the owner holds is a free tile (ADV-VIS-005), and so a garrison of the
    ///   owner's team (ADV-GAR-004, E08 T114a1: `MoveHero` visits it where the move ends); an
    ///   entered object is visited
    ///   from any node, a neighbour's from a stop node (ADV-OBJ-003), and a flight passes both; a
    ///   free tile is a stop.
    ///
    /// A water walk is a walk on land: what a flight passes there it may not enter. The original's
    /// class 85 (the Shipwreck), whose water tile a flight passes (0x4B26D6), is the bank kind
    /// marked `coast` since E08 T125a (ADV-STUB-12 lifted).
    // rule: ADV-MOV-007, ADV-MOV-008, ADV-MOV-009, ADV-MOV-010, ADV-OBJ-003, ADV-OBJ-004
    // rule: ADV-SEA-002, ADV-PIK-018, ADV-OBJ-011, ADV-MOV-015
    pub(crate) fn passage<'p>(
        &self,
        part: &'p AdventureRuleset,
        (side, mover, mode): (Side, HeroId, Mode),
        (from, node): (Pos, Node),
        pos: Pos,
        direction: usize,
        step: usize,
    ) -> Result<Entry<'p>, AdventureCommandError> {
        let player = side.player;
        let blocked = |error| AdventureCommandError::Blocked { step, error };
        let tile = *self.map.tile(pos).ok_or(blocked(StandError::Outside))?;
        // `ADV-QUIRK-15` (E08 T142b): out of line, so the explored tiles' path stays as it was.
        if !self.explored_by(side, pos) && !side.sees_every_tile() {
            return self.hidden_passage(part, (player, mode), pos, tile, step);
        }
        let dy = DIRECTIONS[direction].1;
        if dy == 1 && self.closed_above(part, pos) {
            return Err(AdventureCommandError::FromAbove { step });
        }
        let fly = mode.flies();
        let tile = self.live(pos, tile);
        let pass = Entry {
            tile,
            stop: None,
            pass: true,
        };
        // Up off the visitable tile of an object not visited from above: a flight's step only;
        // nothing else steps there. Since F4 the flight goes on to the tile's own rules below, a
        // stop where a hero may stop: the original only marks the step a flight's and keeps its
        // place (`pathfinder_up_off_entrance` 0x4B2693, read again at E31 T2i0 and F4; E08's
        // §3.1 point 3 had it a pass alone). A water tile an object is visited from stays closed
        // to the flight as below (D-46; E08 T75b, found by the plans' property).
        if dy == -1
            && self.closed_above(part, from)
            && (mode != Mode::Fly(Fog::Assumed) || self.explored_by(side, from))
        {
            match part.passage(tile.terrain) {
                Some(Passage::Water(_))
                    if fly && tile.visitable && self.coast_visit(part, player, pos).is_none() =>
                {
                    return Err(blocked(StandError::Blocked));
                }
                Some(Passage::Land(_) | Passage::Water(_)) if fly => {}
                Some(Passage::Land(_) | Passage::Water(_)) => {
                    return Err(AdventureCommandError::FromAbove { step });
                }
                _ => return Err(blocked(StandError::Terrain)),
            }
        }
        // Another team's visitor of a town on its entrance (TWN-VIS-002, E09 T8b2b; since T67b
        // not on a town of another team than its owner's, `TWN-QUIRK-25`): not met as a hero,
        // the step visits the town instead (the siege against that hero, a neighbour's object
        // below: from a stop node, and a flight passes it); a boat's step stays a landing onto a
        // hero, which `sail_entry` refuses.
        let hero = self
            .heroes
            .iter()
            .position(|h| h.pos == pos && h.id != mover)
            .filter(|&other| {
                matches!(mode, Mode::Sail(_)) || !self.besieges(player, &self.heroes[other])
            });
        if let Mode::Sail(boat) = mode {
            return self.sail_entry(part, (player, boat), (from, pos), tile, hero, step);
        }
        match part.passage(tile.terrain) {
            Some(Passage::Land(_)) => {}
            Some(Passage::Water(_)) => {
                if let Some(other) = hero {
                    // A hero in a boat: a battle or a meeting from a stop node (GAM-BAT-004,
                    // GAM-MET-001; on the deck since T74b, `sea_battle_ground`).
                    return Self::visit_entry(
                        tile,
                        fly,
                        step,
                        (node == Node::Stop).then_some(Meets::Hero(other)),
                    );
                }
                if let Some(boat) = self.empty_boat(pos) {
                    // Boarded from a stop node, whatever the mode (ADV-SEA-002); a flight passes
                    // over it from land or water (batch E8c's E8-17d, E8-17e), a water walk never
                    // steps onto it from water.
                    return match (node, fly) {
                        (Node::Stop, _) => Ok(Entry {
                            tile,
                            stop: Some(Some(Meets::Board(boat))),
                            pass: fly,
                        }),
                        (Node::Pass, true) => Ok(pass),
                        (Node::Pass, false) => Err(AdventureCommandError::Boat { step }),
                    };
                }
                // A `coast` kind's water entrance (the Shipwreck's, E08 T125a; increment 13's
                // design note §9) as an empty boat's tile: visited from a stop node, whatever the
                // mode, the hero staying on land; a flight passes it from land or water, a water
                // walk never steps onto it from water.
                if tile.visitable
                    && let Some(object) = self.coast_visit(part, player, pos)
                {
                    return match (node, fly) {
                        (Node::Stop, _) => Ok(Entry {
                            tile,
                            stop: Some(Some(Meets::Object(object))),
                            pass: fly,
                        }),
                        (Node::Pass, true) => Ok(pass),
                        (Node::Pass, false) => Err(blocked(StandError::Blocked)),
                    };
                }
                // Any other object's tile on water only a boat reaches (D-46); plain water a
                // flight and a water walk pass, an object's blocked cell only a flight.
                let open = !tile.visitable && (fly || !tile.blocked);
                return if open {
                    Ok(pass)
                } else {
                    Err(blocked(StandError::Blocked))
                };
            }
            _ => return Err(blocked(StandError::Terrain)),
        }
        if let Some(other) = hero {
            return self.hero_entry(part, player, other, (tile, fly, node), step);
        }
        if !tile.visitable {
            return match (tile.blocked, fly) {
                (false, _) => Ok(Entry {
                    tile,
                    stop: Some(None),
                    pass: false,
                }),
                (true, true) => Ok(pass),
                (true, false) => Err(blocked(StandError::Blocked)),
            };
        }
        match self.visit_at(part, player, pos) {
            None if fly => Ok(pass),
            None => Err(AdventureCommandError::Visit { step }),
            Some(object) if object.pass => Ok(Entry {
                tile,
                stop: Some(None),
                pass: false,
            }),
            Some(object) => Self::visit_entry(
                tile,
                fly,
                step,
                (object.mode == Visit::Enter || node == Node::Stop)
                    .then_some(Meets::Object(object)),
            ),
        }
    }

    /// The entry onto the land tile `tile` where the hero at index `other` stands, for a step
    /// of `player`'s from a node of kind `node`, flying or not: a battle or a meeting, from a stop
    /// node only (GAM-BAT-004, GAM-MET-001), a flight's pass; but onto another owner's hero on a
    /// Sanctuary's entrance (ADV-OBJ-011, E12 T8a; since E12 decision 43, batch MOB-1's row 7) no
    /// step at all, refused as onto a blocked tile, neither a flight's pass nor a stop. Out of
    /// [`Self::passage`]'s line, so that its other rows keep their code.
    // rule: GAM-BAT-004, GAM-MET-001, ADV-OBJ-011
    #[inline(never)]
    fn hero_entry<'p>(
        &self,
        part: &AdventureRuleset,
        player: PlayerId,
        other: usize,
        (tile, fly, node): (StaticTile, bool, Node),
        step: usize,
    ) -> Result<Entry<'p>, AdventureCommandError> {
        if self.refuge(part, player, &self.heroes[other]) {
            return Err(AdventureCommandError::Blocked {
                step,
                error: StandError::Blocked,
            });
        }
        let met = (node == Node::Stop).then_some(Meets::Hero(other));
        Self::visit_entry(tile, fly, step, met)
    }

    /// What a step that meets `met` on `tile` allows (a hero, or an object entered or met from a
    /// stop node): a stop, which a flight may also pass; none ends a walk there. Inline in the
    /// passage, whatever else its callees add (E10 T3a: a closure here went out of line, +8 % on
    /// the passage, `bench-check`).
    #[inline(always)]
    fn visit_entry<'p>(
        tile: StaticTile,
        fly: bool,
        step: usize,
        met: Option<Meets<'p>>,
    ) -> Result<Entry<'p>, AdventureCommandError> {
        if met.is_none() && !fly {
            return Err(AdventureCommandError::NoStop { step });
        }
        Ok(Entry {
            tile,
            stop: met.map(Some),
            pass: fly,
        })
    }

    /// What a step by `mode` allows onto the tile `pos`, unexplored by its owner, whose tile is
    /// `tile` (`ADV-QUIRK-15`; increment 15's design note §11.1, E08 T142b): a hero that does not
    /// fly never enters it ([`AdventureCommandError::Unexplored`]: a walk's, a water walk's (D-78,
    /// batch E15's E15-14: the original's water walk does not cross hidden water either) and a
    /// boat's step); a flight passes over it, never stops there and meets nothing on it: with
    /// [`Fog::Truth`] the tile as it stands, rock refused (the original's test before the fog's;
    /// batch E15's E15-13: the hidden tree priced as a tree) and water an object is visited from
    /// (D-46: the step up off a closed top's rows, the original's same point; found by the plans'
    /// property at E08 T142b), with [`Fog::Assumed`] [`StaticTile::HIDDEN`], whatever lies
    /// there. Out of the passage's loop: the reach meets a
    /// hidden tile only at its window's edge of the explored.
    // rule: ADV-MOV-008, ADV-MOV-009
    #[cold]
    #[inline(never)]
    fn hidden_passage<'p>(
        &self,
        part: &AdventureRuleset,
        (player, mode): (PlayerId, Mode),
        pos: Pos,
        tile: StaticTile,
        step: usize,
    ) -> Result<Entry<'p>, AdventureCommandError> {
        let blocked = |error| Err(AdventureCommandError::Blocked { step, error });
        let tile = if mode == Mode::Fly(Fog::Assumed) {
            StaticTile::HIDDEN
        } else if !mode.flies() {
            return Err(AdventureCommandError::Unexplored { step });
        } else {
            let tile = self.live(pos, tile);
            match part.passage(tile.terrain) {
                // As the step up off a closed top, the original's other tile a flight passes
                // without stopping (`pathfinder_expand`'s point 3): water an object is visited
                // from stays closed (D-46).
                Some(Passage::Water(_))
                    if tile.visitable && self.coast_visit(part, player, pos).is_none() =>
                {
                    return blocked(StandError::Blocked);
                }
                Some(Passage::Land(_) | Passage::Water(_)) => tile,
                _ => return blocked(StandError::Terrain),
            }
        };
        Ok(Entry {
            tile,
            stop: None,
            pass: true,
        })
    }

    /// What a step onto `pos`, from a node of kind `node`, allows a flight of the original's
    /// computer that [`Self::passage`] `refused` (ADV-MOV-009, `ADV-QUIRK-92`; E12 T47, asked only
    /// where [`Self::computer_flies_over_entrances`] lets the player): over water an object is
    /// visited from that its search goes past ([`goes_past`]: an entered one's, a Derelict Ship's or
    /// a Cartographer's; from a stop node a monster's, E12 decision 95), a pass, never a stop, the
    /// tile priced as it stands; D-46 closes it to every other flight. Any other refusal stays (a
    /// pickup's water, a Whirlpool's, a monster's amid open water), as does every one of a hero
    /// that does not fly.
    // rule: ADV-MOV-009
    #[cold]
    #[inline(never)]
    pub(crate) fn over_entrance<'p>(
        &self,
        part: &'p AdventureRuleset,
        (player, mode): (PlayerId, Mode),
        (node, pos, step): (Node, Pos, usize),
        refused: AdventureCommandError,
    ) -> Result<Entry<'p>, AdventureCommandError> {
        let blocked = AdventureCommandError::Blocked {
            step,
            error: StandError::Blocked,
        };
        if !mode.flies() || refused != blocked {
            return Err(refused);
        }
        let tile = self.live(pos, self.map.at(pos));
        let water = matches!(part.passage(tile.terrain), Some(Passage::Water(_)));
        let entered = (water && tile.visitable)
            .then(|| self.visit_at(part, player, pos))
            .flatten()
            .is_some_and(|visit| goes_past(self, part, &visit, node == Node::Stop));
        entered
            .then_some(Entry {
                tile,
                stop: None,
                pass: true,
            })
            .ok_or(refused)
    }

    /// Whether a flight's step that the compromise let through, onto or off a tile `player` had
    /// not explored ([`Fog::Assumed`]), may be made as `MoveHero` planned it once revealed
    /// (increment 15's design note §11.1, E08 T142b): the step's passage as if every tile were
    /// explored ([`Side::revealed`]) allows it, as a pass if it planned one (any entry: a flight
    /// crosses a free tile as it does a stop node), as a stop if it planned one (the only row
    /// that reads a step's source, the step up off an object not visited from above, then gives
    /// a pass alone).
    // rule: ADV-MOV-008, ADV-MOV-009
    #[cold]
    #[inline(never)]
    pub(crate) fn revealed_fits(
        &self,
        part: &AdventureRuleset,
        (player, mover): (PlayerId, HeroId),
        (from, node): (Pos, Node),
        (pos, direction, step): (Pos, usize, usize),
        kind: Node,
    ) -> bool {
        let mover = (Side::revealed(player), mover, Mode::Fly(Fog::Truth));
        self.passage(part, mover, (from, node), pos, direction, step)
            .is_ok_and(|entry| kind == Node::Pass || entry.stop.is_some())
    }

    /// What a step of `player`'s hero in the boat `boat` allows from the water tile `from` onto
    /// `pos`, whose tile is `tile` as it stands now and on which the hero at index `hero` stands,
    /// if one does (increment 8's design note §7's last column; ADV-SEA-003 to -005, E08 T73).
    /// Every entry is a stop, never a pass:
    ///
    /// - land: a landing ([`Meets::Land`]) onto a free coastal tile ([`Self::free_coast`], D-42),
    ///   else [`AdventureCommandError::Landing`] (a hero on land among them: a boat never reaches
    ///   it); a diagonal landing has no side test (0x4B2867, 0x481CDB); rock: never;
    /// - water: a diagonal only when both side tiles are water (0x4B2703, 0x481D33), else
    ///   [`AdventureCommandError::Coast`]; another hero (in a boat) visited from the boat's tile, a
    ///   battle or a meeting; never an empty boat ([`AdventureCommandError::Boat`], 0x4B26EB); an
    ///   object visited from the neighbouring tile visited from the boat's, an entered one
    ///   entered, a visit not built refused (ADV-SEA-005, ADV-OBJ-003); a blocked tile never;
    ///   plain water a stop.
    // rule: ADV-SEA-003, ADV-SEA-004, ADV-SEA-005
    fn sail_entry<'p>(
        &self,
        part: &'p AdventureRuleset,
        (player, boat): (PlayerId, u32),
        (from, pos): (Pos, Pos),
        tile: StaticTile,
        hero: Option<usize>,
        step: usize,
    ) -> Result<Entry<'p>, AdventureCommandError> {
        let stop = |met| {
            Ok(Entry {
                tile,
                stop: Some(met),
                pass: false,
            })
        };
        let water = |at: Pos| {
            matches!(
                part.passage(self.map.at(at).terrain),
                Some(Passage::Water(_))
            )
        };
        match part.passage(tile.terrain) {
            Some(Passage::Water(_)) => {}
            Some(Passage::Land(_)) if hero.is_none() && self.free_coast(pos, &tile) => {
                return stop(Some(Meets::Land(boat)));
            }
            Some(Passage::Land(_)) => return Err(AdventureCommandError::Landing { step }),
            _ => {
                return Err(AdventureCommandError::Blocked {
                    step,
                    error: StandError::Terrain,
                });
            }
        }
        let sides = [
            Pos::new(pos.x, from.y, from.level),
            Pos::new(from.x, pos.y, from.level),
        ];
        if !sides.into_iter().all(water) {
            return Err(AdventureCommandError::Coast { step });
        }
        if let Some(other) = hero {
            return stop(Some(Meets::Hero(other)));
        }
        if self.is_empty_boat(pos) {
            return Err(AdventureCommandError::Boat { step });
        }
        if !tile.visitable {
            return if tile.blocked {
                Err(AdventureCommandError::Blocked {
                    step,
                    error: StandError::Blocked,
                })
            } else {
                stop(None)
            };
        }
        match self.visit_at(part, player, pos) {
            None => Err(AdventureCommandError::Visit { step }),
            Some(object) if object.pass => stop(None),
            Some(object) => stop(Some(Meets::Object(object))),
        }
    }

    /// Whether a boat may land on `pos`, whose tile is `tile` as it stands now, no hero standing
    /// there (D-42, decision 162; ADV-SEA-003; the original's class 3, survey `E08-sea.md` §3.2): a
    /// tile on the map's coast that no object still on the map blocks or is visited from, with no
    /// event still on the map (whoever it fires for: the original's tile records it) and no hole.
    /// A tile an object left becomes one again (0x5056A5). The refusal tells of an event on a
    /// coastal tile, as the original's path does (batch E8's E8-3).
    // rule: ADV-SEA-003
    pub(crate) fn free_coast(&self, pos: Pos, tile: &StaticTile) -> bool {
        self.map.is_coast(pos)
            && !tile.blocked
            && !tile.visitable
            && !tile.hole
            && self.event_at(pos).is_none()
    }
}
