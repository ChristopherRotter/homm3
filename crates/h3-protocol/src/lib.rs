//! The server's published language and session core (E16, ADR-0018): the wire messages, their
//! bounded codec and the mapping to and from the engine's types, and the sans-I/O session core
//! that hosts one game for its seats. Nothing here touches a socket, a clock or a file: the host
//! (`h3-server`) passes bytes and the time in and sends what comes out.
//!
//! - [`wire`]: the published language, every message in both directions (M1 T1);
//! - [`codec`]: one JSON document per frame, bounded and panic-free (M1 T1);
//! - [`map`]: the mapping to and from the battle's commands, events and observation, which
//!   projects everything outbound for its viewer (M1 T1);
//! - [`connection`]: a connection's own messages, the hello and the ping (M1 T2);
//! - [`session`]: the session core, one hosted battle: seats, tokens, the authoritative loop, the
//!   bot hook, the viewers' records and the journal (M1 T2);
//! - [`record`]: a record read back, a battle's or a whole game's, every client's reader (E24 M5
//!   T2c);
//! - [`lobby`]: the server's offers and games, created within limits and listed (M2 T1);
//! - [`account`]: login and display names, keys as hex, the bytes a login signs (M3 T1);
//! - [`ladder`]: the ladders' queues, the matcher and a match's answers (M4 T2);
//! - [`card`]: the server's signed card, its bounds and its reading (M6 T2), the chain of vouching
//!   of the cards it relays (M6 T3);
//! - [`list`]: lists of servers signed by a list's key, their bounds and their reading (M6 T5);
//! - [`upload`]: a host's map file in pieces, as base64 text (E24 M8 T2c2a);
//! - [`setup`]: a game in setup, the network scenario screen the server judges (E24 M8 T7b1),
//!   since v168 of a saved game too (`wire::save`).
//!
//! Logic crate in the adapter layer (ADR-0018 point 1): pure, deterministic, `no_std` + `alloc`
//! (ADR-0003, ADR-0005). The lint header below is required and checked by `cargo xtask check-arch`.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::float_arithmetic,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::exit
)]
#![warn(missing_docs)]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod account;
pub mod card;
pub mod codec;
pub mod connection;
pub mod ladder;
pub mod list;
pub mod lobby;
pub mod map;
pub mod record;
pub mod session;
pub mod setup;
pub mod upload;
pub mod wire;

/// The version of the wire protocol: sent in the hello and bumped on every change of the messages
/// or their encoding (ADR-0018 point 4). Before 1.0 a server accepts exactly its own version.
/// v21 (R01, the content split): the manifest and the offers carry the battle part's hash beside
/// the core's. v22 (E17 M1, CLT-Q3): the observation names the natural obstacles' types, the key
/// tables list the obstacle types. v23: a two-hex stack's position (its hex, the hexes of moves
/// and attacks) is its rear hex, as in the original (BAT-GEO-002). v24 (E16 M6 T1, ADR-0021 point
/// 1): the hello names a nonce and the address the client dialed; the welcome carries the server's
/// key and its signature. v25 (E16 M6 T2, ADR-0021 point 2): `Describe` and `Described`, the
/// server's signed card. v26 (E16 M6 T3, ADR-0021 point 3): `ListPeers` and `Peers`, the cards a
/// server relays. v27 (E16 M6 T5, ADR-0021 point 5): `Lists` and `ListsAre`, the signed lists of
/// servers a server serves. v28 (E04c T2b, ADR-0022): the observation names the special
/// battlefield and the anti-magic garrison; the key tables list the battlefields. v29 (E17
/// CLT-Q1): a walker's `Moved` comes hex by hex, one per position of its path (BAT-MOV-003); the
/// message is unchanged, its meaning is new. v30 (E04c T5, ADR-0023): the observation names the
/// town the battle is fought at (`wire::Siege`); the events `GateOpened`, `GateClosed`,
/// `MoatDamage`. v31 (E04c T6, ADR-0023 point 6): the wall shots: the command `ShootWall`, the
/// events `WallShot`, `WallQuaked`, `WallDestroyed`, the rejections `CannotShootWalls` and
/// `NoSuchPart`, the town's wall parts, a hero's command of its Catapult. v32 (E04c T7d, ADR-0023
/// point 7): the observation names the game's difficulty and, per side, whether its player is
/// human. v33 (E04c T7e, ADR-0013 point 4): the own hero's Ballista names its Artillery level.
/// v34 (the server lane's inbox, 2026-10-19): the query `CreatureCastTargets`; a side's
/// `may_retreat` is as the viewer knows it (a town's Escape Tunnel shows to its defender only,
/// BAT-Q50 (4)): the field is unchanged, its meaning is new. v35 (CLT-Q4, CLT-Q6): for viewers,
/// the observation names the battlefield picture's variant, each side's player colour and a
/// hero's sex where its map gave it one. v36 (E17 M5 T5a, BAT-MAG-037): the event `NotCreated`,
/// a clone or summoned stack that found no place. v37 (CLT-Q40): public, for viewers: each
/// side's hero's morale and luck effects with their sources, a siege town's morale and luck
/// buildings and each stack's unclamped morale and luck; a stack's `morale` and `luck` are
/// unchanged (their documentation said "before the timed effects", they always held them). v38
/// (the server lane's inbox, CLT-Q20, CLT-STUB-3): the messages are unchanged, their order is
/// new: every viewer hears the battle's start's events in an `Events` message when the game
/// starts, before any command, and its last `Snapshot`, the battle as it ended, before
/// `GameEnded` (a seat's own hero's Eagle Eye picks, which no event shows). v39 (E16 M5 T5a): the
/// whole game's messages `GameSnapshot`, `GameEvents`, `GameTurn`, `GameAccepted` and
/// `GameRejected`, which an in-process game session sends its players (`session::game`). v40
/// (E08 T105b2, ADV-TEL-008): the game's adventure command `Revisit` (the entered object under a
/// hero visited again) and its rejection `NothingToRevisit`. v41 (E09 T18c, TWN-EVT-001): the
/// game's event `TownEventFired`, a town event fired at its owner's turn start. v42 (SRV-Q26 (b),
/// the adventure lane's inbox): the game's adventure event `MovementChanged`, a hero's movement
/// points left and day's maximum after a command that changed them, its owner's alone. v43 (E16
/// M5 T5c, SRV-Q26 (a)): the whole game's message `GameReveal`, what a viewer newly sees after a
/// command that explored tiles for it (`h3_game::reveal`); a view's objects in tile order
/// (`wire::game::Object::place`), no longer the map's: the field is unchanged, its order is new;
/// a game's battle's last `Snapshot`, as each owner's side saw it when it ended (SRV-Q27 (1),
/// `h3_game::Sink::battle_ended`), right after the `GameEvents` that end it: the message is
/// unchanged, its order is new. v44 (E16 M5 T7a1): a reveal's tiles packed
/// (`wire::game::AdventureReveal`: a palette of their views and one rectangle per level, an index
/// per tile, no longer a list of tiles each with its view); a game's player may get a fresh
/// `GameSnapshot` after a command (`session::game`: its record is cut at its snapshots). v45 (E16
/// M5 T8a): a whole game's seats over the wire: the client messages `GameJoin` (a player's seat,
/// taken by account or token as a battle's) and `GameCommand`, the answer `GameJoined`, the
/// refusal `NoSuchSeat`, the session's rejections `NotSeated` and `NotStarted` (`GameRejected`,
/// numbered 0 for a connection without a seat); a re-taken seat gets a fresh `GameSnapshot`. v46
/// (E16 M5 T8b): a seat's commands numbered against resends (`GameCommand`'s `seq` strictly
/// increasing, a resend answered as the first time or rejected `Stale`), `GameJoined`'s `last`, the
/// seat's last number; the host's pause of a whole game (`Pause`, another seat's ask told as
/// `GamePauseAsked`, rejected `AlreadyAsked` once asked; a paused game rejects `NotStarted`). v47
/// (E16 M5 T9a): whole games in the lobby: `Games` lists the server's map offers
/// (`wire::game::MapOffer`) and its whole games (`wire::game::MapGameInfo`), the client message
/// `CreateMapGame` creates one and takes a player's seat in it. v48 (E16 M5 T9b): a whole game's
/// seat downloads its record (`FetchRecord`, answered `Record` with the seat's player's record, its
/// first line a `wire::game::GameRecordHeader`; `GameRejected { NotSeated }` without a seat). v49
/// (E16 M5 T10): a map offer names the computer that plays a whole game's unowned battle sides
/// (`wire::game::MapOffer`'s `computer`, `wire::game::Computer`), whose commands the session
/// tells as the system actor's. v50 (E16 M5 T11): a whole game's queries, the client message
/// `GameQuery` (`wire::game::GameQuery`: a hero's moves, a town's hall, a battle's targets), the
/// answer `GameAnswer` (unnumbered, not recorded; `wire::game::Moves`, a path tree), and at the
/// game's start each player's town events that fired at its turn start inside the build, in a
/// `GameEvents` before any turn: the message is unchanged, its order is new. v51 (E16 M5 T12): a
/// whole game's fresh `GameSnapshot` past half a record's bound comes inside a battle too
/// (`GameObservation::battle` holds it), and a battle's own `Snapshot` opens only a battle the
/// player does not hold yet, by its identity: the messages are unchanged, their order is new. v52
/// (E08 T114a2, the adventure lane's, `cross-lane`): a map garrison's exchange
/// (`wire::game::Decision::Exchange`, the event `ExchangeOpened`), its army in the army commands
/// (`wire::game::ArmyRef::MapGarrison`) and the one owner rule's refusals
/// (`wire::game::ArmyReject`'s `NoGarrison`, `NotOwn`, `OnlyEmpty`).
/// v53 (E09 T26a2): the week's kind (TWN-GRO-002): `WeekStarted`'s `kind` and the game
/// observation's `week` (`wire::game::Week`), the fold keeping it. v54 (E08 T114b, the adventure
/// lane's, `cross-lane`): the map garrisons a viewer sees (`wire::game::GameObservation`'s and
/// `GameReveal`'s `garrisons`, `wire::game::MapGarrison`) and their changes (the events
/// `GarrisonChanged`, `GarrisonStackSeen`). v55 (E09 T26b, the
/// town lane's, `cross-lane`): a town's owner sees its available creatures and its Portal of
/// Summoning (TWN-VEW-004: `wire::game::TownBuildings`' `available` and `portal`,
/// `wire::game::Summoned`), told as `TownChanged` after the week, the month, a town event's
/// creatures and each Portal's draw: the messages' order is new where a neutral garrison's week or
/// a count changes a view.
/// v56 (E16 M5 T14, `cross-lane`): the system actor's own commands for a player
/// (`wire::game::GameCommand::System`, `wire::game::SystemCommand`: its turn ended, its
/// decision's default answer, its battle side's command) and their refusal from a seat
/// (`wire::game::GameReject::SystemOnly`). v57 (E08 T115a, the adventure lane's, `cross-lane`):
/// the battle bonuses are the hero on the map's (`wire::game::OwnMapHero`'s `bonuses`, with the
/// once-marks' amounts, `wire::game::VisitBonus`, and its `timed` marks), no longer the details'
/// (`HeroDetails`' `bonuses` and the changes `Bonus`, `ClearBonuses` gone); their changes are the
/// adventure events `BonusChanged`, `OnceMarkChanged` and `TimedMarkChanged`, the owner's alone,
/// after `MovementChanged`.
/// v58 (E16 M5 T16): the whole game's clock (`ServerMessage::GameClock`, `wire::game::GameClock`:
/// a player's turn timer, its battle's chess clocks against another player's hero, its level-up's
/// time, the game waiting for another's level-up); the system's commands at a timer's end (a
/// turn ended, a decision's default answer, a timed-out battle side played by the computer).
/// v59 (E09 T27, the town lane's, `cross-lane`): a town's recruitment
/// (TWN-REC-001, -002): the town command `Recruit`, its refusals `NotRecruiting`, `NotStanding`
/// and `NothingSummoned`, a hire dialog's town garrison target (`wire::game::HireTarget::Garrison`)
/// and its source named as `wire::game::HireSeen` (a map object, a town's creature index or its Portal) in
/// the dialog's view and in `HireOpened`, in place of the object's type and anchor.
/// v60 (E16 M5 T17, after the town lane's T27 took v59): a map offer shows how its games are
/// timed (`wire::game::MapOffer`'s `clock`, `wire::game::OfferClock`: the turn's duration, the
/// level-up's time, a battle's allowance between players).
/// v61 (E08 T115b, the adventure lane's, `cross-lane`): the bonus visitables' adventure events
/// `NothingGained` (with `wire::game::NothingWhy`), `SirensLoss`, `CreaturesUpgraded` and
/// `KindKnown`; the adventure observation's `kinds` (the kind marks the viewer's team holds) and
/// the known object's `Known::Visited` (a Fountain of Fortune, a Magic Spring).
/// v62 (E16 M5 T18, after the adventure lane's T115b took v61): a seat's commands are bounded by
/// the host (`session::game::CommandBounds`): its map commands in its running turn, past which they are rejected `TurnLimit` (ending the
/// turn, answering a decision and fighting a battle still accepted), and its commands in one
/// battle, past which the computer plays its side for the rest of the battle and its own are
/// rejected `BattleLimit`; `GameTurn` then leaves the refused commands out.
/// v63 (E16 M5 T19, the 2b reviewer's findings): `GameReject::WaitingForLevelUp` no longer names
/// whose level-up holds the game (SRV-Q31: the others learn only that it waits); a whole game in
/// the lobby shows its own clock (`wire::game::MapGameInfo`'s `clock`, the offer's at its
/// creation, which a restart keeps); a seat whose turn or battle side's chess clock ran out is
/// sent no battle commands in its `GameTurn` (the computer plays the side), and the game's start
/// tells every player its clock.
/// v64 (E09 T28a, the town lane's, `cross-lane`, after the adventure lane's T115b and the server
/// lane's T18 and T19 took v61 to v63): a town's garrison hero
/// (TWN-ROW-001 to -004): the town command `Heroes` with its move (`wire::game::TownHeroChange`:
/// `Enter`, `Leave`, `Swap`) and its eight refusals (`GarrisonHeld` to `EmptyArmy`), the
/// adventure events `GarrisonEntered` and `GarrisonLeft`, and the owner's garrison heroes in the
/// adventure view (`wire::game::Adventure::garrison_heroes`, `wire::game::GarrisonHero`).
/// v65 (E16 M5 T20, SRV-Q35, after the town lane's E09 T28a took v64): a whole game is void when the system's commands in one battle
/// reach the host's bound with the battle still open (`session::game::CommandBounds::
/// system_per_battle`: a battle both of whose sides the system plays, which its computer did not
/// end): `Goodbye { CommandLimit }` says so too, and a void game rejects every command
/// `NotStarted`.
/// v66 (E16 M5 T22a, SRV-Q36): a whole game's spectators, who see every player's view:
/// `CreateMapGame`'s `spectators` (closed by default), `GameWatch` answered `GameWatching`, each
/// player's messages wrapped in `GameWatched` (the spectator's number, the player, the player's
/// message), `SetSpectators` in a whole game (rejected `NotHost` or `AlreadyStarted`), the lobby's
/// `MapGameInfo::spectators`.
/// v67 (E09 T28b2, the town lane's, `cross-lane`): a town's garrison hero in its views
/// (TWN-VEW-001): `TownOwnerFacts::garrison_hero`, the popup's top level's mark, and
/// `GameEvent::TownChanged`'s `garrison_hero`; a town's garrison as every level shows it is its
/// upper bar, its garrison hero's army with one.
/// v68 (E16 M5 T24, SRV-Q38: 2c's reviewer's consent finding): `GameJoined`'s `spectators`
/// (whether the whole game may be watched, as the lobby lists it) and `GameSpectators`, the
/// host's `SetSpectators` told to every other player before the start; on a server that requires
/// logins a `GameWatch` needs one (`NotLoggedIn`), as a battle's spectator's `Join`.
/// v69 (the battle lane's inbox, 2026-11-15, `cross-lane`; the client lane's gap G1, the user's
/// requirement that a server game behaves as a local one): each `SideView`'s `forbids_casting`
/// (its hero wears the Orb of Inhibition) and `spell_level_limit` (Recanter's Cloak), public as
/// the original's spell book shows them to both sides.
/// v70 (E09 T37a, the town lane's, `cross-lane`): a player's two tavern heroes
/// (TWN-TAV-002): `GameObservation::tavern`, each as the tavern's held hero screen shows it
/// (`TavernHero`: no learned spells, no offered levels, the backpack's first five places and its
/// count), and `GameEvent::TavernOffered` (a slot's head) with `TavernPartSeen` per part after the
/// week's release and fill.
/// v71 (E09 T38a1, the town lane's, `cross-lane`): a tavern hero's hire at a town's Tavern
/// (TWN-TAV-003): `TownCommand::Hire` (the town, the slot), the refusals `NoTavern`,
/// `UnknownSlot` and `EmptySlot`, `GameEvent::HeroHired` (the hero, its type, owner and tile; its
/// slot to the owner alone) and the owner's `HiredPartSeen` per part its slot's view did not show
/// (the offered levels with the worn positions' count, the backpack past its first five, the
/// learned spells), folded into the viewer's heroes on the map.
/// v72 (E09 T38b2, the town lane's, `cross-lane`): a hero's dismissal (GAM-MAN-003):
/// `Manage::Dismiss` (the hero) and its refusals `NotOnMap`, `InTown` and `LastHero`; its
/// `HeroRemoved` as a battle's.
/// v73 (E09 T39a, the town lane's, `cross-lane`): the adventure map's Tavern's decision
/// (GAM-DEC-010): `Answer::Tavern` (a hire by its slot, its closing), `GameReject::Tavern` (the
/// slot, the room, the Tavern's tile held), `Decision::Tavern` (the hero, the Tavern by type and
/// anchor) and its event `TavernOpened`, folded into the viewer's decision whole.
/// v74 (E09 T39b2, the town lane's, `cross-lane`): the Thieves' Guild (TWN-TAV-007 to -009):
/// `GameQuery::ThievesGuild` answered by `GameAnswer::ThievesGuild` (`ThievesGuild`: its level,
/// the rows' places, each player's best hero and creature; none without a Tavern of the asking
/// seat's in its turn), and a Den of Thieves' visit's `ThievesGuildSeen` (the level) with
/// `GuildPartSeen` per part (`GuildPart`: a row's place, a player's parts), told to the
/// visitor's owner alone and not folded (the guild is not in the observation). v75 (E08 T133b,
/// the adventure lane's, `cross-lane`): the market's decision (GAM-DEC-011): `Answer::Market`
/// (`MarketAnswer`: a trade, a transfer, a sale, a purchase, leaving; resources by handle),
/// `GameReject::Market` (`MarketReject`), `Decision::Market` (`MarketWindow`: the screens, the
/// count, the trades' lots, the stacks' lots, the stock with its prices, the recipients) and its
/// event `MarketOpened`, which carries no view (folded as a University's, `SRV-STUB-5`). v76 (E08
/// T134a, the adventure lane's, `cross-lane`): the Altar of Sacrifice's decision (GAM-DEC-012):
/// `Answer::Altar` (`AltarAnswer`: a sacrifice of artifacts by the places' bits, of creatures by
/// slot, leaving), `GameReject::Altar` (`AltarReject`), `Decision::Altar` (`AltarWindow`: the
/// screens, the places, each artifact's and stack's experience, the experience to the next level)
/// and its event `AltarOpened`, which carries no view (folded as a market's, `SRV-STUB-5`). v77
/// (E08 T134b1, the adventure lane's, `cross-lane`): the Hill Fort's decision (GAM-DEC-013):
/// `Answer::HillFort` (`HillFortAnswer`: a row's upgrade by slot, all, leaving),
/// `GameReject::HillFort` (`HillFortReject`), `Decision::HillFort` (`HillFortWindow`: each row's
/// stack, upgrade, price and state, the whole's price and state) and its event `HillFortOpened`,
/// which carries no view (folded as an Altar's, `SRV-STUB-5`). v78 (E09 T47b, the town lane's,
/// `cross-lane`): a town's owner sees its mage guild (TWN-VEW-004, TWN-GLD-003:
/// `wire::game::TownBuildings`' `guild`, the shown spells by level in slot order, `aurora` and
/// `vortex`), folded from `TownChanged` as the rest of the buildings. v79 (E09 T49a2, the town
/// lane's, `cross-lane`): `TownCommand::Open` (TWN-GLD-006: a town screen's opening, its Mana
/// Vortex and its guild's spells), no new refusal or event. v80 (E09 T49b, the town lane's,
/// `cross-lane`): `TownCommand::BuySpellBook` (TWN-GLD-007: a spell book bought at a town's Mage
/// Guild for its hero) and its refusals `TownReject::NoGuild`, `NoHero`, `HasSpellBook`; no new
/// event (the book and the learning are `HeroChanged`).
/// v81 (E08 T141a, the adventure lane's,
/// `cross-lane`; increment 15's design note §16): a Prison's events, `GameEvent::PrisonerFreed`
/// (a hire's shape, its owner's view `TavernHeroHead`), `PrisonerPartSeen` (a `TavernPart`),
/// `PrisonFull`, `PrisonEmptied`; the observation's `hero_list` (the viewer's list of heroes,
/// GAM-HER-003).
/// v82 (E08 T142a, the adventure lane's, `cross-lane`; increment 15's design note §14, §16): the
/// cast on the map, `GameCommand::Cast` (a hero, a core spell, an optional target) and its
/// refusals `GameReject::Cast` (`CastReject`, the spell's own as `SpellReject`); the events
/// `GameEvent::SpellCast` and `AdventureEvent::DaySpellsChanged`; the own hero's `spells`
/// (`DaySpells`: Fly's and Water Walk's levels, the day's Dimension Doors).
/// v83 (E08 T143a, the adventure lane's, `cross-lane`; increment 15's design note §10.1, §10.2,
/// §16): Summon Boat and Scuttle Boat cast; `GameEvent::CastFailed` (a charged failure, its
/// `CastFailure`), `AdventureEvent::BoatSummoned` (a summoned boat's two tiles, each `None` where
/// the viewer does not see heroes), `BoatCreated`, `BoatScuttled`; `SpellReject::NoWater`,
/// `OutOfWindow`, `NoBoat` (`NotBuilt` for Dimension Door alone).
/// v84 (E08 T143b, the adventure lane's, `cross-lane`; increment 15's design note §10.5, §11.2):
/// Dimension Door cast (its arrival a teleporter's `HeroTeleported`, a wrong target `CastFailed`'s
/// `Target`); `SpellReject::NoPoints`, `NoCastsLeft`, `NotFree`, `WrongKind`; `SpellReject::NotBuilt`
/// gone (`ADV-STUB-22` withdrawn: every bound spell casts).
/// v85 (E09 T58a1, the town lane's, `cross-lane`; the town epic's design note §104, §115): a
/// town's market window, `TownCommand::Market` (a town of the actor's) and its refusal
/// `TownReject::NoMarket`; `MarketWindow` and `GameEvent::MarketOpened` name their place
/// (`MarketSeen`: a map market by type and anchor, or a town) and their hero as an option (none
/// possible at a town).
/// v86 (E09 T58b, the town lane's, `cross-lane`; the town epic's design note §107, §115): a town's
/// artifact sale, `MarketAnswer::SellArtifact` (a place of the window's hero, the resource
/// wanted), its refusals `MarketReject::Place` and `NotTradable`, the screen
/// `MarketScreen::SellArtifact` and `MarketWindow::artifact_sales` (each place that sells, its
/// artifact and price per resource).
/// v87 (E09 T59a, the town lane's, `cross-lane`; the town epic's design note §110, §111, §115): a
/// town's services, `TownCommand::BuyWarMachine` (a building of a town of the actor's, the
/// Blacksmith's or the Ballista Yard's war machine for the town's hero) and
/// `TownCommand::BuildBoat` (a boat at the town's Shipyard on its spot), their refusals
/// `TownReject::NoWarMachine`, `HasWarMachine` and `BoatSpotTaken`; no new event (the machine is
/// `HeroChanged`, the boat `BoatBuilt`).
/// v88 (E09 T59b1, the town lane's, `cross-lane`; the town epic's design note §112, §115): a
/// town's Magic University, `TownCommand::University` (a town of the actor's, its visitor or
/// garrison hero the student) and its refusals `TownReject::NoUniversity` and `NotTownHero`;
/// `UniversityVisit` and `GameEvent::UniversityOpened` name their place (`UniversitySeen`: a map
/// University by type and anchor, or a town) in place of the object's type and anchor.
/// v89 (E10 T3b1, the adventure lane's, `cross-lane`; E10's increment 1's design note §5): a
/// meeting with an ally's hero (GAM-TEM-003), `GameEvent::MeetingPartSeen` (the ally's hero's
/// details and army, part by part, `MeetingPart`) and `HeroInfo::army` (that hero's, to the
/// visitor's owner while the meeting is open; its details too), the refusal `GameReject::AllyHero`
/// (no gift to the ally's hero); an ally's dwelling's read-only dialog's refusal
/// `HireReject::ReadOnly` (ADV-DWL-004).
/// v90 (E09 T59b2, the town lane's, `cross-lane`; the town epic's design note §113, §115): a
/// town's Skeleton Transformer, `TownCommand::Transform` (a town of the actor's, the army by
/// `TownArmy`, the visitor's or the upper bar's, and its slot) and its refusals
/// `TownReject::NoTransformer` and `NothingToTransform`; no new event (the stack is
/// `StackChanged`).
/// v91 (E10 T3b2, the adventure lane's, `cross-lane`; E10's increment 1's design note §6): the
/// team's views (GAM-TEM-004): `Player::team`, `HeroInfo::army` for every hero of the viewer's
/// allies (no longer the meeting's alone: a meeting's close drops the ally's hero's details only),
/// `GameEvent::HeroStackSeen` (a slot of an ally's hero's army a command changed, told to the
/// ally); the team's knowledge (ADV-VIS-006): `AdventureEvent::ObjectKnown` with
/// `wire::game::KnownPart` (a part of what an ally's visit taught the viewer of an object: a
/// Shrine's spell, a Witch Hut's skill, the Tree's price entry by entry, a Wagon's, a Tomb's or a
/// Pyramid's emptying, a Fountain's visit), folded into `Adventure::known`.
/// v92 (E10 T4, the adventure lane's, `cross-lane`; E10's increment 1's design note §8, §13, §15):
/// the game's end: `GameEvent::LastTownLost`, `DaysLeft` (the viewer's days without a town),
/// `PlayerDefeated` (`wire::game::Defeat`'s reason, public) and `GameOver` (`GameResult`, public);
/// `AdventureEvent::ObjectFreed` (an ownable made neutral by its owner's defeat); the refusals
/// `GameReject::Defeated` and `GameOver`; `Player::human` and `Player::defeated`,
/// `GameObservation::days_without_town` (the viewer's own) and `GameObservation::result`;
/// `ThievesGuild::of` (the players the guild shows, a defeated one left out: the rows' places and
/// the players by their place in it, no longer by player id).
/// v93 (BAT-Q65 (b), the battle lane's, `cross-lane`): the automatic Ballista's turn handed to a
/// side its setup marks (BAT-WAR-009): the command `Automatic { ask_no_more }`, the rejections
/// `AutomaticOnly` and `NotAutomatic`, and each side's `SideView::leave_question`.
/// v94 (E10 T6a, the adventure lane's, `cross-lane`; E10's increment 1's design note §14, §16;
/// merged after v93, which it had taken): the host's hand-over (GAM-END-008),
/// `SystemCommand::HandOver` (a human player's colour to the computer), its refusal
/// `GameReject::NotHuman` and `GameEvent::PlayerHandedOver` (public, folded into
/// `Player::human`).
/// v95 (E10 T10a2b, the adventure lane's, `cross-lane`; E10's increment 2's design note §25,
/// §33): the scenario's conditions (GAM-VIC-001), `GameObservation::conditions`
/// (`wire::game::Conditions`, `Victory`, `Goal`, `Loss`; public, a hero by its type, a goal's
/// monster by nothing); no event (the fold keeps the snapshot's).
/// v96 (E10 T10b1a, the adventure lane's, `cross-lane`; E10's increment 2's design note §31,
/// §33): the game's end by the scenario's conditions (GAM-VIC-015), `EndReason::Goal` (a goal's
/// kind, `wire::game::GoalKind`, and the player who met it), `EndReason::Lost` (a town's or a
/// hero's, `wire::game::LossKind`, and the player who lost it) and `EndReason::TimeOut`.
/// v97 (E09 T68b, the town lane's, `cross-lane`; E09's increment 7's design note §126, §133): the
/// Mystic Pond's week, `wire::game::TownBuildings::pond` (the resource and the amount drawn on a
/// week's first day, TWN-PND-001), folded from `TownChanged` as the rest of the buildings.
/// v98 (E10 T10b2, the adventure lane's, `cross-lane`; E10's increment 2's design note §30,
/// §33): the dismissal's refusal `ManageReject::Critical` (the hero the scenario's loss condition
/// names, GAM-LOS-002).
/// v99 (E09 T69b, the town lane's, `cross-lane`; E09's increment 7's design note §129, §133): the
/// Cover of Darkness, `AdventureEvent::TilesHidden` (how many tiles a team lost, to its players
/// alone, TWN-COV-001; folded as nothing: the tiles come with the reveal) and
/// `GameReveal::lost` (`wire::game::LostView`: the heroes, objects, empty boats, towns and map
/// garrisons a viewer saw and no longer sees, which the fold drops: a lost tile as one never
/// explored).
/// v100 (E10 T10c, the adventure lane's, `cross-lane`; E10's increment 2's design note §32, §33;
/// merged after v99, which it had taken):
/// a won game's score (GAM-SCO-001, -002), `wire::game::Score` (the base and the total),
/// `GameObservation::score` and `GameEvent::GameOver`'s `score` (the viewer's own, which the
/// session adds to its projection: `map::game::scored`), folded with the result.
/// v101 (E09 T70, the town lane's, `cross-lane`; E09's increment 7's design note §131, §134;
/// after E10 T10c's v100, #1366): the town's creature upgrade, `TownCommand::Upgrade` (a town,
/// the army by `TownArmy`, its slot and the target creature, checked against the town's) and its
/// refusal `TownReject::NoUpgrade`; no new event (the price is `ResourcePaid`, the stack
/// `StackChanged`).
/// v102 (E16 M7 T1, the review of v69 to v101): an answer that keeps its window open (a market's
/// trade, transfer, sale or purchase, an Altar's sacrifice, a Hill Fort's upgrade, a hire
/// dialog's or a University's purchase) counts against the turn's bound of map commands and is
/// refused `TurnLimit` past it, and a `GameTurn` past it leaves those out; leaving the window
/// never is.
/// v103 (E16 M7 T2, a hosted whole game's end): a whole game that is over is listed `Phase::Over`
/// (`MapGameInfo::phase`, as a battle's, until its seats and spectators left); a seat's `FetchReplay` is answered
/// `Replay` once its game is over and verified (the adventure replay as the CLI's file), else
/// `GameRejected` with the new `GameReject::NotOver` or `GameReject::Unverified`; a seat's
/// `Pause` after the end is refused `GameOver`; an ended game's timers stop (a player whose clock
/// ran told it stopped, after the end's events).
/// v104 (E24 M5 T11b, the map-client lane's, `cross-lane`; SRV-Q26 (c), MCL-Q53 (a)):
/// `AdventureEvent::HeroSighted` (a hero come into the viewer's sight: its id, type where the
/// game's store holds it, owner, tile and boat's type), told just before the step, jump or garrison exit that brings it there, so that the fold
/// adds the hero and its type (`SRV-STUB-3`'s gap).
/// v105 (E16 M7 T3, the leaving seat; SRV-Q39 (a)): a seat's `ClientMessage::Resign` hands its
/// player's colour to the computer (the system's `HandOver`, answered `GameAccepted` with it, then
/// `Goodbye { HandedOver }`); a seat away beyond the server's grace while another is held is
/// handed over too; a handed-over player's seat is refused `Refusal::HandedOver`, gets no
/// `GameTurn`, and its turns are ended by the server at once (its battle sides the computer's).
/// v106 (E16 M7 T4, E18's setup on the wire; ADR-0031 point 6): `Manifest`, `GameManifest`, the
/// lobby's `Offer` and `MapOffer` and a card's `CardContent` name the game options off their
/// defaults (`options`, in key order, as the replay header records them); their `packs` are the
/// load order the setup's ranking chose.
/// v107 (E16 M7 T5, the closure's review): `Refusal::HandedOver` only to a join that holds the
/// seat's claim (its token or account); another's is refused `BadToken` or `SeatTaken` as at any
/// seat, so a stranger learns no hand-over by probing the seats.
/// v108 (E24 M6 T1b1, the map-client lane's sub-lane map-client-sub1, `cross-lane`; after E16 M7
/// T5's v107, #1415): an own hero's facts, `HeroInfo::facts` (`wire::game::HeroFacts`: its morale
/// and luck effects with their sources as `MoraleLuck`, and per stack of its army
/// `wire::game::StackFacts`, its numbers, morale and luck with the hero; GAM-HER-004,
/// GAM-HER-005), for its owner only; derived by `observe` alone, a fold keeps them as they were
/// (`MCL-STUB-100`).
/// v109 (E24 M5 T11d, the map-client lane's, `cross-lane`; MCL-Q37 (a) for the guarded tiles):
/// `wire::game::Moves::guarded` names the reachable tiles a monster guards (ADV-MON-005) by their
/// nodes, read with `Moves::guarded_tiles`: the original's cursor shows the attack over them.
/// v110 (E10 T15c, the adventure lane's, `cross-lane`; E10's increment 3's design note §46,
/// §49): each player's handicap and drawn starting bonus, `wire::game::Player::handicap` and
/// `bonus` (`wire::game::Handicap`, `StartBonus`; GAM-HCP-001, GAM-BON-001 to -004), public, as
/// the original's in-play scenario information; set when the game is built, a fold keeps them.
/// v111 (F4, the adventure lane's, `cross-lane`; MCL-Q88): `wire::game::GameQuery::Route` answered
/// by `GameAnswer::Route` (`wire::game::Route`: each step's direction and day), a hero's route to a
/// tile past today's reach, the original's mouse search (`h3_game::legal_route`, ADV-MOV-012).
/// v112 (F5, the adventure lane's, `cross-lane`; MCL-Q87 (b), ADR-0017 point 13): the walk streamed
/// and stopped: `wire::game::AdventureCommand::Walk` (`MoveHero`'s first step at once, the rest a
/// walk in progress), `SystemCommand::Step` (the host's next step, GAM-SYS-004), `Answer::Stop`
/// (GAM-DEC-014, ADV-MOV-013), `Decision::Walk` and `GameEvent::WalkOpened` (the owner's alone),
/// and `AdventureEvent::HeroStepped`'s `points` (the hero's points left after the step, its
/// owner's alone; MCL-Q39 (a)). The walk's tick rate (the hero's walking speed) is the server's
/// streaming's, not a field yet.
/// v113 (E24 M8 T2b2, the map client lane's, `cross-lane`; ADR-0020 point 8 and ADR-0018 point 8
/// as amended): the map's pictures as discovered, `wire::game::Pictures` in `Adventure::pictures`
/// (all a viewer was told) and `AdventureReveal::pictures` (what it is told now): the shown tiles'
/// pictures (`TilePicture`, the file's tile record), the templates (`TemplatePicture`, numbered by
/// the viewer's count), the file's objects told (`ObjectPicture`: a typed one's by its type and
/// anchor, scenery's alone); a session gives them when its host gave it the map's
/// (`session::game::MapPictures`, `GameSession::pictured`).
/// v114 (E24 M6 T3a, the map-client sub-lane's, `cross-lane`; MCL-Q61, Q65, Q66): the heroes'
/// looks the map gives, `wire::game::GameObservation::hero_looks` (`HeroLooks`: the disposed
/// heroes' names and portraits by type, each placed hero's and prisoner's own by id; public, the
/// same in every observation, a fold keeps it; GAM-HER-006); an own hero's `HeroFacts::primary`
/// (with its artifacts'), `morale`, `luck` (its own, unclamped) and `mana_max` (GAM-HER-004); each
/// level-up offer's level, `LevelUp::levels` and `GameEvent::LevelUpOpened`'s `levels`
/// (HER-LVL-005).
/// v115 (E24 M8 T2b3b1, the map client lane's, `cross-lane`; MCL-Q99 (a)): the told objects'
/// pictures in the map's order among themselves, `wire::game::Pictures::objects` (was their
/// anchors' order), and a reveal's `Pictures::places`, where each object it tells goes among all
/// the viewer was told (relative only, never an object's index in the map); the viewer's template
/// numbers follow that order.
/// v116 (E09 T78, the town lane's, `cross-lane`; the town epic's design note §144, §154): Town
/// Portal cast (its arrival a teleporter's `HeroTeleported`, then the town's learning as
/// `HeroChanged`); `SpellReject::NoTown`, `Occupied`, `NotDestination` (`NoPoints` Town Portal's
/// points too); a cast's target from Advanced its town's entrance.
/// v117 (E09 T79a, the town lane's, `cross-lane`; the town epic's design note §145, §154): the
/// Castle Gate, `TownCommand::CastleGate` (the source town and the target town; the hero the
/// source's visitor, never named), its refusals `TownReject::NoGate` and `Target`; no new event
/// (the move a teleporter's `HeroTeleported`, the learning and the visit's gains as
/// `HeroChanged` and the visit's events).
/// v118 (E24 M8 T2c2a, the map client lane's, `cross-lane`; ADR-0018 point 11 as amended at E24 M8
/// T2): a host's own map uploaded to create a whole game of it, `ClientMessage::UploadMap` (its
/// rules for hosts' maps, its size, the creator's player) answered `ServerMessage::UploadReady`
/// (a piece's most bytes), then `ClientMessage::MapPiece` in order (base64, [`upload`]), the last
/// creating the game; the refusals `Refusal::NoSuchRules`, `MapTooLarge`, `MapUnreadable`,
/// `MapUnimportable`, `MapCannotStart`, `UploadOpen`, `TooManyUploads`, `NoUpload`, `BadPiece`,
/// `UploadExpired`.
/// v119 (E24 M8 T2c2b, the map client lane's, `cross-lane`): the server's rules for hosts' maps in
/// the lobby's `ServerMessage::Games` (`host_rules`, each a `wire::game::HostRules`: its id as
/// `UploadMap` names it, its packs, profile, options, core hash, difficulty, computer and clock).
/// v120 (E09 T80a, the town lane's, `cross-lane`; the town epic's design note §146, §153): the
/// adventure event `ObeliskVisited` (the hero, the Obelisk's type and anchor, whether the visit
/// marked it), told to the visitor's team; no view changes (the count comes with the puzzle's
/// view, E09 T81).
/// v121 (E24 M8 T2c3b, the map client lane's, `cross-lane`): a host's custom map fetched after its
/// game: `ClientMessage::FetchMap` (a whole game's seat, once the game is over, as `FetchReplay`;
/// rejected `GameReject::NotOver`, `Unverified` or the new `NoMapFile`) and
/// `ClientMessage::FetchArchivedMap` (an archived replay's id, as `FetchArchived`; refused
/// `Refusal::NoSuchReplay` or the new `NoMapFile`), both answered `ServerMessage::MapFile` (the
/// file as base64 text, [`upload`]); a shipped map's, an offer's or a battle's game has none.
/// v122 (E24 M7 T4d1, the map client's sub-lane `map-client-sub2`, `cross-lane`; MCL-Q305): a
/// town's buildings as its owner sees them (`wire::game::TownBuildings`) tell whether it has a
/// boat spot (`water`, TWN-SET-011): the hall names a never buildable Shipyard by it.
/// v123 (E24 M8 T3a, the map client lane's, `cross-lane`; SRV-STUB-5 lifted): the player's open
/// decision as it sees it, `ServerMessage::GameDecision`, after a command's other messages but the
/// battle's opening snapshot and the turns whenever it is not what the player was last told: the
/// views of an offer, a choice, a University, a hire, a market, an Altar and a Hill Fort reach a
/// seat (their events carry none).
/// v124 (E12 T9b, the adventure lane's, `cross-lane`; E12's increment 1's design note §12,
/// decision 37): the host's take-over (GAM-END-009), `SystemCommand::TakeOver` (a computer's
/// colour made human, the reverse of v94's hand-over: a loaded game's seat taken by a person), its
/// refusal `GameReject::Human` and `GameEvent::PlayerTakenOver` (public, folded into
/// `Player::human`). No session issues it yet: the server lane's to wire into a load.
/// v125 (E09 T81b1, T81b2, the town lane's, `cross-lane`; the town epic's design note §147, §153,
/// decision 305): the viewer's count of the Obelisks in `GameObservation::obelisks`
/// (`ObeliskCount`, v of n; a marking `ObeliskVisited` folded as one more) and the puzzle map,
/// `GameQuery::Puzzle` answered by `GameAnswer::Puzzle` (`Puzzle`: the count, the faction, the
/// uncovered pieces and the view's tiles by their place in it, covered, off the map or the
/// terrain; never the view's place on the map nor the Grail's tile); T81b2 (decision 306) the
/// puzzle's pictures, `Puzzle::pictures` (`PuzzlePictures`: the tiles in sight's terrain and the
/// decoration standing there, by their place in the view).
/// v126 (E24 M8 T3b, the map client lane's, `cross-lane`; MCL-Q62 (a), MCL-Q84 (a), `MCL-STUB-28`
/// lifted): the map's own texts with the event or question that shows them, never before
/// (`session::game::texts`, the host's `MapPictures::texts`): Pandora's Box's (`OfferKind::OpenBox`),
/// a guarded object's message (`OfferKind::Fight`), a sign's or a bottle's
/// (`AdventureEvent::MessageRead`), an event's (`AdventureEvent::EventFired`), a timed event's and
/// a town's event's (`GameEvent::TimedEventFired`, `TownEventFired`); a guarded artifact's or
/// scroll's question's guards' first stack (`OfferKind::Fight`'s `guards`, `wire::game::GuardsSeen`)
/// when it has no text. `AdventureEvent` is no longer `Copy`.
/// v127 (E24 M8 T3c, the map client lane's, `cross-lane`; `MCL-STUB-100` lifted): the player's own
/// heroes' facts that changed, `ServerMessage::GameFacts` (`wire::game::FactsTold`: a hero with its
/// facts now, or none once the player has it no more), right after its `GameDecision`'s place
/// whenever a hero's facts as the engine projects them (`h3_game::own_facts`) are not what the
/// player was last told: a fold keeps `HeroInfo::facts` current.
/// v128 (E09 T82a, the town lane's, `cross-lane`; E24 M8 T3b and T3c took v126 and v127; the
/// town epic's design note §149, §153): the dig (TWN-DIG-001), `AdventureCommand::Dig` and its
/// four refusals (`NotFullDay`, `BackpackFull`, `Water`, `NotDiggable`), and `AdventureEvent::Dug`
/// (the Hole's type and tile, folded as an object drawn there and the tile's hole; whether the
/// Grail was found to the hero's team alone, never where it lies).
/// v129 (E24 M8 T3d, the map client lane's, `cross-lane`; `SRV-STUB-9` lifted; E09 T82a took
/// v128): the player's own heroes' armies that changed, `ServerMessage::GameArmies`
/// (`wire::game::ArmyTold`: a hero with its army by slot), right after its `GameFacts`' place whenever a hero's army is not what it was
/// when the player was last told (`h3_game::FactsInputs::armies`): a battle's survivors and the
/// creatures `CreaturesJoined` and `CreaturesRaised` join at no named slot reach a fold.
/// v130 (E24 M8 T3e1, the map client lane's, `cross-lane`; `SRV-STUB-7` and `-8` lifted, `-6` for
/// an own hero): the player's own heroes' details that changed, `ServerMessage::GameDetails`
/// (`wire::game::DetailsTold`: a hero with its details whole), right after its `GameArmies`' place
/// whenever a hero's details are not what they were when the player was last told
/// (`h3_game::FactsInputs::details`): the spell points a new day restores, where an added artifact
/// lands and the levels a level-up's answer last offered Wisdom and a school at reach a fold.
/// v131 (E09 T83a, the town lane's, `cross-lane`; E24 M8 T3d and T3e1 took v129 and v130; the town epic's design
/// note §150): the Grail's building built from the town's hero's Grail (TWN-GRB-001), its refusal
/// `TownReject::NoGrail` in the place of `Grail` (the hall never built it).
/// v132 (E24 M8 T4b, the map client lane's, `cross-lane`; E09 T83a took v131): the creator names
/// the colours the server's computer plays, `CreateMapGame`'s and `UploadMap`'s `computers` (players
/// by index), each built as a computer's (`PlayerSetup::human` false, as the original's scenario
/// screen sets a colour to the computer) and played by the server's computer player as a
/// handed-over colour's: no seat of anyone's (a join `HandedOver`), not listed open, the game
/// starting when the humans' seats are held; `Refusal::BadComputers` for a player the map does not
/// have, the creator's own, or one twice.
/// v133 (E24 M6 T4b3a, the map client lane's sub-lane 1, `cross-lane`; GAM-TEM-003): the
/// visitor's owner sees its open meeting's ally's hero's facts as the ally has them
/// (`h3_game::hero_facts_of`: the exchange screen's other hero's primary skills, morale, luck and
/// most spell points): in the observation's `HeroInfo::facts` and, after the opening and whenever
/// they change, in a `GameFacts` after its own heroes'; the meeting's close ends them in a fold, as
/// its details.
/// v134 (E12 T15a, the adventure lane, `cross-lane`): a quest's question and its two events,
/// `OfferKind::Quest` (a Seer's Hut's reward record, `wire::game::Reward`, and a resources
/// mission's price), `AdventureEvent::QuestShown` (`wire::game::QuestText`) and `QuestCompleted`,
/// the hero's owner's alone; their texts are the client's.
/// v135 (E24 M6 T5b, the map client lane's sub-lane 1, `cross-lane`; GAM-SPL-002, the user's
/// choice of a query over a hero fact): a hero's spell book, `GameQuery::Book` answered by
/// `GameAnswer::Book` (`BookSpell`: each spell in the book of the player's hero on the map or in a
/// garrison of its towns, combat and adventure alike, with its mastery and cost on the ground under
/// the hero, `h3_game::GameState::book_spells`), at any time; none for another's hero.
/// v136 (E12 T17, the adventure lane, `cross-lane`; E24 M6 T5b took v135): the viewer's quest log
/// (ADV-QST-011), `GameObservation::quests` (`wire::game::QuestLogEntry`), told after a command by
/// `ServerMessage::GameQuests` whenever it is not what the player was last told (another player's
/// completion removes a quest from it with no event); its own, never another player's.
/// v137 (E09 T88, the town lane, `cross-lane`; TWN-NAM-001, MCL-Q67 (a)): a town's name drawn at
/// the new game, `wire::game::Town::name` always its text (the map's, else the listed one, empty
/// only with a part without lists of names) and `Town::listed` the listed name's place
/// (`wire::game::ListedName`: its record's faction and its index).
/// v138 (E24 M6 T5c1, the map client lane's sub-lane 1, `cross-lane`; GAM-SPL-002, the user's
/// choice of the engine's damage over the client's): `BookSpell::damage`, a damage spell's damage
/// as the book's description names it (`h3_game::BookSpell::damage`: the hero's power held to
/// 1-99 × the power factor + the effect at the mastery, after its Sorcery and Orbs, no target).
/// v139 (E09 T90a, the town lane, `cross-lane`; TWN-VEW-008, decision 327 (a), MCL-Q300, MCL-Q303):
/// a town screen's facts, `GameQuery::TownScreen` answered by `GameAnswer::TownScreen`
/// (`wire::game::TownScreen`: the ship drawn while the Shipyard stands and the town's spot is
/// taken, each index's growth a week, the owner's Statue share, the town's heroes' Legion by level
/// and the owner's dwellings by index; `h3_game::town_screen`), for the town's owner and an ally's
/// visiting player alone, at any time; never kept or told; and (E09 T90b, decision 328,
/// MCL-Q304) `TownCommand::Switch` (TWN-GLD-005: a town screen's switch, the town's heroes
/// learning its guild's spells where a visitor stands, no visit), no new refusal or event.
/// v140 (E24 M8 T5b2c4a, the map client lane, `cross-lane`; MCL-Q102 (a)): the chat, a seat's
/// `ClientMessage::Say` (to everyone, or a whisper to one player) sent on to the connections
/// holding the other seats as `ServerMessage::Said` (its player the seat's, unnumbered and
/// unrecorded, never journaled), `Refusal::BadLine` for a text that is no line
/// (`wire::is_line`: 1 to 126 characters, no control character) or a `to` that is not another
/// player of the game.
/// v141 (E09 T91e, the town lane, `cross-lane`; the town epic's design note §169, E18's town tree,
/// ADR-0031 point 7): a town's creatures by its town part's lines and steps, the lists of the
/// part's length: `wire::game::TownBuildings::available` a list of the part's creature indexes
/// (`line − 1 + lines × step`; SoD's fourteen), `wire::game::Week::Of::creatures` the line's steps
/// to its last one, at least two (SoD's two); `HireSeen::Town`'s index read by the part. A SoD
/// game's JSON unchanged; the town screen's lists (v139) were lists already.
/// v142 (E12 T28b, the adventure lane, `cross-lane`; ADV-INF-004, E12's increment 3 design note
/// §42): `wire::game::DaySpells::visions` and `disguise`, the levels a hero's Visions and Disguise
/// casts set for the day, in the own hero view and its `DaySpellsChanged`, its owner's alone.
/// v143 (E09 T92a, the town lane, `cross-lane`; MCL-Q311 (a)): `ServerMessage::GameStartEvents`,
/// the game's start's events whole: the first group's day-1 turn start inside the build
/// (`h3_game::GameState::start_events`), each viewer as it may see it, as a later turn start's
/// `GameEvents` tells it (the treasury's changes, `TimedEventFired` and `TownEventFired` with their
/// texts, each town event's `TownBuilt` with its views and visits, the creatures' views), after the
/// `GameSnapshot`, before the turns; told, not folded (the snapshot shows what they made). Until
/// v142 a `GameEvents` there with each town event's `TownEventFired` alone, no timed event. Also
/// (E09 T92b, MCL-Q309 (b) narrowed) `wire::game::GuildHero::hero`, the Thieves' Guild's best
/// hero's id where the game's looks give it one of its own, else none.
/// v144 (E12 T31, the adventure lane, `cross-lane`; ADV-INF-006, E12's increment 3 design note
/// §44): `wire::game::GameQuery::Monster` answered by `GameAnswer::Monster`
/// (`wire::game::MonsterGlance`, `GlanceAnswer`): what Visions shows of a wandering monster by
/// the player's hero (`h3_game::monster_glance`), its count and its answer to the hero, at any
/// time; none, every failure alike, outside the hero's reach.
/// v145 (E24 M6 T5f2, the map client lane's sub-lane 1, `cross-lane`; GAM-SPL-001, the user's
/// choice of a query; E09 T92a and E12 T31 took v143 and
/// v144): a cast's targets, `GameQuery::CastTargets` answered by
/// `GameAnswer::CastTargets` (each target a `GameCommand::Cast` of the player's hero takes now,
/// `h3_game::legal_cast_targets`, and the cast's first refusal but its target's own,
/// `h3_game::cast_target_refusal`: the boxes the original shows before its target dialog or its
/// town list opens), asked as the map's spell book closes on Scuttle Boat, Dimension Door or Town
/// Portal from Advanced; never kept or told.
/// v146 (E12 T32, the adventure lane, `cross-lane`; ADV-INF-007, GAM-TEM-004 amended, E12's
/// increment 3 design note §45, decision 65): the hero quick view, `wire::game::HeroQuickView`
/// in `HeroInfo::quick` (another player's hero as the viewer's level shows it: its stacks packed
/// with their words, at level 2 their counts and `wire::game::QuickFacts`, the hero's primary
/// skills, spell points, morale and luck; for the owner's team its army by slot; level 0, nothing,
/// on a tile the viewer has not explored), replacing
/// `HeroInfo::army`; kept current by `GameEvent::HeroGlanced` and its `HeroStackGlanced` stacks,
/// told after a command's other events to each viewer whose view changed or who newly sees the
/// hero, replacing `GameEvent::HeroStackSeen`. A meeting's ally's hero's army (GAM-TEM-003) is
/// the quick view's.
/// v147 (E12 T34b, the adventure lane, `cross-lane`; ADV-INF-010, ADV-INF-011, E12's increment 3
/// design note §48, decisions 73 to 76): View Earth and View Air cast, `AdventureEvent::WorldViewed`
/// (the spell, `wire::game::WorldSpell`, its mastery and the view, `wire::game::WorldView`: the
/// symbols of the tiles the viewer's team has not explored, at Expert View Earth their ground
/// packed over the map's tiles and the flat objects, with the map's pictures of that ground,
/// `wire::game::WorldPictures`, when the host gave them), the caster's owner's alone after the
/// cast's `SpellCast`. The engine's event holds no view: the session builds it from the game
/// after the command. Kept by nobody (a fold changes nothing).
/// v148 (E24 M8 T6c, the map client lane, `cross-lane`; GAM-BAT-017, design-m8 §8.39; E12 T31, E24 M6 T5f2,
/// E12 T32 and E12 T34b took v144 to v147): a player's
/// Quick Combat setting, `wire::game::GameCommand::QuickCombat` (its own, at any time while the
/// game runs, never listed among the legal commands), its `GameEvent::QuickCombatSet` (its
/// player's alone) and `GameObservation::quick_combat` (the viewer's own);
/// `GameEvent::BattleStarted::hidden` (a battle no human watches: none or every human side's
/// player with Quick Combat on; false where a record before v148 has none). Auto Combat over the
/// wire (MCL-Q98 (b) refined): `ClientMessage::GameAuto` (the seat's battle turn decided by the
/// server's computer as of a human's side, one action at a time, played as the seat's numbered
/// command), `ClientMessage::GameAutoAnswer` (the open question's answer) and
/// `ServerMessage::GameAsked` (`wire::game::GameQuestion`: Auto Combat's question or the offer
/// with its price, numbered; in reply to a request, or of the server's own in a hidden battle,
/// whose human sides the server plays as the players' commands); the session's rejections
/// `GameReject::QuestionOpen` and `NoQuestion`, `NotHost` also for a host without a computer
/// (`session::game`'s `auto`). A seat's Quick Combat settings are bounded per day as its map
/// commands per turn (`TurnLimit`).
/// v149 (E24 M6 T6c1a, the map client lane's sub-lane 1, `cross-lane`; GAM-RUM-001 to -005,
/// MCL-Q222, MCL-Q223; design note `E24-design-m6.md` §6.33): the tavern's rumour,
/// `wire::game::GameQuery::Rumour` answered by `GameAnswer::Rumour` (`wire::game::Rumour`: a text
/// rumour's row, a map's rumour's index, a statistic's single leader, the buried Grail's region and
/// level or its tile's terrain; never text, never the tile), the game's one rumour told to a
/// human player while its tavern may open (the Thieves' Guild's gate); never kept or told.
/// v150 (E24 M8 T7b1, the map client lane, `cross-lane` server; design-m8 §8.42, MCL-Q113 (a),
/// MCL-Q114 (a)): a game in setup, the original's network scenario screen held by the server
/// ([`setup`], `wire::setup`): `ClientMessage::OpenSetup` (answered `ServerMessage::SetupOpened`)
/// and `JoinSetup`, the host's `SetupMaps` (its list of `wire::setup::MapSummary` in pieces that
/// fit the frame bound), `SetupSelect` and `SetupHeroes` (the selected map's
/// `wire::setup::SetupHeroes`, the rest after the selection's frame), `SetupColour`,
/// `SetupOptions` and `SetupPanel`, everyone's `SetupSet` on its own record (the host's on a
/// colour no slot holds and on the handicaps), `Say` and `Leave`; every change told whole as
/// `ServerMessage::SetupState` (`wire::setup::SetupView` with its `SetupCause`), the list as
/// `SetupList`; listed in `Games::setups` (`wire::setup::SetupInfo`); the refusals
/// `NotSetupHost`, `BadChoice`, `SetupFull` and `NotYourRecord`.
/// v151 (E24 M8 T7b2b, the map client lane, `cross-lane` server; design-m8 §8.44): a game in
/// setup begun: `ClientMessage::SetupBegin` (the host's; answered `UploadReady`, its map's file in
/// `MapPiece`s), `wire::setup::SetupView::beginning` and `SetupCause::Beginning`, the setup then a
/// whole game under the same id with each coloured slot seated (`GameJoined`, `GameSnapshot`); the
/// refusals `SetupBeginning`, `NoSelection`, `NoColour`, `TooFewPlayers` and `OtherMap`;
/// `GoodbyeReason::NoColour` (a slot without a colour at Begin).
/// v152 (E24 M8 T9, the map client lane, `cross-lane` server; design-m8 §8.51): the setup phase as
/// its review and its screens asked: a slot's own record (`wire::setup::SetupSlot::record`) apart
/// from the computers' by colour (`SetupView::computers`, in place of `records`); the selected
/// map's heroes out of the state, `ServerMessage::SetupHeroes`; `ClientMessage::SetupColours` (all
/// eight slots', in place of `SetupColour`) and `SetupLook` (`SetupView::look`); `last` in
/// `SetupMaps` and `SetupList`; `SetupSelect` of no entry; the colours given by the server at a
/// selection and a join, a selection keeping the bonuses and handicaps; a request that changes
/// nothing answered to its sender alone; `Begin`'s refusals before its upload's; the lobby's row of
/// a game begun from a setup (`wire::game::MapGameInfo::setup`, `wire::setup::BegunSetup`); a
/// `JoinSetup` a game already begun takes refused (`NoSuchGame`); the refusal `TooManyLines` (a
/// connection's chat past the server's bound). In play, a turn run out tells no `GameTurn` for a
/// level-up after its battle (the server answers it).
/// v153 (E12 T39, the adventure lane's, `cross-lane`; ADV-MOV-016, ADV-Q78, E12 decision 83): a
/// flying hero's walk with its stop in one command, `wire::game::AdventureCommand::FlyTo` (what
/// `Walk`, the host's steps up to `stop` and `Answer::Stop` leave, refused as that `Walk`; never
/// listed), refused `AdventureReject::NotFlying` for a hero that does not fly.
/// v154 (E12 T40, the adventure lane, `cross-lane`; GAM-HER-007, E12's increment 4 design note
/// §61): a hero's patrol from the map, `wire::game::OwnMapHero::patrol` (`wire::game::Patrol`: its
/// centre and radius; its owner's alone, an ally sees none), told of a hero that joins its owner
/// in the game (a hire, a freed prisoner) as the last `HiredPartSeen`, `HiredPart::Patrol`, only
/// when it has one.
/// v155 (E12 T44, the adventure lane's, `cross-lane`; E12 decision 88): a map garrison's exchange
/// without the garrison's object index, which told how many objects the map holds before it:
/// `wire::game::Decision::Exchange` and the event `ExchangeOpened` name the garrison by type and
/// anchor alone, and the army slots of the commands and of `StackChanged` name it as the actor's
/// open exchange's (`wire::game::ArmyRef::MapGarrison {}`).
/// v156 (E12 T46, the adventure lane's, `cross-lane`; GAM-MAN-004): a specialist's upgrade away
/// from a town, `wire::game::Manage::Upgrade` (the hero, the slot of its army, the creature the
/// stack becomes) with its refusal `ManageReject::NoUpgrade`; its events are the town upgrade's.
/// v157 (E24 M8 T8b, the map client lane, `cross-lane` server; design-m8 §8.50, MCL-Q150 (a)): what
/// a running game's other seats are told of a seat, all unnumbered and unrecorded as `Said`:
/// `ServerMessage::SeatAway` (it lost its connection, the grace left before the server's computer
/// takes its player over) and `SeatBack` (it is held again), a joiner told those away; and
/// `ServerMessage::GameHost`, the player the host's role passed on to when the host's own was
/// handed over or defeated.
/// v158 (E24 M7 R6, the map client lane's sub-lane 2, `cross-lane`; TWN-UPG-001, TWN-VEW-008,
/// TWN-EVT-004): `wire::game::TownScreen::upgrades`, the upgrades of the bars' stacks the asking
/// player may give (`wire::game::UpgradeOffer`: exactly those `TownCommand::Upgrade` takes in its
/// turn, each with its price and whether its treasury holds it; `h3_game::UpgradeOffer`);
/// `GameEvent::TownCreaturesAdded`, the creatures a town event added, one per line, before its
/// town's view, the owner's alone; and last in `ServerMessage::GameStartEvents` the movement and
/// marks day 1's events' visits gave a viewer's own heroes (`AdventureEvent::MovementChanged`,
/// `TimedMarkChanged`: the Stables'), as after a command.
/// v159 (E24 M7, MCL-Q315 (a), the map client lane's sub-lane 2, `cross-lane`; TWN-VEW-008,
/// TWN-MKT-004): `wire::game::TownScreen::merchants`, a town's Artifact Merchants as the asking
/// player's market window there shows them (`wire::game::Merchants`: the window's hero, the stock
/// with its prices and what the hero sells there), told on any turn where its
/// `TownCommand::Market` would show them in its own.
/// v160 (E24 M8, the map client lane, `cross-lane` server; design-m8 §8.55): a battle between two
/// players' sides without a limit, the default: `wire::game::OfferClock::battle_ms` is none then
/// (its `increment_ms` 0), and `GameClock::battle` tells no chess clocks in such a battle, whose
/// attacker's turn timer is stopped as in a limited one.
/// v161 (E24 M6 T9, the map client lane's sub-lane 1, `cross-lane` adventure and server;
/// ADV-MKT-004): `GameEvent::ResourceSent`, who sent a player a resource by a market's transfer
/// and how much, to the receiver alone, after the gain it made. GAM-TEM-005: a meeting of two
/// humans' heroes in a game of connections, told to both: `wire::game::GameObservation::trade`
/// (`wire::game::Trade`), `GameEvent::TradeOpened`, `TradePassed` and `TradeClosed`, the visitor
/// shown whole to the visited hero's owner (`MeetingPartSeen`, its facts in `GameFacts`), each
/// change of either hero told to both; `wire::game::Manage::Pass`, and the visited hero's owner's
/// `Manage::Army` (its met hero's stacks moved or split), `Artifact`, `Assemble` and `Disassemble`
/// outside its turn while it acts; refused
/// `ManageReject::NoTrade` and `NotActing`. GAM-HER-004: `wire::game::GameQuery::Held` answered by
/// `GameAnswer::Held` (`wire::game::Held`), what the hero screens show while the player holds an
/// artifact.
///
/// v162 (E24 M6 T9, the map client lane's sub-lane 1, `cross-lane` adventure and server;
/// HER-ART-005): `wire::game::Held::lifts` (`wire::game::HeldLift`), the positions of the player's
/// own other hero that take the held artifact once what they hold, which cannot go back to its
/// place, has gone to a backpack's end: that backpack and its index, of the player's own heroes
/// alone.
///
/// v163 (E24 M8 T10, the map client lane, `cross-lane` server; design-m8 §8.56): a turn's time starts
/// as its player's screen begins the turn (MCL-Q168 (b)): `ClientMessage::TurnBegun` by its day,
/// waited for 15 s at most (`wire::game::GameClock::begins`); a battle turn's targets whole in one
/// query (MCL-Q171 (b): `wire::game::GameQuery::BattleTargets`, `GameAnswer::BattleTargets`,
/// `wire::game::SpellTargets`); a defender whose seat is handed over in its battle retreats
/// (MCL-Q152, GAM-END-010: the battle's end told as any retreat's after `PlayerHandedOver`); a
/// map's colour no human may play has no seat, whatever the creator names (MCL-Q100), and naming
/// one only a human may play the computer's is refused (`Refusal::NoSuchSeat`).
///
/// Also v163 (the same task, `cross-lane` adventure and server; design-m8 §8.59): a
/// hero's facing (ADV-MOV-017, MCL-Q58 (a)), told to every viewer that sees the hero:
/// `wire::game::MapHero::facing`, `AdventureEvent::HeroSighted`'s `facing`, and
/// `AdventureEvent::HeroTurned`, a turn toward what the hero visits from beside; a hero out of its
/// garrison comes into an ally's sight as into any other viewer's (`HeroSighted` before the
/// `GarrisonLeft` that names it).
///
/// v164 (E31 T7f4, the ai lane, `cross-lane` town and server; TWN-TAV-009, MCL-Q310):
/// `wire::game::GuildPlayer::kind` (`wire::game::PlayerKind`), each shown player's kind in the
/// Thieves' Guild from level 3: a computer's Warrior, Builder or Explorer, a human's Human; none
/// below.
///
/// v165 (E24 M7 T9, the map client lane's sub-lane 2, `cross-lane`; TWN-VEW-009, GAM-SPL-002):
/// `wire::game::TownScreen::allies`, an ally's heroes at the town as the original's town screen
/// shows them (`wire::game::AllyHero`), told to whoever may open it, at the ask alone, each with its
/// army: a visitor with its stacks' numbers and the guild's offer of a book, an ally's garrison hero
/// with what its hero screen shows (`wire::game::AllySeen`), for whom `GameQuery::Book` answers.
///
/// v166 (E24 M6 T9, the map client lane's sub-lane 1, `cross-lane` adventure and server;
/// ADV-MOV-018): `wire::game::OwnMapHero::can_move` and `AdventureEvent::MovementChanged`'s, whether
/// an own hero can still move today (its points left against the cheapest straight step from its
/// own tile, whatever stands around it), the event told too when it alone changed; the hero's
/// owner's alone, as its points. TWN-SET-001: `wire::game::Player::faction`, the viewer's own
/// player's faction as the build resolved it, told to that player alone (a disguised hero's quick
/// view at Expert). GAM-HER-005: `wire::game::HeroFacts::alliance`, whether a hero of its owner
/// wears the Angelic Alliance, told with the facts whose stacks' morale it is in: the hero's
/// owner, and the open meeting's player for its ally's hero (GAM-TEM-003), so v165's
/// `AllySeen::Held` no longer tells it beside its facts. GAM-TEM-005: the
/// artifact on the cursor of a trade's acting player, `wire::ClientMessage::TradeHeld` (its place on
/// that player's hero, or none) and `wire::ServerMessage::TradeHeld` (`wire::game::TradeHeld`: the
/// hero without it), to the trade's other player alone; no number, no record, no entry, nothing of
/// the game's.
///
/// Also v166 (the same task, `cross-lane` adventure and server; design-m6 §6.64, §6.67):
/// `wire::game::WorldMark`, the tiles and owners a world view's minimap colours (ADV-INF-010,
/// -011); a map's own rumour with its text (`wire::game::Rumour::Map`, GAM-RUM-005);
/// `GameEvent::MeetingTaught`, what the visitor taught an ally's hero, to the visitor's owner alone
/// (HER-SPL-007); `wire::game::GameQuery::Book`'s `moved` (`wire::game::MovedArtifact`), the
/// hero's book as if its artifacts were where a window holds them (GAM-SPL-002).
///
/// v167 (E24 M6 T9, the same sub-lane, `cross-lane` adventure and server; design-m6 §6.68, §6.69):
/// a held artifact's steps in one command, all of it or none (HER-ART-009, MCL-Q264):
/// `wire::game::Manage::Held` with `wire::game::HeldStep`, its refusals `ManageReject::InHand` and
/// `TooManySteps`; `wire::game::GameQuery::Held`'s `steps`, what the answer shows after them, so its
/// `details` are the changed heroes' (`wire::game::HeldDetails`) and a `HeldLift`'s `to` is none
/// where neither backpack has room. GAM-BON-004: `wire::game::GameObservation::bonus_artifact`, the
/// treasure of the viewer's own starting bonus, to its owner alone.
///
/// v168 (E24 M8, the second look, the map client lane, `cross-lane` server; design-m8 §8.63): a
/// network game saved and loaded, its save the server's, its key its player's
/// ([`wire::save`]): `ClientMessage::SaveGame` and `DropSave`, `ServerMessage::GameSaved` (the
/// seat's own save alone, its automatic one unasked) and `SaveDropped`; a game in setup's load mode:
/// `OpenSetup`'s `load`, `wire::setup::SetupView::load`, a list's entry's saved game
/// (`wire::setup::MapSummary::save`, `wire::save::SavedGame`), `SetupSelectSave` and
/// `SetupLoad`, `ServerMessage::SetupEntry`; `GameJoined`'s `names` and `saves`,
/// `wire::game::HostRules::saves` and `MapOffer::saves`; the refusals `SavesOff`, `TooManySaves`,
/// `SaveFailed`, `NoSuchSave`, `SaveUnreadable` and `GameStopped`, and
/// `GameReject::SaveKept` (the replay of a game that may go on from a save). A whole game pauses no
/// more: `ClientMessage::Pause` is a battle's alone, `ServerMessage::GamePauseAsked` and
/// `GameReject::AlreadyAsked` an older record's; one nobody is in stops, its spectators told
/// `GoodbyeReason::Abandoned`.
///
/// v169 (the town lane, `cross-lane` server; MCL-Q38 (a), TWN-LST-001):
/// `wire::game::GameObservation::town_list`, the viewer's own list of towns in the original's
/// order, which the fold keeps as it keeps `hero_list`.
///
/// v170 (E24 M8, the map client lane, `cross-lane` server; design-m8 §8.68; the user, 2026-12-29):
/// every timer waits for its player's screen, 15 s at most: `ClientMessage::ScreenBegun`
/// (`wire::game::BegunScreen`: a battle between players, a trade another player began, a
/// level-up), `wire::game::Duel::begins`; `TurnBegun` said again after a battle between players.
///
/// v171 (E24's last task, the map client lane's sub-lane 1, `cross-lane` adventure, town and server;
/// design-last), its packages' additions together:
/// - L5 (§9.50): what the engine tells of an ally's garrison hero at a visit of its town has its
///   owner's quest log (`wire::game::AllySeen::Held`'s `quests`; TWN-VEW-009, ADV-QST-011, MCL-Q331
///   (b)). A normal week's and month's name, drawn by the engine (GAM-CAL-005): `WeekStarted`'s and
///   `MonthStarted`'s `name`, `wire::game::GameObservation::week_name` and `month_name`. A
///   once-per-hero gift's refusals (ADV-TCH-001): `NothingGained` told there too,
///   `wire::game::NothingWhy::Refused`. What a visit teaches its visitor's owner, told after the
///   command (`SRV-STUB-4` lifted): `AdventureEvent::ObjectKnown` to it too, `KnownPart::Offered`,
///   `AdventureEvent::HeroMarked`.
///   What a flagged object's new owner's team sees (`SRV-STUB-10` lifted):
///   `AdventureEvent::ObjectOwned`. The monsters that ask gold to join, exactly
///   (`OfferKind::JoinForGold`'s `asking`); an artifact on the map (`wire::game::Object::artifact`);
///   the defended towns and garrisons of the cursor (`wire::game::Moves::defended`, TWN-VEW-010);
///   `GameQuery::Biography`, the map's biography of a hero (GAM-HER-008).
/// - L9 (§9.92): a quest log's entry tells which of its texts' variants the quest speaks with, a
///   Seer's Hut's seer and the hero its mission names where the map gives that hero a look of its own
///   (`wire::game::QuestLogEntry`'s `variant`, `seer` and `hero`; ADV-QST-011, ADV-QST-014,
///   MCL-Q564).
/// - L10 (§9.101): the player's day's income (GAM-RES-003), the Kingdom Overview's:
///   `wire::game::GameQuery::Income` answered by `GameAnswer::Income` (amounts by resource).
///   TWN-VEW-009: `AllySeen::Visitor`'s `screen` (`wire::game::AllyScreen`), what an ally's hero
///   visiting the player's own town shows on its hero screen, which that window opens from its
///   portrait; `GameQuery::Book` answers for it. GAM-MAN-003: `Manage::Dismiss` takes a garrison hero
///   (`HeroRemoved` to its owner alone, its town's emptied bar to that view's players by
///   `TownChanged`), so `ManageReject::NotOnMap` is given no more.
/// - L8 (§9.82): a puzzle's pictures (`wire::game::PuzzlePictures`) of every tile an uncovered piece
///   lays open in part or whole, no longer those alone whose centre shows, and `edges`, the map's
///   edge's picture on each such tile off the map (`PuzzleEdge`); never the view's place on the map
///   nor the Grail's tile, as before.
/// - L3 (§9.32; ADV-INF-009): what a right press on a tile tells beside the view, the original's
///   popup of a tile: `wire::game::GameQuery::Tile` answered by `GameAnswer::Tile`
///   (`wire::game::TileGlance`, `GuardKind`): whether the ground can be dug, the kinds of the guards
///   the viewer's hint shows, each with the word of its count, and the seer of a Seer's Hut its own
///   hero visited.
/// - L7 (§9.71; `cross-lane` adventure and server; MCL-Q87 (b), MCL-Q39 (a), GAM-DEC-014,
///   GAM-SYS-004): a server steps a seat's walk in progress on its clock (`session::game::walking`):
///   `wire::game::AdventureCommand::Walk`'s `step_ms`, how long the seat's client shows a step, none in
///   an echo; a host's `SystemCommand::Step` is told to who sees something of it alone (no empty
///   `GameEvents` to the others). A visit from beside and a last step not paid are steps of their own;
///   a turn whose time runs out in a walk walks it out.
///
/// v172 (E24 M8, the third look, the map client lane, `cross-lane` server; design-m8 §8.70; the user,
/// 2026-12-29): `ServerMessage::GameSavedBy`, a named save told every seat, nothing of the save;
/// `wire::game::GameQuery::Ways`, a hero's routes to every tile in one answer (`wire::game::Ways`:
/// for each what `GameQuery::Route` answers).
///
/// v173 (E24's last task, its second half, the map client lane's sub-lane 1, `cross-lane` adventure and
/// server; design-last), its packages' additions together:
/// - L4 (§9.41): a visit that goes on after its guard's visit or its battle is told so
///   (`wire::game::GameEvent::VisitResumed`; GAM-DEC-007), and a monster's treasure whose artifact
///   finds no room (`NothingGained` with `NothingWhy::Full`; ADV-MON-011).
/// - L5b (§9.116, §9.117): a computer ally asks a human player for a resource (ADV-MKT-009,
///   `MCL-STUB-152` lifted): `GameEvent::ResourceAsked`, told to it alone after the gift beside it;
///   `wire::game::MarketAnswer::Ask`, a computer's alone. An artifact the map places is named as a
///   random one's draw is (`wire::game::Object::artifact`, ADV-PIK-007), and a Cartographer bought
///   already tells its visitor so (`NothingGained`, ADV-VIS-001).
/// - L6 (§9.61): `AdventureEvent::HeroStepped` tells both its tiles to every viewer told the step, and
///   by `unseen` (`wire::game::StepEnd`) the one where it does not see the hero (ADV-FOG-004,
///   ADR-0016 point 6, MCL-Q44 (a)); a jump's ends as before.
/// - L8b (§9.87): what the original's scenario information shows every player in play:
///   `wire::game::GameQuery::Scenario` answered by `GameAnswer::Scenario` (`Scenario`: the map's
///   header, each player's faction and first hero as the game was begun, what the conditions' texts
///   name; GAM-SCN-001); no view tells it otherwise, as before.
/// - L9b (§9.96, §9.98): a quest object's visit in play: the map's own quest texts told with what
///   shows them (MCL-Q62 (a)): `AdventureEvent::QuestShown`'s `text`, the proposal or the progress,
///   and `OfferKind::Quest`'s, the completion, with the experience its reward gives that hero
///   (`experience`); what of the mission's list the hero does not bring
///   (`wire::game::QuestText::Progress`'s `missing`), which of the engine's own rules refuses one whose
///   mission the hero brings (`QuestText::Refused`'s `why`, `wire::game::QuestRefusal`; MCL-Q567 (b)),
///   an expired guard's variant (`Expired`'s); a visited Seer's Hut's seer in the view's `known` (`wire::game::Known::Seer`, `KnownPart::Seer`;
///   ADV-QST-014, ADV-VIS-006).
pub const PROTOCOL_VERSION: u32 = 173;

/// The version of the record's format (`wire::RecordHeader`, the `Record` message): bumped when
/// its layout changes, with its reader ([`record`], every client's: E24 M5 T2c) in the same
/// change. v3 (CLT-Q20, CLT-STUB-3): a seat's record holds the start's `Events` before
/// its first command's, and the last `Snapshot` before `GameEnded`; an `Events` message is no
/// longer always a command's. v4 (E16 M5 T5b): a whole game's record, its header
/// `wire::game::GameRecordHeader` (the game's manifest and the player), every further line one
/// numbered message the player was sent (`session::game`); a battle's record is unchanged. v5
/// (E16 M5 T11, as v3 for a battle): a whole game's record may hold the start's `GameEvents` (its
/// player's town events that fired inside the build) before its first command's; a `GameEvents`
/// message is no longer always a command's.
pub const RECORD_FORMAT_VERSION: u32 = 5;

#[cfg(test)]
mod tests;
