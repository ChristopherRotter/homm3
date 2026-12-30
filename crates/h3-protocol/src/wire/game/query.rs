//! The whole game's queries (E16 M5 T11, protocol v50; ADR-0018 point 10): what a seat asks of
//! the server's rules ([`GameQuery`]) and what they answer ([`GameAnswer`]), for the seat's
//! player alone: a hero's moves (`h3_game::legal_moves`, which `GameTurn` leaves out as
//! `h3_game::legal_commands` does), a town's hall (`h3_game::GameState::town_offer`), a
//! battle's targets (the battle wire's [`Query`], for the side the player owns in its battle),
//! since v74 (E09 T39b2) the Thieves' Guild (`h3_game::thieves_guild`), since v111 (F4,
//! MCL-Q88) a hero's route to a tile past today's reach (`h3_game::legal_route`, [`Route`]) and
//! since v125 (E09 T81b1) the player's puzzle map (`h3_game::puzzle`, [`Puzzle`]), since v139
//! (E09 T90a) a town screen's facts (`h3_game::town_screen`, [`TownScreen`]; since v158, E24 M7
//! R6, its bars' stacks' upgrades, [`UpgradeOffer`]; since v159, MCL-Q315, its Artifact Merchants,
//! [`Merchants`]; since v165, E24 M7 T9, an ally's heroes there, [`AllyHero`]), since v144 (E12
//! T31) what Visions shows of a wandering monster by a hero (`h3_game::monster_glance`,
//! [`MonsterGlance`]), since v145 (E24 M6 T5f2) a cast's targets
//! (`h3_game::legal_cast_targets`, `h3_game::cast_target_refusal`) and since v149 (E24 M6 T6c1a)
//! the tavern's rumour (`h3_game::rumour`, [`Rumour`]); since v161 what a screen shows while its
//! player holds an artifact (`h3_game::held_artifact`, [`Held`]); since v163 (E24 M8 T10, MCL-Q171
//! (b)) a battle turn's targets whole ([`GameQuery::BattleTargets`]); since v171 (E24 L10) the
//! player's day's income (`h3_game::GameState::day_income`, [`GameQuery::Income`]) and (E24 L3) what
//! a right press on a tile tells beside the view (`h3_game::tile_glance`, [`TileGlance`]).
//!
//! A hero's moves travel as a path tree ([`Moves`]): each tile it can reach today with the points
//! it would have left there, and the path to it as its node's chain of steps, the paths' common
//! beginnings shared, so that an answer is a few numbers per tile, not a path per tile. A client
//! reads it with [`Moves::tiles`], [`Moves::points_left`] and [`Moves::path`], the engine's
//! `h3_adventure::Reach`'s own.
//!
//! The same rules as [`super`]'s. Provisional (E16 M5 T11; the epic's review list): the shapes,
//! the tree's packing, the directions' order.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::{
    Amount, ArmyStack, Artifact, ArtifactAt, ArtifactPlace, ArtifactSale, CastReject, FactsTold,
    Formation, HeldStep, HeroDetails, HeroFacts, ListedName, Pos, QuestLogEntry, SkillLevel,
    StackFacts, StockEntry, TemplatePicture, ThievesGuild, TilePicture, TownArmy, Ways,
};
use crate::wire::setup::MapSummary;
use crate::wire::{Query, Target, WireU64};

/// A question about the whole game for the seat's player (E16 M5 T11, v50).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum GameQuery {
    /// Where the player's hero `hero` may move now (`h3_game::legal_moves`).
    Moves {
        /// The hero.
        hero: u16,
    },
    /// The hall of the player's town `town` (`h3_game::GameState::town_offer`): in its turn or
    /// not, as the original's town list opens it at any time.
    TownOffer {
        /// The town.
        town: u16,
    },
    /// A question about the player's battle, as a battle's seat asks it, for the side the player
    /// owns there.
    Battle {
        /// The question.
        query: Query,
    },
    /// Every target of the player's battle turn (E24 M8 T10, v163; MCL-Q171 (b)): what
    /// [`Query::CastTargets`] answers for each spell its hero may cast now and
    /// [`Query::CreatureCastTargets`] for its active stack, in one message, so that a hero with
    /// many spells does not wait on a message each.
    BattleTargets,
    /// The Thieves' Guild the player may open now (`h3_game::thieves_guild`; TWN-TAV-007, v74).
    ThievesGuild,
    /// The player's hero `hero`'s route to `to`, past today's reach (`h3_game::legal_route`;
    /// ADV-MOV-012, v111): the original's mouse search, each step with its day.
    Route {
        /// The hero.
        hero: u16,
        /// The destination.
        to: Pos,
    },
    /// The routes of the player's hero `hero` to every tile at once (`h3_game::legal_ways`;
    /// ADV-MOV-012, v172): for each tile what [`Self::Route`] answers now, for a client that shows the
    /// mouse's cursor without asking for each tile it crosses.
    Ways {
        /// The hero.
        hero: u16,
    },
    /// The player's puzzle map (`h3_game::puzzle`; TWN-PUZ-001, -002, v125): at any time, as
    /// the original's adventure options open it in the player's turn and the projection changes
    /// nothing.
    Puzzle,
    /// What the scenario information shows in play (`h3_game::scenario`; GAM-SCN-001, v173, E24
    /// L8b): at any time, the same for every player.
    Scenario,
    /// The spells in the book of the player's hero `hero`, each at its mastery and cost on the
    /// ground under the hero (`h3_game::GameState::book_spells`; GAM-SPL-002, v135): asked as the
    /// book opens on the map (E24 M6 T5b), at any time; since v165 also of an ally's garrison
    /// hero whose screen its town's visit opens ([`AllySeen::Held`], TWN-VEW-009). Since E24 M6 T9
    /// (v166) with an own hero's artifacts as the client's window holds them (`h3_game::book_with`:
    /// the Altar's, which moves nothing in the game before it is left).
    Book {
        /// The hero.
        hero: u16,
        /// Its artifacts elsewhere than the game has them, each once; empty: none.
        moved: Vec<MovedArtifact>,
    },
    /// The biography the map's author gave the player's hero `hero` (`h3_game::biography`;
    /// GAM-HER-008, v171; E24 L5), its own or an ally's garrison hero's whose screen it may open
    /// ([`AllySeen::Held`]): asked as the hero screen opens, whose portrait's box shows it.
    Biography {
        /// The hero.
        hero: u16,
    },
    /// What the screen of the player's town `town` shows beside its view (`h3_game::town_screen`;
    /// TWN-VEW-008, v139): the ship, the growth box's parts and since v158 the bars' stacks'
    /// upgrades (E24 M7 R6), asked at each load of the screen
    /// and after each command sent from it, in the player's turn or not; for an ally's town while
    /// the player's hero visits it too.
    TownScreen {
        /// The town.
        town: u16,
    },
    /// What Visions shows of the wandering monster on `at` by the player's hero `hero`
    /// (`h3_game::monster_glance`; ADV-INF-006, v144): asked as the client's right click on a
    /// monster with that hero selected (the original's popup), at any time.
    Monster {
        /// The hero, the one the client has selected.
        hero: u16,
        /// The monster's tile.
        at: Pos,
    },
    /// What a right press on the tile `at` tells beside the view (`h3_game::tile_glance`;
    /// ADV-INF-009, v171): asked as the client's popup of a tile opens (the original's
    /// `object_popup_text`), at any time.
    Tile {
        /// The tile, an object's entrance where the pressed tile is one of its others.
        at: Pos,
    },
    /// Where the player's hero `hero` may cast `spell` now, a spell with a target (Scuttle Boat,
    /// Dimension Door, Town Portal from Advanced), or why not whatever its target
    /// (`h3_game::legal_cast_targets`, `h3_game::cast_target_refusal`; GAM-SPL-001, v145): asked
    /// as the spell book closes on such a spell (E24 M6 T5f2), its target dialog's cursor or its
    /// town list the targets.
    CastTargets {
        /// The hero.
        hero: u16,
        /// The spell, by handle.
        spell: u16,
    },
    /// The tavern's rumour as the player is told it now (`h3_game::rumour`; GAM-RUM-005, v149):
    /// asked as a tavern dialog opens (a town's Tavern, a map Tavern's visit), as the Thieves'
    /// Guild.
    Rumour,
    /// What the hero screens show while the player holds the artifact at `place` of its hero `hero`
    /// on the mouse's cursor, dropped on hero `onto` (`h3_game::held_artifact`; GAM-HER-004,
    /// HER-ART-001, v161; E24 M6 T9): asked as the client picks an artifact up, once for each hero
    /// its window shows, and at any time. The game holds none: a move is one command. Since v167
    /// after `steps` (HER-ART-009), what is in hand then: a window whose player goes on holding
    /// artifacts sends nothing before nothing is in hand ([`Manage::Held`](super::Manage::Held)).
    Held {
        /// The hero it is off.
        hero: u16,
        /// Its place there.
        place: ArtifactPlace,
        /// The hero it would go to: `hero`, another of the player's or its open meeting's ally's.
        onto: u16,
        /// What was done with it so far, in order; empty: just taken up.
        steps: Vec<HeldStep>,
    },
    /// What the player's kingdom gains a day as it stands now (`h3_game::GameState::day_income`
    /// of a day that begins no week; GAM-RES-003, GAM-RES-004, TWN-INC-001, -002, GAM-HCP-002,
    /// v171; E24 L10): asked as the Kingdom Overview opens, whose "Daily Income" is its gold, and
    /// at any time.
    Income,
}

/// The answer to a [`GameQuery`] (E16 M5 T11, v50), by the question's kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum GameAnswer {
    /// A hero's moves.
    Moves {
        /// The hero asked about.
        hero: u16,
        /// Its moves; none when the player's turn is not running, it has an open decision, or
        /// the hero is not its own on the map (`h3_game::legal_moves`).
        moves: Option<Moves>,
    },
    /// A town's hall.
    TownOffer {
        /// The town asked about.
        town: u16,
        /// Its hall; none unless the player owns the town.
        offer: Option<TownOffer>,
    },
    /// A battle's targets.
    Battle {
        /// The targets the server's rules allow, as a battle's `QueryResult` gives them: none
        /// without a battle of the player's.
        targets: Vec<Target>,
    },
    /// A battle turn's targets (v163), at most `h3_battle::MAX_CAST_TARGETS` a spell.
    BattleTargets {
        /// Those of each spell the hero may cast now, in the spells' order (`GameTurn`'s
        /// `castable`): none without a battle of the player's whose side is to act.
        spells: Vec<SpellTargets>,
        /// Those of the active stack's own cast.
        creature: Vec<Target>,
    },
    /// The Thieves' Guild (v74).
    ThievesGuild {
        /// The guild at the player's level: none outside its turn, or without a town with a
        /// standing Tavern or a map Tavern's decision open (`h3_game::thieves_guild`).
        guild: Option<ThievesGuild>,
    },
    /// A hero's route (v111).
    Route {
        /// The hero asked about.
        hero: u16,
        /// The destination asked about.
        to: Pos,
        /// Its route; none when the player's turn is not running, it has an open decision, the
        /// hero is not its own on the map, or the search does not reach `to` as a place to stop
        /// (`h3_game::legal_route`).
        route: Option<Route>,
    },
    /// A hero's routes to every tile (v172).
    Ways {
        /// The hero asked about.
        hero: u16,
        /// Its routes; none as [`Self::Route`]'s when the player's turn is not running, it has an
        /// open decision, or the hero is not its own on the map (`h3_game::legal_ways`).
        ways: Option<Ways>,
    },
    /// The puzzle map (v125).
    Puzzle {
        /// The player's puzzle; none for a player the game does not have or rules without a
        /// town record (`h3_game::puzzle`).
        puzzle: Option<Puzzle>,
    },
    /// The scenario information's facts (v173).
    Scenario {
        /// The facts; none for a player the game does not have.
        scenario: Option<Box<Scenario>>,
    },
    /// A hero's spell book (v135).
    Book {
        /// The hero asked about.
        hero: u16,
        /// Its book's spells in spell order; none for a hero not the player's on the map or in a
        /// garrison of its towns, nor (since v165) an ally's garrison hero whose
        /// town a hero of the player's visits (`h3_game::GameState::book_spells`), and for
        /// artifacts it does not have so (`h3_game::book_with`).
        spells: Option<Vec<BookSpell>>,
    },
    /// A hero's biography of the map's (v171).
    Biography {
        /// The hero asked about.
        hero: u16,
        /// The map's text, decoded as Windows-1252, an empty one too; none where the map gives
        /// none (the client's own then, as the original's) and, every failure alike, for a hero
        /// whose screen the player may not open.
        text: Option<String>,
    },
    /// A town screen's facts (v139).
    TownScreen {
        /// The town asked about.
        town: u16,
        /// Its screen's facts; none for a town the game does not have, and unless the player
        /// owns it or plays the ally's hero visiting it (`h3_game::town_screen`).
        screen: Option<TownScreen>,
    },
    /// A monster as Visions shows it (v144).
    Monster {
        /// The hero asked about.
        hero: u16,
        /// The tile asked about.
        at: Pos,
        /// The monster's count and answer to the hero; none, every failure alike, unless the hero
        /// is the player's on the map, a monster the player sees stands on the tile and the hero's
        /// Visions reach holds it (`h3_game::monster_glance`): the client then shows the ordinary
        /// popup (the creature and its count's word).
        glance: Option<MonsterGlance>,
    },
    /// What a tile tells beside the view (v171).
    Tile {
        /// The tile asked about.
        at: Pos,
        /// What it tells; none, every failure alike, unless the player explored it or sees the
        /// object it belongs to (`h3_game::tile_glance`).
        glance: Option<TileGlance>,
    },
    /// A cast's targets (v145).
    CastTargets {
        /// The hero asked about.
        hero: u16,
        /// The spell asked about.
        spell: u16,
        /// Each tile a `GameCommand::Cast` with it as its target is taken at now (a charged
        /// failure too), in the engine's order (the window's rows, Town Portal's towns in town
        /// order); none when [`GameAnswer::CastTargets::refused`] names why, when the player's
        /// turn is not running or it has an open decision, or with no target in reach (Scuttle
        /// Boat's without an empty boat).
        targets: Vec<Pos>,
        /// The cast's first refusal but its target's own, whatever its target, in the original's
        /// order (the ground's, the door's points and casts of the day, Town Portal's points,
        /// towns and boat: the boxes the original shows before its dialog opens); none when its
        /// tests pass, and outside the player's turn or with a decision open.
        refused: Option<CastReject>,
    },
    /// The tavern's rumour (v149).
    Rumour {
        /// The game's rumour, the same for every player; none unless the player is human, its
        /// turn runs and it owns a town with a standing Tavern or its open decision is a map
        /// Tavern's (the Thieves' Guild's gate), and none in a game without rumours
        /// (`h3_game::rumour`).
        rumour: Option<Rumour>,
    },
    /// A held artifact (v161).
    Held {
        /// The hero asked about.
        hero: u16,
        /// The place asked about.
        place: ArtifactPlace,
        /// The hero asked about to take it.
        onto: u16,
        /// What the screens show; none for a hero not the player's, a place that holds nothing and
        /// an `onto` neither the player's nor its open meeting's ally's
        /// (`h3_game::held_artifact`).
        held: Option<Held>,
    },
    /// The player's day's income (v171).
    Income {
        /// Each resource it gains with its amount, in the core's order, none at 0; none for a
        /// player not in the game.
        income: Option<Vec<Amount>>,
    },
}

/// An artifact of a hero's that a window of its player's holds elsewhere (E24 M6 T9, v166).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovedArtifact {
    /// Its place in the game.
    pub from: ArtifactPlace,
    /// The worn position it is on in the window; none: off the hero, or carried.
    pub to: Option<u16>,
}

/// An artifact held on the mouse's cursor (`h3_game::HeldArtifact`; E24 M6 T9, v161).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    /// The details of each hero that differ now, by hero: of the one it is off, without it, and
    /// after steps of every one they change.
    pub details: Vec<HeldDetails>,
    /// The facts without it of the heroes the player is told them of that change by it, by hero.
    pub facts: Vec<FactsTold>,
    /// The positions of the hero it goes to that take it, ascending.
    pub takes: Vec<u16>,
    /// The positions of the player's own hero it goes to that take it by two moves alone,
    /// ascending (v162).
    pub lifts: Vec<HeldLift>,
    /// Why that hero's backpack refuses it, if it does.
    pub refusal: Option<HeldRefusal>,
    /// Where it goes when it is given to that hero.
    pub back: ArtifactPlace,
}

/// The hero of a trade's acting player as if the artifact on that player's cursor were off it
/// (`h3_game::TradeHeld`; E24 M6 T9, v166): what `ServerMessage::TradeHeld` tells the other player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeHeld {
    /// The hero.
    pub hero: u16,
    /// Its details without it.
    pub details: HeroDetails,
    /// Its facts without it.
    pub facts: Option<HeroFacts>,
}

/// A position that takes a held artifact once what it holds has gone to a backpack's end
/// (`h3_game::HeldLift`; v162).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeldLift {
    /// The position.
    pub position: u16,
    /// Where what it holds goes first; none (v167): both backpacks are full and it stays in hand,
    /// nothing sent before it has a place ([`Manage::Held`](super::Manage::Held)).
    pub to: Option<ArtifactAt>,
}

/// A hero's details as a window shows them while an artifact is held (v167; [`Held::details`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeldDetails {
    /// The hero.
    pub hero: u16,
    /// Its details.
    pub details: HeroDetails,
}

/// Why a backpack refuses a held artifact (`h3_game::HeldRefusal`; v161; the box is the client's).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum HeldRefusal {
    /// It carries its most.
    Full,
    /// It carries no such artifact: a war machine.
    Large,
}

/// A spell's targets in a battle turn (E24 M8 T10, v163; [`GameAnswer::BattleTargets`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellTargets {
    /// The spell, by handle.
    pub spell: u16,
    /// Where its hero may cast it now, as a battle's `QueryResult` gives them.
    pub targets: Vec<Target>,
}

/// The tavern's rumour (E24 M6 T6c1a, v149; GAM-RUM-001 to -005; `h3_game::Rumour`): its kind and
/// what it names, no text but the map's own (since E24 M6 T9). A client shows it in GENRLTXT 217's
/// frame: a text rumour
/// `randtvrn.txt`'s row, a map's rumour the map's own text, a leader GENRLTXT 209 to 212 with the
/// player's name, the Grail's region GENRLTXT 264 or 265 with ArrayTxt's direction, its terrain
/// GENRLTXT 213 with ArrayTxt's terrain text (design note `E24-design-m6.md` §6.33).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Rumour {
    /// A text rumour: `randtvrn.txt`'s row, from 0.
    Text {
        /// The row.
        row: u16,
    },
    /// The map's own rumour: its index in the map's list, from 0 (its text, never its name).
    Map {
        /// The index.
        index: u16,
        /// Its text (`MapTexts::rumours`, cut as the map's other texts): none for an empty one and
        /// in a session whose host gave no texts.
        text: Option<String>,
    },
    /// The single leader of a statistic: GENRLTXT 209 to 212 with the player's display name.
    Leader {
        /// The statistic.
        statistic: LeaderStatistic,
        /// The player leading it.
        player: u8,
    },
    /// The buried Grail's region of its level: GENRLTXT 264 on the surface, 265 below, with
    /// ArrayTxt's record 148 + the region.
    GrailRegion {
        /// The region, 0 north to 7 north-west clockwise, 8 the centre (ArrayTxt's order).
        region: u8,
        /// Whether the Grail lies below the surface.
        underground: bool,
    },
    /// The buried Grail's tile's terrain: GENRLTXT 213 with ArrayTxt's record 158 + the terrain's
    /// original id.
    GrailTerrain {
        /// The terrain's handle.
        terrain: u16,
    },
}

/// A statistic a leader's rumour names (v149; `h3_game::LeaderStatistic`), in the texts' order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeaderStatistic {
    /// The most Obelisks found (GENRLTXT 209).
    Obelisks,
    /// The most artifacts (GENRLTXT 210).
    Artifacts,
    /// The most powerful forces (GENRLTXT 211).
    Army,
    /// The most gold earned (GENRLTXT 212).
    Income,
}

/// What Visions shows of a wandering monster to one hero (E12 T31, v144; ADV-INF-006;
/// `h3_game::MonsterGlance`): its count as it stands and its answer to the hero, the original's
/// popup's lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonsterGlance {
    /// The monster's count as it stands.
    pub count: u32,
    /// Its answer to the hero.
    pub answer: GlanceAnswer,
}

/// What a right press on a tile tells beside the view (E24 L3, v171; ADV-INF-009;
/// `h3_game::TileGlance`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileGlance {
    /// Whether the ground can be dug.
    pub diggable: bool,
    /// The kinds of the guards the viewer's hint shows ([`super::Object::guards`]), in the order
    /// of their first stacks; empty without such guards.
    pub guards: Vec<GuardKind>,
    /// The seer of a Seer's Hut the player's own hero visited ([`super::QuestLogEntry::seer`]), also
    /// once its quest is done; none for any other object.
    pub seer: Option<u8>,
}

/// A kind among an object's guards (E24 L3, v171; `h3_game::GuardKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuardKind {
    /// Its creature's handle.
    pub creature: u16,
    /// The word of its count, its stacks together.
    pub count_word: u8,
}

/// A wandering monster's answer to a hero as Visions shows it (E12 T31, v144; ADV-INF-006;
/// `h3_game::GlanceAnswer`): the visit's first answer, before the army's room and the treasury
/// count (in `faithful` on Easy without the visit's raise of Diplomacy, `ADV-QUIRK-82`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum GlanceAnswer {
    /// It would fight.
    Fight,
    /// It would offer to flee.
    Flee,
    /// It would offer to join for free.
    Join,
    /// It would offer to join for its price.
    JoinForGold {
        /// The price in gold (the monsters' price resource): its creature's cost times its count,
        /// 0 for a creature that costs none.
        price: u32,
    },
}

/// A spell in a hero's book as the book shows it on the map (E24 M6 T5b, v135; GAM-SPL-002;
/// `h3_game::BookSpell`): combat and adventure spells alike, each with the hero's mastery of it
/// and its cost on the ground under the hero, as a cast takes them; since v138 (E24 M6 T5c1) a
/// damage spell with the damage its description names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookSpell {
    /// The spell, by handle.
    pub spell: u16,
    /// The hero's mastery of it there, 0 (none) to 3 (Expert; HER-SPL-003: a special ground's
    /// schools at Expert).
    pub mastery: u8,
    /// Its spell points there (HER-SPL-008).
    pub cost: u16,
    /// For a damage spell, the damage the book's description names (v138): the hero's power
    /// held to 1-99 × the spell's power factor + its effect at the mastery, after the hero's
    /// Sorcery and Orbs, no target; `None` for any other spell.
    pub damage: Option<u32>,
}

/// A player's puzzle map as the player sees it (E09 T81b1, v125; TWN-PUZ-001, -002, TWN-VEW-007;
/// `h3_game::PuzzleView`, the town epic's design note §147): the Obelisks' count, the pieces
/// uncovered and the view's tiles they leave in sight, each by its place in the view: **never the
/// view's place on the map nor the Grail's tile** (decision 284, `docs/06-security.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Puzzle {
    /// The Obelisks the map numbered (n; TWN-OBL-001).
    pub obelisks: u8,
    /// The Obelisks whose mark the player's team holds (v).
    pub visited: u8,
    /// The faction whose puzzle it is (its pieces' pictures and rectangles), by handle: the
    /// player's chosen faction, else the town part's first record's.
    pub faction: u16,
    /// The pieces uncovered, bit `p` for the faction's piece `p` (a decimal string).
    pub pieces: WireU64,
    /// The view's columns: [`Self::tiles`] holds them row by row.
    pub columns: u16,
    /// The view's tiles by their place in it, row by row from its top-left, each
    /// [`PUZZLE_COVERED`], [`PUZZLE_OUTSIDE`] or a terrain's handle plus [`PUZZLE_TERRAIN`]
    /// ([`Self::tile`]); none without a map (no numbered Obelisk or no Grail's place): the pieces
    /// alone.
    pub tiles: Vec<u16>,
    /// What the original's puzzle map draws on the tiles in sight (E09 T81b2, decision 306): the
    /// game's session reads it from the map's pictures ([`PuzzlePictures`]); empty from a session
    /// whose host gave it none, and from the engine's projection alone.
    pub pictures: PuzzlePictures,
}

/// The map's pictures a puzzle's view draws (E09 T81b2, v125; decision 306, the town epic's
/// design note §147): the original's puzzle map (`puzzle_map_show` 0x41A7F0 draws the adventure
/// view in its puzzle mode, `puzzle_view` 0x6989F4) draws each tile's terrain and the
/// decoration standing there, never a river, a road, a flat object, a hero, a boat nor any other
/// object (a town, a mine, a monster). The session reads them at the view's place on the map,
/// which it never tells (`h3_game::puzzle_origin`, decision 284): each tile and object by its
/// place in the view, only on the tiles the uncovered pieces lay open (v171: in part or whole,
/// `h3_game::puzzle_opened`; [`Puzzle::tiles`] tells those alone whose centre shows, so a tile
/// at an opening's edge is covered there and has its picture here).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PuzzlePictures {
    /// The distinct terrain pictures of [`Self::tiles`], in the order it first uses them: each the
    /// map's tile picture with its terrain's code and picture and its mirrors (the flags' bits 0
    /// and 1) alone, every other byte and bit 0 (no river, road or coast).
    pub palette: Vec<TilePicture>,
    /// The view's tiles' pictures, row by row as [`Puzzle::tiles`], each its place in
    /// [`Self::palette`] from 1: 0 for a tile covered whole or off the map; the trailing 0s left
    /// out.
    pub tiles: Vec<u32>,
    /// The tiles open but off the map (v171), each `[place, frame]`: its place in
    /// [`Puzzle::tiles`] and the original's picture of the map's edge drawn there
    /// ([`PuzzleEdge`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<PuzzleEdge>,
    /// The templates of [`Self::objects`], numbered by their place, in the order they first use
    /// them.
    pub templates: Vec<TemplatePicture>,
    /// The decoration drawn on the tiles in sight, in the map's order among themselves (a tile's
    /// draw list keeps it at equal layers, as [`super::Pictures::objects`]): an object of the
    /// map's file of a class 114 to 161 but the Hole's (124) and 139 to 146 (the river deltas'),
    /// its template not flat (priority 0), its picture drawing a body or a shadow on a tile in
    /// sight, as the session's own scenery. Such objects never leave the map.
    pub objects: Vec<PuzzleObject>,
}

/// What the scenario information shows in play beside what every view tells (the players' colours,
/// teams, kinds, handicaps and bonuses, the conditions): v173, E24 L8b (`h3_game::scenario`,
/// GAM-SCN-001). The original shows it every player, so this answer alone tells one of the others'
/// factions and first heroes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// The map's header as the game's host read it (no save's part); none from a session whose
    /// host gave none.
    pub map: Option<MapSummary>,
    /// The game's difficulty (0 easy to 4 impossible in the original packs).
    pub difficulty: u8,
    /// Each player as the game was begun, by its index.
    pub players: Vec<BegunPlayer>,
    /// The town the special victory names, if it names one.
    pub victory_town: Option<NamedTown>,
    /// The town the special loss names, if it does.
    pub loss_town: Option<NamedTown>,
    /// The hero the special victory names, if it does, by its id: its own name is its look's, which
    /// every player is told ([`HeroLooks`](super::HeroLooks)).
    pub victory_hero: Option<u16>,
    /// The hero the special loss names, if it does.
    pub loss_hero: Option<u16>,
    /// The monster the special victory names, if it does.
    pub monster: Option<NamedMonster>,
}

/// A player as the game was begun (`h3_game::BegunView`; v173).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BegunPlayer {
    /// Its faction's handle, a Random choice drawn; none for a player without one.
    pub faction: Option<u16>,
    /// Its first hero, whatever became of it since; none for a player that began without one.
    pub hero: Option<FirstHero>,
}

/// A player's first hero (v173).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FirstHero {
    /// The hero.
    pub hero: u16,
    /// Its type's handle.
    pub hero_type: u16,
}

/// A town a condition's text names (`h3_game::NamedTown`; v173).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedTown {
    /// The town's id.
    pub town: u16,
    /// Its name.
    pub name: String,
    /// The listed name's place, for a client that names it from its own catalogue; none for a
    /// map's name.
    pub listed: Option<ListedName>,
    /// It has a Fort, a Citadel or a Castle now (the original's word for it: a castle, else a
    /// town).
    pub fortified: bool,
}

/// A monster a condition's text names (`h3_game::NamedMonster`; v173): never its tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedMonster {
    /// Its creature's handle.
    pub creature: u16,
    /// Where it stands: the original's direction, 0 north, then clockwise to 7 north-west, 8 the
    /// middle.
    pub direction: u8,
    /// It stands underground.
    pub underground: bool,
}

/// A tile of a puzzle's view off the map ([`PuzzlePictures::edges`], v171): on the wire the array
/// `[place, frame]`, its place in the view, row by row, and the frame of the original's picture of
/// the map's edge there (0 to 35: 0x412900, the corners 16 to 19, the sides four frames each by
/// the tile's place along them, further out by both).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PuzzleEdge(pub u16, pub u8);

impl PuzzleEdge {
    /// The frame of the original's picture of the map's edge (`edg.def`) at the tile (`x`, `y`) off
    /// a map of `side` (0x412900, `docs/epics/E24-design.md` §1.4): the corners 16 to 19, the sides
    /// four frames each by the coordinate along them, every tile further out by both.
    pub fn frame(x: i32, y: i32, side: i32) -> u8 {
        let along = |v: i32| u8::try_from(v & 3).unwrap_or(0);
        let on = |v: i32| (0..side).contains(&v);
        let (right, below) = (x == side, y == side);
        if x == -1 && y == -1 {
            16
        } else if right && y == -1 {
            17
        } else if right && below {
            18
        } else if x == -1 && below {
            19
        } else if y == -1 && on(x) {
            20 + along(x)
        } else if right && on(y) {
            24 + along(y)
        } else if below && on(x) {
            28 + along(x)
        } else if x == -1 && on(y) {
            32 + along(y)
        } else {
            along(x) + 4 * along(y)
        }
    }
}

/// An object a puzzle's view draws ([`PuzzlePictures::objects`]): on the wire the array
/// `[column, row, template]`:
///
/// - `column`, `row`: its anchor (the template's bottom right tile) by its place relative to the
///   view's top-left; never negative (an object's tiles lie left of and above its anchor, and one
///   is in the view), but past the view's last column or row for an object whose picture reaches
///   in from the right or below;
/// - `template`: its template, by its number in [`PuzzlePictures::templates`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PuzzleObject(pub u16, pub u16, pub u32);

impl PuzzleObject {
    /// Its anchor's column and row relative to the view's top-left.
    pub const fn place(&self) -> (u16, u16) {
        (self.0, self.1)
    }

    /// Its template, by its number in [`PuzzlePictures::templates`].
    pub const fn template(&self) -> u32 {
        self.2
    }
}

/// A tile of [`Puzzle::tiles`] under a covered piece, or in no piece.
pub const PUZZLE_COVERED: u16 = 0;
/// A tile of [`Puzzle::tiles`] in sight but off the map: nothing drawn.
pub const PUZZLE_OUTSIDE: u16 = 1;
/// The first terrain's code in [`Puzzle::tiles`]: a tile in sight is its terrain's handle plus
/// this.
pub const PUZZLE_TERRAIN: u16 = 2;

/// What a player sees on a tile of its puzzle's view ([`Puzzle::tile`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PuzzleTile {
    /// Under a covered piece (or in no piece): nothing of the map.
    Covered,
    /// In sight but off the map: nothing drawn.
    Outside,
    /// In sight: the map's terrain there, by handle.
    Terrain(u16),
}

impl Puzzle {
    /// The view's tile at `place` (row by row from its top-left); none past the view.
    pub fn tile(&self, place: usize) -> Option<PuzzleTile> {
        self.tiles.get(place).map(|&code| match code {
            PUZZLE_COVERED => PuzzleTile::Covered,
            PUZZLE_OUTSIDE => PuzzleTile::Outside,
            terrain => PuzzleTile::Terrain(terrain - PUZZLE_TERRAIN),
        })
    }
}

/// The steps of a path tree, by direction (E16 M5 T11): `DIRECTIONS[d]` is the column's and the
/// row's change of a step in direction `d`, clockwise from north (the row above): north,
/// north-east, east, south-east, south, south-west, west, north-west.
pub const DIRECTIONS: [(i8, i8); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// A hero's route to a tile, past today's reach (F4, MCL-Q88, v111; `h3_game::legal_route`,
/// `h3_adventure::Route`): its steps from the hero's tile, each a direction ([`DIRECTIONS`]) and
/// the day it falls on (0 today: the original's green arrows, the rest red; the original's cursor
/// shows the last step's day plus 1, at most 4). The path the original's mouse search shows, which
/// for a tile of today's reach can differ from [`Moves`]' path (MCL-Q19, `ADV-QUIRK-71`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    /// The hero's tile, on its level: the route stays on it.
    pub origin: Pos,
    /// Each step's direction, the first from the hero's tile.
    pub steps: Vec<u8>,
    /// Each step's day, as many as `steps`, never falling.
    pub days: Vec<u32>,
}

impl Route {
    /// The tiles the steps enter, in order, as `MoveHero` takes them (a day's prefix at a time);
    /// none for a malformed route: `days` and `steps` of different lengths, a direction past
    /// [`DIRECTIONS`], a step off the map's range.
    pub fn tiles(&self) -> Option<Vec<Pos>> {
        if self.days.len() != self.steps.len() {
            return None;
        }
        let mut at = self.origin;
        let mut tiles = Vec::with_capacity(self.steps.len());
        for &direction in &self.steps {
            let (dx, dy) = *DIRECTIONS.get(usize::from(direction))?;
            at = Pos {
                x: at.x.checked_add_signed(i16::from(dx))?,
                y: at.y.checked_add_signed(i16::from(dy))?,
                level: at.level,
            };
            tiles.push(at);
        }
        Some(tiles)
    }
}

/// Where a hero may move today (E16 M5 T11; `h3_game::legal_moves`, `h3_adventure::Reach`): the
/// tiles it can reach over the tiles its owner has explored, each with the points it would have
/// left there and the path to it, as a tree of steps from its tile.
///
/// The tree's node 0 is the hero's tile; node `k` from 1 is `steps[k - 1]`, packed as
/// `8 * parent + d`: one step in direction `d` ([`DIRECTIONS`]) from node `parent`, an earlier
/// node. A path is a node's chain back to node 0, reversed: the tiles it steps onto, as
/// `MoveHero` takes them. `left[k - 1]` is 0 for a node no path ends on (a tile the path passes),
/// else the points the hero would have left on node `k`'s tile plus 1: that tile is reachable,
/// and the chain is its path. Each reachable tile is one node's.
///
/// Since v109 (E24 M5 T11d, the map-client lane's, `cross-lane`; MCL-Q37 (a) for the guarded
/// tiles) `guarded` names the reachable tiles a monster guards (ADV-MON-005) by their nodes: a
/// step there is the walk's last and the guard's visit (ADV-MON-006), which the reach's tree
/// alone does not tell from a tile where the points run out; the original's cursor shows the
/// attack over such a tile (`tile_cursor_kind` 0x40E280, the vision word's guard bit). Only the
/// tiles the hero reaches over its owner's explored tiles, as the original's pathfinder's nodes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moves {
    /// The hero's tile, on its level: every path stays on it.
    pub origin: Pos,
    /// The hero's points now.
    pub points: u32,
    /// The tree's steps, node 1 first.
    pub steps: Vec<u32>,
    /// Each node's points left plus 1, 0 for a tile a path passes; as many as `steps`.
    pub left: Vec<u32>,
    /// The nodes (from 1, ascending) of the reachable tiles a monster guards (v109).
    pub guarded: Vec<u32>,
    /// The entrances the player has explored of the towns and map garrisons not of its team that
    /// an army defends (v171, E24 L5; MCL-Q37 (a), TWN-VEW-010, `h3_game::defended`), reached
    /// today or not: the original's cursor shows the attack there whatever the player knows of
    /// their garrisons.
    pub defended: Vec<Pos>,
}

impl Moves {
    /// The tile of each node, node 0's (the hero's) first; `None` for a malformed tree: `left`
    /// and `steps` of different lengths, a parent not earlier, a step off the map's range.
    pub fn nodes(&self) -> Option<Vec<Pos>> {
        if self.left.len() != self.steps.len() {
            return None;
        }
        let mut tiles = vec![self.origin];
        for &step in &self.steps {
            let (parent, direction) = unpack(step);
            let from = *tiles.get(parent)?;
            let (dx, dy) = DIRECTIONS[direction];
            tiles.push(Pos {
                x: from.x.checked_add_signed(i16::from(dx))?,
                y: from.y.checked_add_signed(i16::from(dy))?,
                level: from.level,
            });
        }
        Some(tiles)
    }

    /// Every tile the hero can reach today but its own, in the tree's order, with the points it
    /// would have left there (`h3_adventure::Reach::tiles`); none for a malformed tree.
    pub fn tiles(&self) -> Vec<(Pos, u32)> {
        let nodes = self.nodes().unwrap_or_default();
        let reached = nodes.into_iter().skip(1).zip(&self.left);
        reached
            .filter(|&(_, &left)| left > 0)
            .map(|(tile, &left)| (tile, left - 1))
            .collect()
    }

    /// The reachable tiles a monster guards ([`Moves::guarded`], v109), in their nodes' order;
    /// a node that names no reachable tile left out, none for a malformed tree.
    pub fn guarded_tiles(&self) -> Vec<Pos> {
        let nodes = self.nodes().unwrap_or_default();
        let reached = |&k: &u32| {
            let k = usize::try_from(k).unwrap_or(usize::MAX);
            let left = *self.left.get(k.checked_sub(1)?)?;
            (left > 0).then(|| nodes.get(k).copied()).flatten()
        };
        self.guarded.iter().filter_map(reached).collect()
    }

    /// The points the hero would have left on `to` (on its own tile: its points now), if it can
    /// reach it today (`h3_adventure::Reach::points_left`).
    pub fn points_left(&self, to: Pos) -> Option<u32> {
        if to == self.origin {
            return Some(self.points);
        }
        let mut tiles = self.tiles().into_iter();
        tiles.find(|&(tile, _)| tile == to).map(|(_, left)| left)
    }

    /// The path to `to`, if the hero can reach it: the tiles it steps onto, in order, without its
    /// own (empty for its own tile), as `MoveHero` takes them (`h3_adventure::Reach::path`).
    pub fn path(&self, to: Pos) -> Option<Vec<Pos>> {
        if to == self.origin {
            return Some(Vec::new());
        }
        let nodes = self.nodes()?;
        let ends = nodes
            .iter()
            .skip(1)
            .zip(&self.left)
            .position(|(&tile, &left)| tile == to && left > 0)?;
        let mut path = Vec::new();
        // Node `ends + 1`'s chain: each parent is an earlier node, so the walk ends at node 0.
        let mut node = ends + 1;
        while node > 0 {
            path.push(nodes[node]);
            node = unpack(self.steps[node - 1]).0;
        }
        path.reverse();
        Some(path)
    }
}

/// A step's parent node and direction.
fn unpack(step: u32) -> (usize, usize) {
    let parent = usize::try_from(step >> 3).unwrap_or(usize::MAX);
    (parent, usize::try_from(step & 7).unwrap_or(0))
}

/// What a town's screen shows beside the town's view (E09 T90a, v139; TWN-VEW-008,
/// `h3_game::TownScreenView`; MCL-Q300, MCL-Q303): never kept or told, asked. The three arrays are
/// vectors so that a town tree of another length (E18) moves no wire. Since v158 (E24 M7 R6) the
/// bars' stacks' upgrades, since v159 the Artifact Merchants, since v165 an ally's heroes there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownScreen {
    /// Whether the screen draws the ship (the original's building 20): the town's Shipyard
    /// standing and its spot taken, by an empty boat or a hero (TWN-SHY-001).
    pub ship: bool,
    /// Each creature index's growth a week as the town's cells show it (index `level - 1` the
    /// level's creature, `level - 1 + 7` its upgrade; 0 without the index's dwelling).
    pub growth: Vec<u16>,
    /// The owner's Statue share a week more, in basis points of the base and the castle's
    /// (TWN-GRO-001).
    pub share_bp: u16,
    /// What each level grows more by the town's heroes' Legion, from level 1.
    pub legion: Vec<u16>,
    /// What each creature index grows more by the owner's dwellings on the map.
    pub dwellings: Vec<u16>,
    /// The upgrades of the bars' stacks the player may give (v158, E24 M7 R6; TWN-UPG-001,
    /// `h3_game::UpgradeOffer`): the upper bar's of its own town, then its visitor's, in slot
    /// order, a specialist's target before the town's; exactly those `TownCommand::Upgrade` takes
    /// in the player's turn.
    pub upgrades: Vec<UpgradeOffer>,
    /// The town's Artifact Merchants as the player's market window shows them (v159, MCL-Q315 (a);
    /// TWN-MKT-004, `h3_game::MerchantsView`), on any turn: none without the player's visitor there
    /// or without the merchants standing.
    pub merchants: Option<Merchants>,
    /// An ally's heroes at the town as the bars and their dialogs show them (v165, E24 M7 T9;
    /// TWN-VEW-009, `h3_game::AllyHeroView`): the garrison hero, then the visitor; none of the
    /// player's own.
    pub allies: Vec<AllyHero>,
}

/// An ally's hero at a town whose screen the player may open (E24 M7 T9, v165; TWN-VEW-009,
/// `h3_game::AllyHeroView`): what the original's town screen shows of it and nothing else, told at
/// the ask alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllyHero {
    /// The hero.
    pub hero: u16,
    /// Its hero type, by handle.
    pub hero_type: u16,
    /// Its army by slot.
    pub army: Vec<ArmyStack>,
    /// What shows of it by its bar.
    pub seen: AllySeen,
}

/// What a town's screen shows of an ally's hero beside its army, by its bar (v165;
/// `h3_game::AllySeen`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AllySeen {
    /// The visitor of the player's own town, whose portrait opens no hero screen on the town's, but
    /// does on the Kingdom Overview's row of it.
    Visitor {
        /// Each stack's numbers with the hero and the town: its dialog's.
        stacks: Vec<StackFacts>,
        /// Whether the town's Mage Guild offers it a spell book for the player's gold
        /// (TWN-GLD-007).
        book: bool,
        /// What its hero screen shows (v171, E24 L10: the Kingdom Overview's portrait opens it).
        screen: AllyScreen,
    },
    /// The garrison hero of the ally's town that a hero of the player's visits, whose portrait
    /// opens its hero screen: what that shows, so neither its base primary skills, the levels last
    /// offered nor its spells (its book is [`GameQuery::Book`]'s).
    Held {
        /// Its level.
        level: u8,
        /// Its experience points.
        experience: u32,
        /// Its secondary skills with their levels, in display order.
        skills: Vec<SkillLevel>,
        /// Its worn artifacts by position, one entry per position of the ruleset's slots.
        worn: Vec<Option<Artifact>>,
        /// Its backpack's artifacts, in backpack order.
        backpack: Vec<Artifact>,
        /// Its spell points.
        mana: u16,
        /// Its facts as its owner has them (GAM-HER-004), its owner's Alliance's flag among them.
        facts: HeroFacts,
        /// Its battle formation.
        formation: Formation,
        /// Its tactics flag.
        tactics: bool,
        /// Its owner's quest log (v171, E24 L5; ADV-QST-011, MCL-Q331 (b)): what the screen's Quest
        /// Log opens, as [`super::GameObservation::quests`] tells the viewer its own.
        quests: Vec<QuestLogEntry>,
    },
}

/// What an ally's visitor's hero screen shows ([`AllySeen::Visitor`], v171; `h3_game::AllyScreen`): the
/// same as [`AllySeen::Held`] tells of a garrison hero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllyScreen {
    /// Its level.
    pub level: u8,
    /// Its experience points.
    pub experience: u32,
    /// Its secondary skills with their levels, in display order.
    pub skills: Vec<SkillLevel>,
    /// Its worn artifacts by position, one entry per position of the ruleset's slots.
    pub worn: Vec<Option<Artifact>>,
    /// Its backpack's artifacts, in backpack order.
    pub backpack: Vec<Artifact>,
    /// Its spell points.
    pub mana: u16,
    /// Its facts as its owner has them (GAM-HER-004), its owner's Alliance's flag among them.
    pub facts: HeroFacts,
    /// Its battle formation.
    pub formation: Formation,
    /// Its tactics flag.
    pub tactics: bool,
    /// Its owner's quest log.
    pub quests: Vec<QuestLogEntry>,
}

/// A town's Artifact Merchants for the player's hero there (`h3_game::MerchantsView`; MCL-Q315
/// (a), v159): the merchants' part of the [`MarketWindow`](super::MarketWindow) its
/// `TownCommand::Market` opens in its turn, so that a client shows them on another player's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Merchants {
    /// The window's hero.
    pub hero: u16,
    /// The stock, each entry's artifact (none once bought) and price per resource.
    pub stock: Vec<StockEntry>,
    /// Each place of the hero's that sells, its artifact and price per resource.
    pub artifact_sales: Vec<ArtifactSale>,
}

/// An upgrade of a stack of a town's bars (`h3_game::UpgradeOffer`; E24 M7 R6, v158): what
/// `TownCommand::Upgrade` names, with the stack it is offered for, so that a client holds an
/// answer older than the army apart from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpgradeOffer {
    /// The bar.
    pub army: TownArmy,
    /// The stack's slot.
    pub slot: u8,
    /// The stack's creature's handle.
    pub creature: u16,
    /// The stack's count.
    pub count: u32,
    /// The handle of the creature it becomes.
    pub target: u16,
    /// The price for the whole stack.
    pub price: Vec<Amount>,
    /// Whether the player's treasury holds the price.
    pub payable: bool,
}

/// A town's hall as its owner sees it (E16 M5 T11; `h3_game::TownOffer`), each set a bit per
/// building of the town's faction's record as [`super::TownBuildings`]' (bit `i` the building of
/// index `i`, a decimal string), each holding the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownOffer {
    /// The buildings it may still build some day, ever built or not (the hall's "not now"
    /// against "never").
    pub possible: WireU64,
    /// The buildings the hall offers now: none while the town was built in today (TWN-BLD-004).
    pub buildable: WireU64,
    /// Those of `buildable` whose price the owner's treasury holds now: the builds `GameTurn`
    /// lists for the town.
    pub payable: WireU64,
}
