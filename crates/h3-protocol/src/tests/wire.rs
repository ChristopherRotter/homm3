//! The wire's format: every message round-trips in JSON and in a format that is not
//! self-describing (`postcard`), the JSON forms are serde's default enum form, 64-bit values are
//! strings, and unknown fields are refused.

use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;

use h3_battle::BattleSide;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::battle;
use crate::PROTOCOL_VERSION;
use crate::map;
use crate::wire::game::{
    Computer, HostRules, MapGameInfo, MapIdentity, MapOffer, OfferClock, SeatedPlayer,
};
use crate::wire::*;

/// One of every command.
pub(super) fn commands() -> Vec<Command> {
    vec![
        Command::Move { to: 3 },
        Command::Attack {
            target: 9,
            from: 20,
        },
        Command::Shoot { target: 9, at: 21 },
        Command::Wait {},
        Command::Defend {},
        Command::Heal { target: 2 },
        Command::EndTactics {},
        Command::Retreat {},
        Command::Surrender {},
        Command::Cast {
            spell: 4,
            target: Target::Stack { stack: 8 },
            second: Target::Hex { hex: 40 },
        },
        Command::CreatureCast {
            target: Target::None {},
        },
    ]
}

/// One of every client message (several of some).
pub(super) fn client_messages() -> Vec<ClientMessage> {
    let mut out = vec![
        ClientMessage::Hello {
            protocol: PROTOCOL_VERSION,
            client: "test".to_string(),
            name: "Ann".to_string(),
            nonce: "09".repeat(32),
            address: "wss://h3.example.org".to_string(),
        },
        ClientMessage::Join {
            game: 1,
            seat: Seat::Attacker,
            token: None,
        },
        ClientMessage::Join {
            game: 1,
            seat: Seat::Defender,
            token: Some("00ff".to_string()),
        },
        ClientMessage::Join {
            game: 2,
            seat: Seat::Spectator,
            token: None,
        },
        ClientMessage::Query {
            seq: 8,
            query: Query::CastTargets { spell: 2 },
        },
        ClientMessage::Query {
            seq: 9,
            query: Query::SecondTargets {
                spell: 2,
                target: Target::Stack { stack: 1 },
            },
        },
        ClientMessage::Query {
            seq: 9,
            query: Query::CreatureCastTargets {},
        },
        ClientMessage::FetchReplay { seq: 10 },
        ClientMessage::FetchRecord { seq: 11 },
        ClientMessage::Leave {},
        ClientMessage::Ping { nonce: 5 },
        ClientMessage::ListGames { seq: 12 },
        ClientMessage::CreateGame {
            seq: 13,
            offer: "duel".to_string(),
            seat: Seat::Defender,
            spectators: None,
        },
        ClientMessage::CreateGame {
            seq: 13,
            offer: "duel".to_string(),
            seat: Seat::Attacker,
            spectators: Some(false),
        },
        // E16 M5 T9a: a whole game's creation.
        ClientMessage::CreateMapGame {
            seq: 13,
            offer: "duel".to_string(),
            player: 1,
            spectators: Some(true),
            computers: vec![],
        },
        // E24 M8 T4b (v131): the computer's colours.
        ClientMessage::CreateMapGame {
            seq: 14,
            offer: "duel".to_string(),
            player: 0,
            spectators: None,
            computers: vec![2, 1],
        },
        // E24 M8 T2c2a (v118): a host's map uploaded, a piece of it.
        ClientMessage::UploadMap {
            seq: 13,
            rules: "custom".to_string(),
            size: 29_429,
            player: 0,
            spectators: None,
            computers: vec![2],
        },
        ClientMessage::MapPiece {
            index: 2,
            data: "H4sIAAAAAAAAAw==".to_string(),
        },
        // E16 M5 T22a: a whole game's spectator.
        ClientMessage::GameWatch { game: 5 },
        // E16 M7 T3 (v105): a whole game's seat resigns.
        ClientMessage::Resign { seq: 16 },
        ClientMessage::Pause { seq: 14 },
        ClientMessage::SetSpectators {
            seq: 15,
            open: true,
        },
        ClientMessage::ListReplays { seq: 16, from: 50 },
        ClientMessage::FetchArchived {
            seq: 17,
            replay: "duel-game3-00000000000000ff".to_string(),
        },
        // E24 M8 T2c3b (v121): a custom map's file, by an archived replay's id or a seat's.
        ClientMessage::FetchArchivedMap {
            seq: 17,
            replay: "custom-game3-00000000000000ff".to_string(),
        },
        ClientMessage::FetchMap { seq: 17 },
        // E24 M8 T5b2c4a (v140): a chat line to everyone, and one whispered.
        ClientMessage::Say {
            to: None,
            text: "Well met.".to_string(),
        },
        ClientMessage::Say {
            to: Some(2),
            text: "Ally?".to_string(),
        },
        // E24 M6 T9 (v166): the artifact on the cursor in a trade, worn, carried, none.
        ClientMessage::TradeHeld {
            place: Some(game::ArtifactPlace::Worn { position: 5 }),
        },
        ClientMessage::TradeHeld {
            place: Some(game::ArtifactPlace::Backpack { index: 63 }),
        },
        ClientMessage::TradeHeld { place: None },
        // E24 M8 T6c (v148): Auto Combat's request, with and without the hero's cast, and the
        // question's answers.
        ClientMessage::GameAuto {
            seq: 19,
            cast: true,
        },
        ClientMessage::GameAuto {
            seq: 20,
            cast: false,
        },
        ClientMessage::GameAutoAnswer { seq: 21, ok: true },
        ClientMessage::GameAutoAnswer { seq: 22, ok: false },
        // E24 M8 T10 (v163): the turn's word, and a battle turn's targets whole.
        ClientMessage::TurnBegun { day: u32::MAX },
        // E24 M8 (v170).
        ClientMessage::ScreenBegun {
            screen: game::BegunScreen::Battle {
                heroes: [Some(u16::MAX), None],
                tile: game::Pos {
                    x: 1,
                    y: 2,
                    level: 1,
                },
            },
        },
        ClientMessage::ScreenBegun {
            screen: game::BegunScreen::Meeting { heroes: [3, 4] },
        },
        ClientMessage::ScreenBegun {
            screen: game::BegunScreen::LevelUp { hero: 3, level: 9 },
        },
        ClientMessage::GameQuery {
            seq: 22,
            query: game::GameQuery::BattleTargets,
        },
        // E24 M8 T7b1 (v150): a game in setup's messages, each choice of a record.
        ClientMessage::OpenSetup {
            seq: 23,
            rules: "custom".to_string(),
            name: "Duel night".to_string(),
            player: "Ann".to_string(),
            load: false,
        },
        ClientMessage::JoinSetup {
            game: 4,
            player: "Bob".to_string(),
        },
        ClientMessage::SetupMaps {
            from: 0,
            entries: vec![super::setup::summary()],
            last: true,
        },
        ClientMessage::SetupSelect {
            entry: Some(0),
            heroes: std::boxed::Box::new(super::setup::heroes()),
        },
        ClientMessage::SetupSelect {
            entry: None,
            heroes: std::boxed::Box::default(),
        },
        ClientMessage::SetupHeroes {
            heroes: std::boxed::Box::new(super::setup::more()),
        },
        // E24 M8 T9 (v152): every slot's colour, the list's look.
        ClientMessage::SetupColours {
            colours: [Some(0), None, Some(7), None, None, None, None, None],
        },
        ClientMessage::SetupLook {
            look: setup::SetupLook::default(),
        },
        ClientMessage::SetupOptions {
            difficulty: 2,
            duration: 10,
        },
        ClientMessage::SetupPanel { panel: 3 },
        // E24 M8 T7b2b (v151): its Begin.
        ClientMessage::SetupBegin {
            seq: 24,
            size: 4096,
        },
        // E24 M8 (v168): a save made and dropped, a setup in the load mode.
        ClientMessage::SaveGame {
            seq: 25,
            name: "Friday".to_string(),
        },
        ClientMessage::DropSave {
            seq: 26,
            save: "17-0-2".to_string(),
            key: "ab".repeat(16),
        },
        ClientMessage::OpenSetup {
            seq: 27,
            rules: "custom".to_string(),
            name: "Friday again".to_string(),
            player: "Ann".to_string(),
            load: true,
        },
        ClientMessage::SetupMaps {
            from: 0,
            entries: vec![saved()],
            last: true,
        },
        ClientMessage::SetupSelectSave {
            entry: 0,
            save: "17-0-2".to_string(),
            key: "ab".repeat(16),
        },
        ClientMessage::SetupLoad {},
    ];
    out.extend(
        [
            setup::SetupChoice::Town(Some(1)),
            setup::SetupChoice::Town(None),
            setup::SetupChoice::Hero(Some(16)),
            setup::SetupChoice::Hero(None),
            setup::SetupChoice::Bonus(setup::SetupBonus::Random),
            setup::SetupChoice::Bonus(setup::SetupBonus::Artifact),
            setup::SetupChoice::Bonus(setup::SetupBonus::Gold),
            setup::SetupChoice::Bonus(setup::SetupBonus::Resource),
            setup::SetupChoice::Handicap(2),
        ]
        .map(|choice| ClientMessage::SetupSet { colour: 0, choice }),
    );
    out.extend([
        ClientMessage::Login {
            seq: 18,
            login: "ann".to_string(),
            key: "11".repeat(32),
            signature: "22".repeat(64),
            display: None,
        },
        ClientMessage::Login {
            seq: 19,
            login: "ann_1".to_string(),
            key: "11".repeat(32),
            signature: "22".repeat(64),
            display: Some("Ann Smith".to_string()),
        },
        ClientMessage::Rekey {
            seq: 20,
            key: "33".repeat(32),
            by_old: "44".repeat(64),
            by_new: "55".repeat(64),
        },
        ClientMessage::Rename {
            seq: 21,
            display: "Ann B".to_string(),
        },
        ClientMessage::SetListed {
            seq: 22,
            listed: false,
        },
        ClientMessage::ListLadders { seq: 23 },
        ClientMessage::Queue {
            seq: 24,
            ladder: "arena".to_string(),
            bots: None,
        },
        // E16 M4 T5b.
        ClientMessage::Queue {
            seq: 24,
            ladder: "arena".to_string(),
            bots: Some(false),
        },
        ClientMessage::Dequeue { seq: 25 },
        ClientMessage::AcceptMatch { seq: 26 },
        ClientMessage::DeclineMatch { seq: 27 },
        // E16 M4 T4.
        ClientMessage::Leaderboard {
            seq: 28,
            ladder: "arena".to_string(),
            season: None,
            page: 0,
        },
        ClientMessage::Leaderboard {
            seq: 29,
            ladder: "arena".to_string(),
            season: Some(2),
            page: 3,
        },
        ClientMessage::Standing {
            seq: 30,
            ladder: "arena".to_string(),
        },
        // E16 M4 T6.
        ClientMessage::ProposePause {
            seq: 31,
            ms: 300_000,
        },
        ClientMessage::AnswerPause {
            seq: 32,
            accept: true,
        },
        // E16 M6 T2.
        ClientMessage::Describe { seq: 33 },
        // E16 M6 T3.
        ClientMessage::ListPeers { seq: 34, from: 50 },
        // E16 M6 T5.
        ClientMessage::Lists { seq: 35 },
        // E16 M5 T8a (v45).
        ClientMessage::GameJoin {
            game: 4,
            player: 1,
            token: None,
        },
        ClientMessage::GameJoin {
            game: 4,
            player: 7,
            token: Some("t0k3n".to_string()),
        },
        ClientMessage::GameCommand {
            seq: 36,
            command: game::GameCommand::EndTurn {},
        },
        // E16 M5 T11 (v50).
        ClientMessage::GameQuery {
            seq: 37,
            query: game::GameQuery::Moves { hero: 3 },
        },
        ClientMessage::GameQuery {
            seq: 38,
            query: game::GameQuery::TownOffer { town: 2 },
        },
        ClientMessage::GameQuery {
            seq: 39,
            query: game::GameQuery::Battle {
                query: Query::CastTargets { spell: 15 },
            },
        },
        // E09 T39b2 (v74).
        ClientMessage::GameQuery {
            seq: 40,
            query: game::GameQuery::ThievesGuild,
        },
        // E09 T81b1 (v125).
        // E24 M8's third look (v172): a hero's ways.
        ClientMessage::GameQuery {
            seq: 41,
            query: game::GameQuery::Ways { hero: 3 },
        },
        ClientMessage::GameQuery {
            seq: 41,
            query: game::GameQuery::Puzzle,
        },
        // E24 L8b (v173).
        ClientMessage::GameQuery {
            seq: 44,
            query: game::GameQuery::Scenario,
        },
        // E24 M6 T5b (v135).
        ClientMessage::GameQuery {
            seq: 42,
            query: game::GameQuery::Book {
                hero: 3,
                moved: vec![
                    game::MovedArtifact {
                        from: game::ArtifactPlace::Worn { position: 5 },
                        to: None,
                    },
                    game::MovedArtifact {
                        from: game::ArtifactPlace::Backpack { index: 2 },
                        to: Some(5),
                    },
                ],
            },
        },
        // E09 T90a (v139).
        ClientMessage::GameQuery {
            seq: 43,
            query: game::GameQuery::TownScreen { town: 2 },
        },
        // E24 L3 (v171).
        ClientMessage::GameQuery {
            seq: 44,
            query: game::GameQuery::Tile {
                at: game::Pos {
                    x: 12,
                    y: 7,
                    level: 1,
                },
            },
        },
        // E12 T31 (v144).
        ClientMessage::GameQuery {
            seq: 44,
            query: game::GameQuery::Monster {
                hero: 3,
                at: game::Pos {
                    x: 12,
                    y: 7,
                    level: 1,
                },
            },
        },
        // E24 M6 T5f2 (v145).
        ClientMessage::GameQuery {
            seq: 45,
            query: game::GameQuery::CastTargets { hero: 3, spell: 8 },
        },
        // E24 M6 T6c1a (v149).
        ClientMessage::GameQuery {
            seq: 46,
            query: game::GameQuery::Rumour,
        },
        // E24 L5 (v171).
        ClientMessage::GameQuery {
            seq: 146,
            query: game::GameQuery::Biography { hero: 3 },
        },
        // E24 M6 T9 (v161).
        ClientMessage::GameQuery {
            seq: 47,
            query: game::GameQuery::Held {
                hero: 3,
                place: game::ArtifactPlace::Worn { position: 12 },
                onto: 9,
                steps: held_steps(),
            },
        },
        // E24 L10 (v171).
        ClientMessage::GameQuery {
            seq: 48,
            query: game::GameQuery::Income,
        },
    ]);
    out.extend(
        commands()
            .into_iter()
            .map(|command| ClientMessage::Command { seq: 7, command }),
    );
    out
}

/// A leaderboard's row at `rank` (E16 M4 T4).
fn row(rank: u32, bot: bool) -> LeaderboardRow {
    LeaderboardRow {
        rank,
        display: "Ann B".to_string(),
        rating: Points {
            rating: 1662,
            deviation: 290,
        },
        games: 3,
        wins: 2,
        losses: 0,
        draws: 1,
        bot,
    }
}

/// A held artifact's steps, each kind (v167).
fn held_steps() -> Vec<game::HeldStep> {
    vec![
        game::HeldStep::Drop {
            to: game::ArtifactAt {
                hero: 9,
                place: game::ArtifactPlace::Worn { position: 7 },
            },
        },
        game::HeldStep::Assemble { hero: 9, at: 7 },
        game::HeldStep::Disassemble { hero: 3, at: 0 },
    ]
}

/// A hero's details with something in every field.
fn hero_details() -> game::HeroDetails {
    game::HeroDetails {
        hero_type: 2,
        level: 7,
        experience: u32::MAX,
        offered: game::OfferLevels {
            wisdom: 6,
            school: 7,
        },
        primary: [3, 2, 1, u8::MAX],
        skills: vec![game::SkillLevel { skill: 7, level: 3 }],
        worn: vec![
            None,
            Some(game::Artifact {
                artifact: 1,
                spell: Some(15),
            }),
        ],
        backpack: vec![game::Artifact {
            artifact: 4,
            spell: None,
        }],
        spells: vec![15, 16],
        mana: u16::MAX,
    }
}

/// The answer to a held artifact's query (E24 M6 T9, v161).
fn held(held: Option<game::Held>) -> game::GameAnswer {
    game::GameAnswer::Held {
        hero: 3,
        place: game::ArtifactPlace::Worn { position: 12 },
        onto: 9,
        held,
    }
}

/// One of every server message (several of some).
pub(super) fn server_messages() -> Vec<ServerMessage> {
    let (ruleset, state) = battle();
    let manifest = Manifest {
        protocol: PROTOCOL_VERSION,
        engine: "0.1.0".to_string(),
        packs: vec![PackRef {
            id: "synthetic".to_string(),
            version: "1".to_string(),
        }],
        profile: "synthetic:faithful".to_string(),
        // E16 M7 T4: a value of each kind.
        options: vec![
            GameOption {
                key: "option.synthetic.fast".to_string(),
                value: OptionValue::Bool(true),
            },
            GameOption {
                key: "option.synthetic.growth".to_string(),
                value: OptionValue::Choice("daily".to_string()),
            },
            GameOption {
                key: "option.synthetic.guard".to_string(),
                value: OptionValue::Int(-7),
            },
        ],
        ruleset_hash: WireU64(u64::MAX),
        battle_ruleset_hash: WireU64(u64::MAX - 1),
        rng: Algorithm {
            name: "pcg".to_string(),
            version: 1,
        },
        hash: Algorithm {
            name: "fx".to_string(),
            version: 1,
        },
        battle_state_hash_version: 40,
        field: map::field(&ruleset),
        keys: map::key_tables(&ruleset),
    };
    let mut out = vec![
        ServerMessage::Welcome {
            protocol: PROTOCOL_VERSION,
            server: "h3-server 0.1.0".to_string(),
            id: "wss://h3.example.org".to_string(),
            challenge: "07".repeat(32),
            key: "5a".repeat(32),
            signature: "0b".repeat(64),
        },
        ServerMessage::Account {
            seq: 18,
            display: "Ann Smith".to_string(),
            listed: true,
        },
        ServerMessage::Joined {
            game: 1,
            seat: Seat::Attacker,
            token: Some("00ff".to_string()),
            manifest,
        },
        ServerMessage::Snapshot {
            n: 1,
            observation: map::observe(&state, &ruleset, BattleSide::Attacker),
        },
        ServerMessage::YourTurn {
            n: 2,
            legal: commands(),
            castable: vec![1, 4],
        },
        ServerMessage::Accepted {
            n: 3,
            seq: 7,
            command: Command::Wait {},
        },
        ServerMessage::Rejected {
            n: 4,
            seq: 8,
            code: RejectCode::NotYourTurn,
        },
        ServerMessage::QueryResult {
            n: 6,
            seq: 9,
            targets: vec![
                Target::None {},
                Target::Stack { stack: 3 },
                Target::Hex { hex: 7 },
            ],
        },
        ServerMessage::Events {
            n: 7,
            events: vec![
                Event::Struck {
                    attacker: 1,
                    target: 9,
                    damage: WireU64(1 << 60),
                    kills: 3,
                    flags: Strike {
                        lucky: true,
                        ..Strike::default()
                    },
                },
                Event::BattleEnded {
                    result: Outcome::Draw {},
                },
            ],
        },
        ServerMessage::GameEnded {
            n: 8,
            result: Outcome::Victory {
                side: Side::Defender,
            },
        },
        ServerMessage::Replay {
            n: 9,
            seq: 10,
            replay: "[header]".to_string(),
        },
        // E24 M8 T2c3b (v121).
        ServerMessage::MapFile {
            n: 9,
            seq: 10,
            data: "H4sIAAAAAAAAAw==".to_string(),
        },
        ServerMessage::Record {
            n: 9,
            seq: 11,
            record: "{}".to_string(),
        },
        ServerMessage::Pong { nonce: 5 },
        ServerMessage::Games {
            seq: 12,
            offers: vec![map::offer("duel", "duel", &ruleset, vec![Seat::Defender])],
            games: vec![
                GameInfo {
                    game: 3,
                    offer: "duel".to_string(),
                    phase: Phase::Waiting,
                    open: vec![Seat::Attacker],
                    spectators: true,
                    seated: vec![
                        Seated {
                            seat: Seat::Defender,
                            display: "Alice".to_string(),
                            bot: false,
                        },
                        // E16 M4 T5: a bot account's seat.
                        Seated {
                            seat: Seat::Attacker,
                            display: "Randy".to_string(),
                            bot: true,
                        },
                    ],
                    ladder: None,
                },
                GameInfo {
                    game: 4,
                    offer: "duel".to_string(),
                    phase: Phase::Paused,
                    open: vec![],
                    spectators: false,
                    seated: vec![],
                    ladder: Some("arena".to_string()),
                },
            ],
            maps: vec![],
            host_rules: vec![],
            map_games: vec![],
            setups: vec![],
        },
        // E16 M5 T9a: the map offers and the whole games.
        ServerMessage::Games {
            seq: 12,
            offers: vec![],
            games: vec![],
            maps: vec![MapOffer {
                id: "duel".to_string(),
                name: "Duel".to_string(),
                size: 36,
                levels: 2,
                players: vec![0, 1, 2],
                kinds: vec![
                    game::SeatKind::Any,
                    game::SeatKind::Human,
                    game::SeatKind::Computer,
                ],
                difficulty: 1,
                packs: vec![],
                profile: "base:faithful".to_string(),
                options: vec![],
                ruleset_hash: WireU64(u64::MAX),
                map: MapIdentity {
                    content_hash: WireU64(5),
                    import_version: 21,
                },
                computer: Computer::AllSeeing,
                clock: OfferClock {
                    turn_ms: Some(60_000),
                    level_up_ms: Some(60_000),
                    battle_ms: Some(180_000),
                    increment_ms: 10_000,
                },
                saves: false,
            }],
            // E24 M8 T2c2b (v119): the rules for hosts' maps.
            host_rules: vec![HostRules {
                id: "custom".to_string(),
                difficulty: 4,
                packs: vec![PackRef {
                    id: "base".to_string(),
                    version: "1.0.0".to_string(),
                }],
                profile: "base:faithful".to_string(),
                options: vec![],
                ruleset_hash: WireU64(u64::MAX - 1),
                computer: Computer::Fair,
                clock: OfferClock {
                    turn_ms: None,
                    level_up_ms: None,
                    battle_ms: Some(180_000),
                    increment_ms: 10_000,
                },
                saves: true,
            }],
            map_games: vec![MapGameInfo {
                game: 5,
                offer: "duel".to_string(),
                clock: OfferClock {
                    turn_ms: None,
                    level_up_ms: None,
                    battle_ms: None,
                    increment_ms: 0,
                },
                phase: Phase::Running,
                open: vec![1],
                spectators: true,
                seated: vec![SeatedPlayer {
                    player: 0,
                    display: "Alice".to_string(),
                }],
                setup: Some(setup::BegunSetup {
                    name: "Duel night".to_string(),
                    host: "Alice".to_string(),
                    slots: 2,
                }),
            }],
            // E24 M8 T7b1 (v150): the games in setup.
            setups: vec![setup::SetupInfo {
                game: 6,
                name: "Duel night".to_string(),
                rules: "custom".to_string(),
                host: "Ann".to_string(),
                slots: 2,
                full: false,
            }],
        },
        ServerMessage::GameCreated { seq: 13, game: 3 },
        ServerMessage::UploadReady {
            seq: 13,
            piece: 3039,
        },
        ServerMessage::PauseAsked {
            n: 10,
            seat: Seat::Defender,
        },
        ServerMessage::Rejected {
            n: 11,
            seq: 10,
            code: RejectCode::Unverified,
        },
        ServerMessage::SpectatorsSet {
            n: 12,
            seq: 15,
            open: false,
        },
        ServerMessage::Replays {
            seq: 16,
            total: 51,
            replays: vec![ReplayInfo {
                id: "duel-game3-00000000000000ff".to_string(),
                offer: "duel".to_string(),
                game: 3,
            }],
        },
        ServerMessage::Refused {
            reason: Refusal::NoSuchReplay,
        },
    ];
    // E16 M4 T3a: a ranked game's ends by absence.
    out.extend(
        [
            Outcome::Forfeit {
                side: Side::Attacker,
            },
            Outcome::NoShow {},
            // E16 M4 T3b.
            Outcome::Unverified {},
        ]
        .map(|result| ServerMessage::GameEnded { n: 14, result }),
    );
    // E16 M4 T3b: a seat's rating after its ranked game.
    out.push(ServerMessage::Rating {
        n: 15,
        ladder: "arena".to_string(),
        before: Points {
            rating: 1500,
            deviation: 350,
        },
        after: Points {
            rating: -7,
            deviation: 0,
        },
    });
    // E16 M4 T6: a pause proposed and answered.
    out.extend([
        ServerMessage::PauseProposed {
            n: 16,
            seat: Seat::Attacker,
            ms: 300_000,
        },
        ServerMessage::PauseAnswered {
            n: 17,
            seat: Seat::Defender,
            accept: false,
        },
    ]);
    // E16 M4 T4: a leaderboard's page, one's own row.
    out.extend([
        ServerMessage::LeaderboardPage {
            seq: 28,
            ladder: "arena".to_string(),
            season: 1,
            total: 2,
            rows: vec![row(1, false), row(2, true)],
        },
        ServerMessage::LeaderboardPage {
            seq: 29,
            ladder: "arena".to_string(),
            season: 2,
            total: 0,
            rows: vec![],
        },
        ServerMessage::OwnStanding {
            seq: 30,
            ladder: "arena".to_string(),
            season: 1,
            total: 2,
            row: Some(row(2, true)),
        },
        ServerMessage::OwnStanding {
            seq: 31,
            ladder: "arena".to_string(),
            season: 1,
            total: 2,
            row: None,
        },
        // E16 M6 T2.
        ServerMessage::Described {
            seq: 33,
            card: crate::card::sign(&super::card::card(), &super::Fold),
        },
        // E16 M6 T3: a peer's card, and one vouched for further down, fetched for a list.
        ServerMessage::Peers {
            seq: 34,
            from: 0,
            total: 2,
            entries: vec![
                RelayedCard {
                    card: crate::card::sign(&super::card::card(), &super::Fold),
                    via: vec![],
                    list: None,
                },
                RelayedCard {
                    card: crate::card::sign(&super::card::card(), &super::Fold),
                    via: vec!["11".repeat(32)],
                    list: Some("22".repeat(32)),
                },
            ],
        },
        ServerMessage::Peers {
            seq: 35,
            from: 50,
            total: 2,
            entries: vec![],
        },
        // E16 M6 T5: one list, and none.
        ServerMessage::ListsAre {
            seq: 35,
            lists: vec![crate::list::sign(&super::list::list(), &super::Fold)],
        },
        ServerMessage::ListsAre {
            seq: 36,
            lists: vec![],
        },
    ]);
    out.extend(
        [
            RejectCode::NotHost,
            RejectCode::AlreadyStarted,
            // E16 M4 T6.
            RejectCode::NotRanked,
            RejectCode::AlreadyAsked,
            RejectCode::NoPausesLeft,
            RejectCode::BadPauseLength,
            RejectCode::NoProposal,
        ]
        .map(|code| ServerMessage::Rejected {
            n: 13,
            seq: 15,
            code,
        }),
    );
    out.extend(
        [
            Refusal::NoSuchGame,
            Refusal::SeatTaken,
            Refusal::BadToken,
            Refusal::AlreadyJoined,
            Refusal::NoSpectators,
            Refusal::NoSuchOffer,
            Refusal::TooManyGames,
            Refusal::Draining,
            Refusal::BadLogin,
            Refusal::BadName,
            Refusal::NameTaken,
            Refusal::NotLoggedIn,
            Refusal::AlreadyLoggedIn,
            Refusal::NoSuchLadder,
            Refusal::AlreadyQueued,
            Refusal::InRankedGame,
            Refusal::NotQueued,
            Refusal::NoMatch,
            Refusal::NoSuchSeason,
            Refusal::NoSuchSeat,
            Refusal::HandedOver,
            // E24 M8 T2c2a (v118).
            Refusal::NoSuchRules,
            Refusal::MapTooLarge,
            Refusal::MapUnreadable,
            Refusal::MapUnimportable,
            Refusal::MapCannotStart,
            Refusal::UploadOpen,
            Refusal::TooManyUploads,
            Refusal::NoUpload,
            Refusal::BadPiece,
            Refusal::UploadExpired,
            // E24 M8 T2c3b (v121).
            Refusal::NoMapFile,
            // E24 M8 T4b (v131).
            Refusal::BadComputers,
            // E24 M8 T5b2c4a (v140).
            Refusal::BadLine,
            Refusal::SetupBeginning,
            Refusal::NoSelection,
            Refusal::NoColour,
            Refusal::TooFewPlayers,
            Refusal::OtherMap,
            Refusal::TooManyLines,
            // E24 M8 (v168): the saves.
            Refusal::SavesOff,
            Refusal::TooManySaves,
            Refusal::SaveFailed,
            Refusal::NoSuchSave,
            Refusal::SaveUnreadable,
            Refusal::GameStopped,
        ]
        .map(|reason| ServerMessage::Refused { reason }),
    );
    out.extend([
        ServerMessage::Ladders {
            seq: 23,
            ladders: vec![LadderInfo {
                id: "arena".to_string(),
                name: "The Arena".to_string(),
                season: 2,
                waiting: 3,
                bots: vec!["Randy".to_string()],
            }],
        },
        ServerMessage::Queued {
            seq: 24,
            ladder: "arena".to_string(),
        },
        ServerMessage::Dequeued { seq: 25 },
        ServerMessage::MatchFound {
            ladder: "arena".to_string(),
            accept_ms: 30_000,
            bot: true,
        },
        ServerMessage::MatchCancelled {},
        ServerMessage::MatchReady {
            ladder: "arena".to_string(),
            game: 9,
            seat: Seat::Defender,
        },
    ]);
    out.extend(
        [
            UnqueueReason::Expired,
            UnqueueReason::Draining,
            UnqueueReason::Full,
        ]
        .map(|reason| ServerMessage::Unqueued { reason }),
    );
    out.extend(
        [
            GoodbyeReason::Protocol,
            GoodbyeReason::Malformed,
            GoodbyeReason::TooLarge,
            GoodbyeReason::RateLimited,
            GoodbyeReason::IdleTimeout,
            GoodbyeReason::TooSlow,
            GoodbyeReason::Left,
            GoodbyeReason::Replaced,
            GoodbyeReason::Shutdown,
            GoodbyeReason::Paused,
            GoodbyeReason::SpectatorsClosed,
            GoodbyeReason::Rekeyed,
            GoodbyeReason::CommandLimit,
            GoodbyeReason::Abandoned,
            GoodbyeReason::HandedOver,
            GoodbyeReason::NoColour,
        ]
        .map(|reason| ServerMessage::Goodbye { reason }),
    );
    // The whole game's (E16 M5 T5a, v39).
    let observation = map::game::observation(&super::game::every_game_part(
        None,
        h3_game::MonthKind::Normal,
    ));
    out.extend([
        ServerMessage::GameSnapshot { n: 1, observation },
        ServerMessage::GameEvents {
            n: 2,
            events: vec![
                game::GameEvent::TurnEnded { player: 1 },
                game::GameEvent::DayStarted { day: 2 },
            ],
        },
        ServerMessage::GameEvents {
            n: 3,
            events: vec![],
        },
        ServerMessage::GameTurn {
            n: 4,
            legal: vec![
                game::GameCommand::EndTurn {},
                game::GameCommand::Battle {
                    command: Command::Wait {},
                },
            ],
            castable: vec![15, 16],
        },
        ServerMessage::GameAccepted {
            n: 5,
            seq: 9,
            command: game::GameCommand::EndTurn {},
        },
        ServerMessage::GameRejected {
            n: 6,
            seq: 10,
            code: game::GameReject::DecisionOpen {},
        },
        // E16 M5 T8a (v45): the session's rejections.
        ServerMessage::GameRejected {
            n: 0,
            seq: 11,
            code: game::GameReject::NotSeated {},
        },
        ServerMessage::GameRejected {
            n: 7,
            seq: 12,
            code: game::GameReject::NotStarted {},
        },
        // E24 M8 T2c3b (v121).
        ServerMessage::GameRejected {
            n: 7,
            seq: 13,
            code: game::GameReject::NoMapFile {},
        },
        // E24 M8 (v168).
        ServerMessage::GameRejected {
            n: 7,
            seq: 13,
            code: game::GameReject::SaveKept {},
        },
        // E16 M5 T5c (v43).
        ServerMessage::GameReveal {
            n: 7,
            reveal: reveal(),
        },
        // E24 M8 T3a (v123): a player's open decision as it sees it, and none.
        ServerMessage::GameDecision {
            n: 7,
            decision: Some(game::Decision::Offer {
                offer: game::Offer {
                    hero: 3,
                    object_type: 12,
                    anchor: game::Pos {
                        x: 4,
                        y: 5,
                        level: 0,
                    },
                    kind: game::OfferKind::Boat {
                        price: vec![
                            game::Amount {
                                resource: 6,
                                amount: 1000,
                            },
                            game::Amount {
                                resource: 0,
                                amount: 10,
                            },
                        ],
                    },
                },
            }),
        },
        ServerMessage::GameDecision {
            n: 8,
            decision: None,
        },
        // E24 M8 T3b (v126): a guarded object's question with its text, a guarded artifact's
        // with its guards' first stack, Pandora's Box's with its text; events with theirs.
        ServerMessage::GameDecision {
            n: 9,
            decision: Some(game::Decision::Offer {
                offer: game::Offer {
                    hero: 3,
                    object_type: 79,
                    anchor: game::Pos {
                        x: 4,
                        y: 5,
                        level: 0,
                    },
                    kind: game::OfferKind::Fight {
                        text: Some("Gu\u{e9}rd\u{e9}d \"gold\"\n".into()),
                        guards: None,
                    },
                },
            }),
        },
        ServerMessage::GameDecision {
            n: 10,
            decision: Some(game::Decision::Offer {
                offer: game::Offer {
                    hero: 3,
                    object_type: 5,
                    anchor: game::Pos {
                        x: 4,
                        y: 6,
                        level: 1,
                    },
                    kind: game::OfferKind::Fight {
                        text: None,
                        guards: Some(game::GuardsSeen {
                            creature: 17,
                            count_word: 4,
                        }),
                    },
                },
            }),
        },
        ServerMessage::GameDecision {
            n: 11,
            decision: Some(game::Decision::Offer {
                offer: game::Offer {
                    hero: 3,
                    object_type: 6,
                    anchor: game::Pos {
                        x: 4,
                        y: 7,
                        level: 0,
                    },
                    kind: game::OfferKind::OpenBox {
                        text: Some("Open me".into()),
                    },
                },
            }),
        },
        // E12 T15a (v134): a quest's question with a Seer's Hut's reward and a price.
        ServerMessage::GameDecision {
            n: 11,
            decision: Some(game::Decision::Offer {
                offer: game::Offer {
                    hero: 3,
                    object_type: 83,
                    anchor: game::Pos {
                        x: 4,
                        y: 8,
                        level: 0,
                    },
                    kind: game::OfferKind::Quest {
                        // v173: its map's own completion text.
                        text: Some("You have it?".into()),
                        experience: 1050,
                        reward: Some(game::Reward {
                            experience: 1000,
                            primary: [0, 2, 0, -1],
                            skills: vec![game::SkillLevel { skill: 4, level: 1 }],
                            mana: -3,
                            morale: 1,
                            luck: -2,
                            artifacts: vec![9],
                            spells: vec![15],
                            resources: vec![game::ResourceChange {
                                resource: 6,
                                amount: -500,
                            }],
                            creatures: vec![game::ArmyStack {
                                slot: 0,
                                creature: 12,
                                count: 5,
                            }],
                        }),
                        price: vec![game::Amount {
                            resource: 1,
                            amount: 10,
                        }],
                    },
                },
            }),
        },
        ServerMessage::GameEvents {
            n: 12,
            events: vec![
                game::GameEvent::TimedEventFired {
                    player: 1,
                    event: 2,
                    text: Some("A week of rain".into()),
                },
                game::GameEvent::TownEventFired {
                    player: 1,
                    town: 0,
                    event: 3,
                    text: None,
                },
                game::GameEvent::Adventure {
                    event: game::AdventureEvent::MessageRead {
                        hero: 3,
                        object_type: 91,
                        anchor: game::Pos {
                            x: 1,
                            y: 1,
                            level: 0,
                        },
                        text: Some("Turn back".into()),
                    },
                },
                // E12 T15a (v134).
                game::GameEvent::Adventure {
                    event: game::AdventureEvent::QuestShown {
                        hero: 3,
                        object_type: 83,
                        anchor: game::Pos {
                            x: 4,
                            y: 8,
                            level: 0,
                        },
                        shown: game::QuestText::Proposal,
                        text: None,
                    },
                },
                game::GameEvent::Adventure {
                    event: game::AdventureEvent::QuestCompleted {
                        hero: 3,
                        object_type: 83,
                        anchor: game::Pos {
                            x: 4,
                            y: 8,
                            level: 0,
                        },
                    },
                },
                game::GameEvent::Adventure {
                    event: game::AdventureEvent::EventFired {
                        hero: 3,
                        tile: game::Pos {
                            x: 2,
                            y: 1,
                            level: 0,
                        },
                        text: Some("It fires".into()),
                    },
                },
            ],
        },
        // E24 M8 T3c (v127): an own hero's facts that changed, and one the player has no more.
        ServerMessage::GameFacts {
            n: 13,
            facts: vec![
                game::FactsTold {
                    hero: 2,
                    facts: None,
                },
                game::FactsTold {
                    hero: 5,
                    facts: Some(game::HeroFacts {
                        primary: [1, 2, 3, 4],
                        morale: -128,
                        luck: 127,
                        mana_max: 20,
                        morale_luck: vec![MoraleLuck::Morale {
                            amount: 1,
                            affects: Affects::Own,
                            source: Source::Artifact { artifact: 9 },
                        }],
                        alliance: true,
                        stacks: vec![game::StackFacts {
                            slot: 6,
                            attack: 7,
                            defense: 9,
                            damage: [1, 3],
                            health: 10,
                            speed: 5,
                            morale: 3,
                            luck: -3,
                        }],
                    }),
                },
            ],
        },
        // E24 M8 T3d (v129): an own hero's army that changed.
        ServerMessage::GameArmies {
            n: 14,
            armies: vec![game::ArmyTold {
                hero: 5,
                army: vec![
                    game::ArmyStack {
                        slot: 0,
                        creature: 13,
                        count: 1,
                    },
                    game::ArmyStack {
                        slot: 6,
                        creature: 140,
                        count: u32::MAX,
                    },
                ],
            }],
        },
        // E24 M8 T3e1 (v130): an own hero's details that changed.
        ServerMessage::GameDetails {
            n: 15,
            details: vec![game::DetailsTold {
                hero: 5,
                details: hero_details(),
            }],
        },
        // E12 T17 (v136): a player's quest log, every mission (`every_quest`), and an empty one.
        ServerMessage::GameQuests {
            n: 16,
            quests: map::game::observation(&super::game::every_game_part(
                None,
                h3_game::MonthKind::Normal,
            ))
            .quests,
        },
        ServerMessage::GameQuests {
            n: 17,
            quests: vec![],
        },
        // E09 T92a (v143): the game's start's events, told, not folded.
        ServerMessage::GameStartEvents {
            n: 2,
            events: vec![
                game::GameEvent::ResourceGained {
                    player: 0,
                    resource: 6,
                    amount: 1000,
                },
                game::GameEvent::TownEventFired {
                    player: 0,
                    town: 1,
                    event: 0,
                    text: Some("A gift".into()),
                },
                // E24 M7 R6 (v158): its creatures.
                game::GameEvent::TownCreaturesAdded {
                    player: 0,
                    town: 1,
                    event: 0,
                    creature: 7,
                    count: 5,
                },
            ],
        },
        // E16 M5 T16 (v58): a player's clock.
        ServerMessage::GameClock {
            n: 7,
            clock: game::GameClock::default(),
        },
        ServerMessage::GameClock {
            n: 8,
            clock: game::GameClock {
                turn: Some(game::Timer {
                    left_ms: 120_000,
                    running: false,
                }),
                begins: true,
                battle: Some(game::Duel {
                    attacker: game::Timer {
                        left_ms: 0,
                        running: false,
                    },
                    defender: game::Timer {
                        left_ms: u32::MAX,
                        running: true,
                    },
                    begins: true,
                }),
                level_up: Some(game::Timer {
                    left_ms: 60_000,
                    running: true,
                }),
                waits: true,
            },
        },
        // E16 M5 T11 (v50).
        ServerMessage::GameAnswer {
            n: 7,
            seq: 13,
            answer: game::GameAnswer::Moves {
                hero: 3,
                moves: Some(moves()),
            },
        },
        ServerMessage::GameAnswer {
            n: 7,
            seq: 14,
            answer: game::GameAnswer::Moves {
                hero: 4,
                moves: None,
            },
        },
        ServerMessage::GameAnswer {
            n: 7,
            seq: 15,
            answer: game::GameAnswer::TownOffer {
                town: 2,
                offer: Some(game::TownOffer {
                    possible: WireU64(u64::MAX),
                    buildable: WireU64(6),
                    payable: WireU64(2),
                }),
            },
        },
        ServerMessage::GameAnswer {
            n: 7,
            seq: 16,
            answer: game::GameAnswer::TownOffer {
                town: 3,
                offer: None,
            },
        },
        ServerMessage::GameAnswer {
            n: 7,
            seq: 17,
            answer: game::GameAnswer::Battle {
                targets: vec![Target::Stack { stack: 2 }, Target::Hex { hex: 40 }],
            },
        },
        // E24 M8 T10 (v163): a battle turn's targets whole.
        ServerMessage::GameAnswer {
            n: 7,
            seq: 17,
            answer: game::GameAnswer::BattleTargets {
                spells: vec![
                    game::SpellTargets {
                        spell: 15,
                        targets: vec![Target::Stack { stack: 2 }, Target::Hex { hex: 40 }],
                    },
                    game::SpellTargets {
                        spell: 53,
                        targets: vec![],
                    },
                ],
                creature: vec![Target::Stack { stack: 3 }],
            },
        },
        // E09 T39b2 (v74): the Thieves' Guild, and none; E09 T92b (v143): its best hero by id.
        ServerMessage::GameAnswer {
            n: 7,
            seq: 18,
            answer: game::GameAnswer::ThievesGuild {
                guild: Some(game::ThievesGuild {
                    level: 2,
                    rows: vec![game::GuildRanking {
                        row: game::GuildRow::Heroes,
                        places: vec![0, 0],
                    }],
                    of: vec![0, 2],
                    players: vec![game::GuildPlayer {
                        hero: Some(game::GuildHero {
                            hero: Some(5),
                            hero_type: 9,
                            skills: Some([3, 2, 1, 0]),
                        }),
                        kind: None,
                        creature: None,
                    }],
                }),
            },
        },
        ServerMessage::GameAnswer {
            n: 7,
            seq: 19,
            answer: game::GameAnswer::ThievesGuild { guild: None },
        },
        // E09 T81b1 (v125): a puzzle with a view of two tiles, and none.
        ServerMessage::GameAnswer {
            n: 7,
            seq: 20,
            answer: game::GameAnswer::Puzzle {
                puzzle: Some(game::Puzzle {
                    obelisks: 5,
                    visited: 2,
                    faction: 3,
                    pieces: WireU64(0b101),
                    columns: 2,
                    tiles: vec![game::PUZZLE_COVERED, game::PUZZLE_TERRAIN + 4],
                    // E09 T81b2 (v125): the shown tile's terrain picture and a tree by its place.
                    pictures: game::PuzzlePictures {
                        palette: vec![game::TilePicture([4, 21, 0, 0, 0, 0, 2])],
                        tiles: vec![0, 1],
                        // E24 L8 (v171): a tile open off the map, its edge's picture.
                        edges: vec![game::PuzzleEdge(0, 33)],
                        templates: vec![game::TemplatePicture {
                            def: "AVLtree0.def".into(),
                            passable: [255, 255, 255, 255, 255, 127],
                            visitable: [0; 6],
                            class: 155,
                            subclass: 2,
                            priority: 0,
                        }],
                        objects: vec![game::PuzzleObject(2, 0, 0)],
                    },
                }),
            },
        },
        ServerMessage::GameAnswer {
            n: 4,
            seq: 41,
            answer: game::GameAnswer::Ways {
                hero: 3,
                ways: Some(game::Ways {
                    origin: game::Pos {
                        x: 5,
                        y: 5,
                        level: 1,
                    },
                    steps: "KjA4AAcoB".to_string(),
                }),
            },
        },
        ServerMessage::GameAnswer {
            n: 4,
            seq: 42,
            answer: game::GameAnswer::Ways {
                hero: 3,
                ways: None,
            },
        },
        ServerMessage::GameAnswer {
            n: 7,
            seq: 21,
            answer: game::GameAnswer::Puzzle { puzzle: None },
        },
        // E24 L8b (v173): the scenario information with everything it may name, and none.
        ServerMessage::GameAnswer {
            n: 7,
            seq: 44,
            answer: game::GameAnswer::Scenario {
                scenario: Some(std::boxed::Box::new(game::Scenario {
                    map: Some(super::setup::summary()),
                    difficulty: 3,
                    players: vec![
                        game::BegunPlayer {
                            faction: Some(3),
                            hero: Some(game::FirstHero {
                                hero: 4,
                                hero_type: 60,
                            }),
                        },
                        game::BegunPlayer {
                            faction: None,
                            hero: None,
                        },
                    ],
                    victory_town: Some(game::NamedTown {
                        town: 2,
                        name: "Steadwick".to_string(),
                        listed: None,
                        fortified: true,
                    }),
                    loss_town: Some(game::NamedTown {
                        town: 5,
                        name: "Beta".to_string(),
                        listed: Some(game::ListedName {
                            faction: 1,
                            index: 15,
                        }),
                        fortified: false,
                    }),
                    victory_hero: Some(4),
                    loss_hero: Some(1),
                    monster: Some(game::NamedMonster {
                        creature: 83,
                        direction: 8,
                        underground: true,
                    }),
                })),
            },
        },
        ServerMessage::GameAnswer {
            n: 7,
            seq: 44,
            answer: game::GameAnswer::Scenario { scenario: None },
        },
        // E24 M6 T5b (v135): a hero's book, and another's hero's none.
        ServerMessage::GameAnswer {
            n: 8,
            seq: 42,
            answer: game::GameAnswer::Book {
                hero: 3,
                spells: Some(vec![
                    game::BookSpell {
                        spell: 6,
                        mastery: 3,
                        cost: 4,
                        damage: None,
                    },
                    // E24 M6 T5c1 (v138): a damage spell's damage.
                    game::BookSpell {
                        spell: 15,
                        mastery: 0,
                        cost: 10,
                        damage: Some(30),
                    },
                ]),
            },
        },
        ServerMessage::GameAnswer {
            n: 9,
            seq: 43,
            answer: game::GameAnswer::Book {
                hero: 4,
                spells: None,
            },
        },
        // E09 T90a (v139): a town screen with the ship and a growth box, and none.
        ServerMessage::GameAnswer {
            n: 9,
            seq: 44,
            answer: game::GameAnswer::TownScreen {
                town: 2,
                screen: Some(game::TownScreen {
                    ship: true,
                    growth: vec![28, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                    share_bp: 5_000,
                    legion: vec![5, 0, 0, 0, 0, 0, 0],
                    dwellings: vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                    // E24 M7 R6 (v158): an upgrade of each bar, one past the treasury.
                    upgrades: vec![
                        game::UpgradeOffer {
                            army: game::TownArmy::Garrison {},
                            slot: 2,
                            creature: 0,
                            count: 14,
                            target: 1,
                            price: vec![game::Amount {
                                resource: 6,
                                amount: 210,
                            }],
                            payable: true,
                        },
                        game::UpgradeOffer {
                            army: game::TownArmy::Visitor {},
                            slot: 0,
                            creature: 12,
                            count: 6,
                            target: 13,
                            price: vec![
                                game::Amount {
                                    resource: 5,
                                    amount: 12,
                                },
                                game::Amount {
                                    resource: 6,
                                    amount: 12_000,
                                },
                            ],
                            payable: false,
                        },
                    ],
                    // v159 (MCL-Q315): its merchants.
                    merchants: Some(game::Merchants {
                        hero: 3,
                        stock: vec![game::StockEntry {
                            artifact: Some(40),
                            prices: vec![game::Amount {
                                resource: 6,
                                amount: 900,
                            }],
                        }],
                        artifact_sales: vec![],
                    }),
                    // v165 (E24 M7 T9): an ally's garrison hero there and its visitor.
                    allies: vec![
                        game::AllyHero {
                            hero: 4,
                            hero_type: 17,
                            army: vec![game::ArmyStack {
                                slot: 2,
                                creature: 12,
                                count: 6,
                            }],
                            seen: game::AllySeen::Held {
                                level: 2,
                                experience: 1_100,
                                skills: vec![game::SkillLevel { skill: 7, level: 1 }],
                                worn: vec![
                                    None,
                                    Some(game::Artifact {
                                        artifact: 40,
                                        spell: None,
                                    }),
                                ],
                                backpack: vec![game::Artifact {
                                    artifact: 1,
                                    spell: Some(15),
                                }],
                                mana: 12,
                                facts: game::HeroFacts {
                                    primary: [2, 3, 1, 2],
                                    morale: 1,
                                    luck: 0,
                                    mana_max: 20,
                                    morale_luck: vec![],
                                    stacks: vec![],
                                    alliance: true,
                                },
                                formation: game::Formation::Tight,
                                tactics: true,
                                // v171 (E24 L5): its owner's quest log.
                                quests: vec![game::QuestLogEntry {
                                    object_type: 83,
                                    anchor: game::Pos {
                                        x: 3,
                                        y: 4,
                                        level: 0,
                                    },
                                    mission: game::QuestMission::Level { level: 12 },
                                    deadline: Some(28),
                                    reward: None,
                                    // v171 (E24 L9): its variant and its seer.
                                    variant: 2,
                                    seer: Some(47),
                                    hero: None,
                                }],
                            },
                        },
                        game::AllyHero {
                            hero: 5,
                            hero_type: 18,
                            army: vec![],
                            seen: game::AllySeen::Visitor {
                                stacks: vec![game::StackFacts {
                                    slot: 2,
                                    attack: 9,
                                    defense: 8,
                                    damage: [2, 3],
                                    health: 10,
                                    speed: 5,
                                    morale: 1,
                                    luck: -1,
                                }],
                                book: true,
                                screen: game::AllyScreen {
                                    level: 3,
                                    experience: 2_100,
                                    skills: vec![],
                                    worn: vec![],
                                    backpack: vec![],
                                    mana: 7,
                                    facts: game::HeroFacts {
                                        primary: [1, 1, 2, 3],
                                        morale: 0,
                                        luck: 1,
                                        mana_max: 30,
                                        morale_luck: vec![],
                                        stacks: vec![],
                                        alliance: false,
                                    },
                                    formation: game::Formation::Loose,
                                    tactics: false,
                                    quests: vec![],
                                },
                            },
                        },
                    ],
                }),
            },
        },
        ServerMessage::GameAnswer {
            n: 9,
            seq: 45,
            answer: game::GameAnswer::TownScreen {
                town: 3,
                screen: None,
            },
        },
        // E24 L3 (v171): a tile beside the view, one with guards and none.
        ServerMessage::GameAnswer {
            n: 9,
            seq: 45,
            answer: game::GameAnswer::Tile {
                at: game::Pos {
                    x: 12,
                    y: 7,
                    level: 1,
                },
                glance: Some(game::TileGlance {
                    diggable: true,
                    guards: vec![game::GuardKind {
                        creature: 13,
                        count_word: 4,
                    }],
                    seer: Some(47),
                }),
            },
        },
        ServerMessage::GameAnswer {
            n: 9,
            seq: 45,
            answer: game::GameAnswer::Tile {
                at: game::Pos {
                    x: 0,
                    y: 0,
                    level: 0,
                },
                glance: None,
            },
        },
        // E12 T31 (v144): a monster by a hero's Visions, each answer, and none.
        ServerMessage::GameAnswer {
            n: 9,
            seq: 46,
            answer: game::GameAnswer::Monster {
                hero: 3,
                at: game::Pos {
                    x: 12,
                    y: 7,
                    level: 1,
                },
                glance: Some(game::MonsterGlance {
                    count: 23,
                    answer: game::GlanceAnswer::JoinForGold { price: 2_300 },
                }),
            },
        },
        ServerMessage::GameAnswer {
            n: 9,
            seq: 47,
            answer: game::GameAnswer::Monster {
                hero: 3,
                at: game::Pos {
                    x: 0,
                    y: 0,
                    level: 0,
                },
                glance: Some(game::MonsterGlance {
                    count: 1,
                    answer: game::GlanceAnswer::Fight,
                }),
            },
        },
        ServerMessage::GameAnswer {
            n: 9,
            seq: 48,
            answer: game::GameAnswer::Monster {
                hero: 4,
                at: game::Pos {
                    x: 2,
                    y: 5,
                    level: 0,
                },
                glance: None,
            },
        },
        // E24 M6 T5f2 (v145): a door's targets, and a refusal before its target.
        ServerMessage::GameAnswer {
            n: 9,
            seq: 49,
            answer: game::GameAnswer::CastTargets {
                hero: 3,
                spell: 8,
                targets: vec![
                    game::Pos {
                        x: 4,
                        y: 5,
                        level: 0,
                    },
                    game::Pos {
                        x: 6,
                        y: 5,
                        level: 0,
                    },
                ],
                refused: None,
            },
        },
        ServerMessage::GameAnswer {
            n: 9,
            seq: 50,
            answer: game::GameAnswer::CastTargets {
                hero: 3,
                spell: 8,
                targets: Vec::new(),
                refused: Some(game::CastReject::Adventure {
                    error: game::SpellReject::NoCastsLeft {},
                }),
            },
        },
        // E24 L10 (v171): the day's income, and none.
        ServerMessage::GameAnswer {
            n: 9,
            seq: 55,
            answer: game::GameAnswer::Income { income: None },
        },
        ServerMessage::GameAnswer {
            n: 9,
            seq: 56,
            answer: game::GameAnswer::Income {
                income: Some(vec![game::Amount {
                    resource: 6,
                    amount: u32::MAX,
                }]),
            },
        },
        // E24 M6 T6c1a (v149): the tavern's rumour, each kind, and none.
        ServerMessage::GameAnswer {
            n: 9,
            seq: 51,
            answer: game::GameAnswer::Rumour { rumour: None },
        },
        // E24 L5 (v171): a hero's biography of the map's, and none.
        ServerMessage::GameAnswer {
            n: 9,
            seq: 146,
            answer: game::GameAnswer::Biography {
                hero: 3,
                text: Some("A life.".into()),
            },
        },
        ServerMessage::GameAnswer {
            n: 9,
            seq: 147,
            answer: game::GameAnswer::Biography {
                hero: 4,
                text: None,
            },
        },
        // E24 M6 T9 (v161; its lifts v162): a held artifact, none, and each refusal.
        ServerMessage::GameAnswer {
            n: 9,
            seq: 53,
            answer: held(None),
        },
    ]);
    out.extend(
        [
            game::Rumour::Text { row: 255 },
            game::Rumour::Map {
                index: 3,
                text: Some("Gold in the hills".to_string()),
            },
            game::Rumour::Map {
                index: 4,
                text: None,
            },
            game::Rumour::Leader {
                statistic: game::LeaderStatistic::Income,
                player: 1,
            },
            game::Rumour::GrailRegion {
                region: 7,
                underground: true,
            },
            game::Rumour::GrailTerrain { terrain: 2 },
        ]
        .map(|rumour| ServerMessage::GameAnswer {
            n: 9,
            seq: 52,
            answer: game::GameAnswer::Rumour {
                rumour: Some(rumour),
            },
        }),
    );
    out.extend(
        [
            None,
            Some(game::HeldRefusal::Full),
            Some(game::HeldRefusal::Large),
        ]
        .map(|refusal| ServerMessage::GameAnswer {
            n: 9,
            seq: 54,
            answer: held(Some(game::Held {
                details: vec![game::HeldDetails {
                    hero: 3,
                    details: hero_details(),
                }],
                facts: vec![game::FactsTold {
                    hero: 3,
                    facts: None,
                }],
                takes: vec![6, 7],
                lifts: vec![
                    game::HeldLift {
                        position: 8,
                        to: Some(game::ArtifactAt {
                            hero: 4,
                            place: game::ArtifactPlace::Backpack { index: 1 },
                        }),
                    },
                    game::HeldLift {
                        position: 9,
                        to: None,
                    },
                ],
                refusal,
                back: game::ArtifactPlace::Backpack { index: 2 },
            })),
        }),
    );
    out.extend([
        // E16 M5 T22a: a player's message as a spectator sees it.
        ServerMessage::GameWatched {
            n: 3,
            player: 1,
            message: std::boxed::Box::new(ServerMessage::GamePauseAsked { n: 9, player: 0 }),
        },
        // E16 M5 T24 (SRV-Q38): the host's change told to the other players.
        ServerMessage::GameSpectators { n: 4, open: true },
        // E24 M8 T5b2c4a (v140): another player's chat line, and a whisper.
        ServerMessage::Said {
            from: 0,
            whisper: false,
            text: "Well met.".to_string(),
        },
        ServerMessage::Said {
            from: 3,
            whisper: true,
            text: "Ally?".to_string(),
        },
        // E24 M6 T9 (v166): a trade's hero without the artifact on its player's cursor; none.
        ServerMessage::TradeHeld {
            held: Some(std::boxed::Box::new(game::TradeHeld {
                hero: 9,
                details: hero_details(),
                facts: None,
            })),
        },
        ServerMessage::TradeHeld { held: None },
        // E24 M8 T8b (v157): a seat away with its grace left and without one, one back, the
        // host's role passed on.
        ServerMessage::SeatAway {
            player: 1,
            grace_ms: Some(300_000),
        },
        ServerMessage::SeatAway {
            player: 2,
            grace_ms: None,
        },
        ServerMessage::SeatBack { player: 1 },
        ServerMessage::GameHost { player: 1 },
        // E24 M8's third look (v172): a player saved the game.
        ServerMessage::GameSavedBy { player: 1 },
        // E24 M8 T6c (v148): Auto Combat's question in reply to a request, a hidden battle's
        // own, and the offer.
        ServerMessage::GameAsked {
            n: 5,
            seq: Some(19),
            question: game::GameQuestion::Retreat {},
        },
        ServerMessage::GameAsked {
            n: 6,
            seq: None,
            question: game::GameQuestion::Retreat {},
        },
        ServerMessage::GameAsked {
            n: 7,
            seq: Some(21),
            question: game::GameQuestion::Offer { price: 1_250 },
        },
        // E24 M8 T7b1 (v150): a game in setup opened, its list and its state for each cause.
        ServerMessage::SetupOpened { seq: 23, game: 4 },
        ServerMessage::SetupList {
            from: 0,
            entries: [
                Some(setup::MapFormat::SoD),
                Some(setup::MapFormat::Ab),
                Some(setup::MapFormat::RoE),
                None,
            ]
            .map(|format| setup::MapSummary {
                format,
                ..super::setup::summary()
            })
            .to_vec(),
            last: false,
        },
    ]);
    out.extend([true, false].map(|first| ServerMessage::SetupHeroes {
        first,
        heroes: std::boxed::Box::new(super::setup::heroes()),
    }));
    out.extend(
        [
            setup::SetupCause::Opened {},
            setup::SetupCause::Joined { slot: 1 },
            setup::SetupCause::Left { slot: 2 },
            setup::SetupCause::HostLeft { slot: 0 },
            setup::SetupCause::Changed {},
            setup::SetupCause::Beginning {},
        ]
        .map(|cause| ServerMessage::SetupState {
            cause,
            state: std::boxed::Box::new(super::setup::view()),
        }),
    );
    // E24 M8 (v168): a save told and dropped, the load mode's entry as the server has it.
    out.extend([
        ServerMessage::GameSaved {
            seq: Some(25),
            save: "17-0-2".to_string(),
            key: "ab".repeat(16),
            summary: std::boxed::Box::new(saved()),
        },
        ServerMessage::GameSaved {
            seq: None,
            save: "17-0".to_string(),
            key: "cd".repeat(16),
            summary: std::boxed::Box::new(saved()),
        },
        ServerMessage::SaveDropped { seq: 26 },
        ServerMessage::SetupEntry {
            entry: 3,
            summary: std::boxed::Box::new(saved()),
        },
    ]);
    out
}

/// [`super::setup::summary`]'s map saved (v168): Ann on red, Bob on blue, a computer on tan that
/// lost.
pub(super) fn saved() -> setup::MapSummary {
    let seat = |human, name: &str| save::SavedSeat {
        human,
        lost: false,
        name: name.to_string(),
        record: setup::SetupRecord::default(),
    };
    let mut seats: [save::SavedSeat; 8] = Default::default();
    seats[0] = seat(true, "Ann");
    seats[1] = save::SavedSeat {
        record: setup::SetupRecord {
            town: Some(2),
            hero: Some(33),
            bonus: setup::SetupBonus::Gold,
            handicap: 1,
        },
        ..seat(true, "Bob")
    };
    seats[2] = save::SavedSeat {
        lost: true,
        ..seat(false, "")
    };
    setup::MapSummary {
        save: Some(std::boxed::Box::new(save::SavedGame {
            name: "Friday".to_string(),
            game: 17,
            made_ms: WireU64(1_800_000_000_000),
            began: 3,
            difficulty: 2,
            duration: 7,
            seats,
        })),
        ..super::setup::summary()
    }
}

/// E24 M8 (v168, design-m8 §8.63): the saves' messages as a client reads them; the humans still
/// playing are a named save's count.
#[test]
fn a_saves_json_is_serdes_default_enum_form() {
    let text = |m: &ClientMessage| serde_json::to_string(m).unwrap();
    assert_eq!(text(&ClientMessage::SetupLoad {}), r#"{"SetupLoad":{}}"#);
    assert_eq!(
        text(&ClientMessage::SetupSelectSave {
            entry: 2,
            save: "17-0".to_string(),
            key: "ab".to_string(),
        }),
        r#"{"SetupSelectSave":{"entry":2,"save":"17-0","key":"ab"}}"#
    );
    let server = |m: &ServerMessage| serde_json::to_string(m).unwrap();
    let entry = server(&ServerMessage::SetupEntry {
        entry: 3,
        summary: std::boxed::Box::new(saved()),
    });
    let save = r#""save":{"name":"Friday","game":17,"made_ms":"1800000000000","began":3,"difficulty":2,"duration":7,"seats":[{"human":true,"lost":false,"name":"Ann","record":"#;
    assert!(entry.starts_with(r#"{"SetupEntry":{"entry":3,"summary":{"name":"Four Winds","#));
    assert!(entry.contains(save), "{entry}");
    let save = saved().save.unwrap();
    assert_eq!(save.humans(), 2);
    assert!(!save.seats[2].plays() && !save.seats[3].plays());
    // A map's summary names none.
    let map = serde_json::to_string(&super::setup::summary()).unwrap();
    assert!(map.ends_with(r#""save":null}"#), "{map}");
}

/// E24 M8 (v168): a save's name is 1 to 60 characters, none a control character: the original's
/// save screen's edit's room.
#[test]
fn a_saves_name_is_1_to_60_characters_without_a_control_character() {
    use save::{AUTOSAVE, is_save_name};
    for name in ["Friday", " ", "é", AUTOSAVE, "../../etc/passwd"] {
        assert!(is_save_name(name), "{name}");
    }
    assert!(is_save_name(&"é".repeat(60)));
    for name in ["", "a\nb", "a\u{0}", "\u{85}"] {
        assert!(!is_save_name(name), "{name:?}");
    }
    assert!(!is_save_name(&"x".repeat(61)));
}

/// E24 M8 (v168): the longest entry of a load mode's list, its description left out, goes in one
/// frame of a client's by default; the server's own summary has the description again.
#[test]
fn a_saved_games_entry_without_its_description_fits_a_clients_frame() {
    use crate::codec::DEFAULT_MAX_CLIENT_FRAME;
    let long = |chars: usize| "\u{1d11e}".repeat(chars);
    let mut entry = saved();
    entry.name = long(setup::SUMMARY_NAME_BYTES / 4);
    entry.description = String::new();
    for seat in &mut entry.seats {
        *seat = setup::SummarySeat {
            human: false,
            computer: false,
            factions: 511,
            random_town: false,
            generates: false,
            random_hero: false,
            main_hero: Some(setup::MainHero {
                hero_type: 255,
                portrait: Some(255),
            }),
        };
    }
    let mut game = entry.save.take().unwrap();
    game.name = long(save::SAVE_NAME_CHARS);
    game.game = u32::MAX;
    game.made_ms = WireU64(u64::MAX);
    for seat in &mut game.seats {
        *seat = save::SavedSeat {
            human: false,
            lost: false,
            name: long(setup::PLAYER_CHARS),
            record: setup::SetupRecord {
                town: Some(8),
                hero: Some(255),
                bonus: setup::SetupBonus::Artifact,
                handicap: 2,
            },
        };
    }
    entry.save = Some(game);
    let message = ClientMessage::SetupMaps {
        from: u32::MAX,
        entries: vec![entry],
        last: false,
    };
    let len = serde_json::to_string(&message).unwrap().len();
    assert!(len <= DEFAULT_MAX_CLIENT_FRAME, "{len}");
}

/// A hero's moves (E16 M5 T11): east, then from there south-east, and one tile it passes north
/// of its own on the way to the north-east; since v109 (E24 M5 T11d) the south-east one guarded.
pub(super) fn moves() -> game::Moves {
    game::Moves {
        origin: game::Pos {
            x: 5,
            y: 5,
            level: 0,
        },
        points: 1500,
        steps: vec![2, 8 + 3, 0, 3 * 8 + 2],
        left: vec![1401, 1201, 0, 1301],
        guarded: vec![2],
        // v171 (E24 L5): a town another team's army defends.
        defended: vec![game::Pos {
            x: 9,
            y: 4,
            level: 0,
        }],
    }
}

/// A reveal of two tiles of a row, one of them changed, an object, a boat and a town (E16 M5
/// T5c, T7a1).
fn reveal() -> game::GameReveal {
    let at = game::Pos {
        x: 2,
        y: 1,
        level: 0,
    };
    let view = map::game::observation(&super::game::every_game_part(
        None,
        h3_game::MonthKind::Normal,
    ));
    game::GameReveal {
        adventure: game::AdventureReveal {
            pictures: Default::default(),
            viewer: 1,
            palette: vec![game::RevealedView {
                explored: true,
                view: game::Tile::Hidden {},
            }],
            areas: vec![game::RevealedArea {
                corner: at,
                width: 2,
                tiles: vec![1, 0],
            }],
            heroes: view.adventure.heroes[..1].to_vec(),
            objects: view.adventure.objects[..1].to_vec(),
            boats: view.adventure.boats.clone(),
            towns: vec![view.towns[0].town],
        },
        heroes: view.heroes[..1].to_vec(),
        towns: view.towns[..1].to_vec(),
        garrisons: view.garrisons[..1].to_vec(),
        // E09 T69b (v99).
        lost: game::LostView {
            heroes: vec![3],
            objects: vec![game::ObjectRef {
                object_type: 5,
                anchor: at,
            }],
            boats: vec![at],
            towns: vec![2],
            garrisons: vec![game::ObjectRef {
                object_type: 7,
                anchor: at,
            }],
        },
    }
}

fn round_trips<T: Serialize + DeserializeOwned + PartialEq + core::fmt::Debug>(message: &T) {
    let json = serde_json::to_vec(message).unwrap();
    assert_eq!(&serde_json::from_slice::<T>(&json).unwrap(), message);
    let binary = postcard::to_allocvec(message).unwrap();
    assert_eq!(&postcard::from_bytes::<T>(&binary).unwrap(), message);
}

#[test]
fn every_message_round_trips_in_json_and_in_postcard() {
    for m in client_messages() {
        round_trips(&m);
    }
    for m in server_messages() {
        round_trips(&m);
    }
}

#[test]
fn the_json_is_serdes_default_enum_form() {
    let text = |m: &ClientMessage| String::from_utf8(serde_json::to_vec(m).unwrap()).unwrap();
    assert_eq!(
        text(&ClientMessage::Command {
            seq: 7,
            command: Command::Move { to: 3 }
        }),
        r#"{"Command":{"seq":7,"command":{"Move":{"to":3}}}}"#
    );
    assert_eq!(
        text(&ClientMessage::Join {
            game: 1,
            seat: Seat::Defender,
            token: None
        }),
        r#"{"Join":{"game":1,"seat":"Defender","token":null}}"#
    );
    assert_eq!(text(&ClientMessage::Leave {}), r#"{"Leave":{}}"#);
    // E24 M8 T5b2c4a (v140): the chat.
    assert_eq!(
        text(&ClientMessage::Say {
            to: None,
            text: "hi".to_string()
        }),
        r#"{"Say":{"to":null,"text":"hi"}}"#
    );
    assert_eq!(
        serde_json::to_string(&ServerMessage::Said {
            from: 1,
            whisper: true,
            text: "hi".to_string()
        })
        .unwrap(),
        r#"{"Said":{"from":1,"whisper":true,"text":"hi"}}"#
    );
    // E24 M6 T9 (v166): the artifact on the cursor in a trade.
    assert_eq!(
        text(&ClientMessage::TradeHeld {
            place: Some(game::ArtifactPlace::Backpack { index: 3 })
        }),
        r#"{"TradeHeld":{"place":{"Backpack":{"index":3}}}}"#
    );
    assert_eq!(
        serde_json::to_string(&ServerMessage::TradeHeld { held: None }).unwrap(),
        r#"{"TradeHeld":{"held":null}}"#
    );
    // E24 M8 T8b (v157): the seats' presence and the host's role.
    let told = [
        ServerMessage::SeatAway {
            player: 1,
            grace_ms: Some(300_000),
        },
        ServerMessage::SeatAway {
            player: 1,
            grace_ms: None,
        },
        ServerMessage::SeatBack { player: 1 },
        ServerMessage::GameHost { player: 2 },
        ServerMessage::GameSavedBy { player: 3 },
    ]
    .map(|message| serde_json::to_string(&message).unwrap());
    assert_eq!(
        told,
        [
            r#"{"SeatAway":{"player":1,"grace_ms":300000}}"#,
            r#"{"SeatAway":{"player":1,"grace_ms":null}}"#,
            r#"{"SeatBack":{"player":1}}"#,
            r#"{"GameHost":{"player":2}}"#,
            r#"{"GameSavedBy":{"player":3}}"#,
        ]
    );
    // E24 M8 T6c (v148): Auto Combat over the wire.
    assert_eq!(
        text(&ClientMessage::GameAuto { seq: 4, cast: true }),
        r#"{"GameAuto":{"seq":4,"cast":true}}"#
    );
    assert_eq!(
        text(&ClientMessage::GameAutoAnswer { seq: 5, ok: false }),
        r#"{"GameAutoAnswer":{"seq":5,"ok":false}}"#
    );
    // E24 M8 T10 (v163): the word that the seat's screen begins its turn.
    assert_eq!(
        text(&ClientMessage::TurnBegun { day: 8 }),
        r#"{"TurnBegun":{"day":8}}"#
    );
    let screen = |screen| text(&ClientMessage::ScreenBegun { screen });
    assert_eq!(
        screen(game::BegunScreen::Battle {
            heroes: [Some(3), None],
            tile: game::Pos {
                x: 5,
                y: 6,
                level: 0,
            },
        }),
        r#"{"ScreenBegun":{"screen":{"Battle":{"heroes":[3,null],"tile":{"x":5,"y":6,"level":0}}}}}"#
    );
    assert_eq!(
        screen(game::BegunScreen::LevelUp { hero: 3, level: 9 }),
        r#"{"ScreenBegun":{"screen":{"LevelUp":{"hero":3,"level":9}}}}"#
    );
    assert_eq!(
        serde_json::to_string(&ServerMessage::GameAsked {
            n: 9,
            seq: None,
            question: game::GameQuestion::Offer { price: 500 }
        })
        .unwrap(),
        r#"{"GameAsked":{"n":9,"seq":null,"question":{"Offer":{"price":500}}}}"#
    );
    assert_eq!(
        text(&ClientMessage::Query {
            seq: 3,
            query: Query::CreatureCastTargets {}
        }),
        r#"{"Query":{"seq":3,"query":{"CreatureCastTargets":{}}}}"#
    );
    assert_eq!(
        text(&ClientMessage::Pause { seq: 4 }),
        r#"{"Pause":{"seq":4}}"#
    );
    assert_eq!(
        text(&ClientMessage::CreateGame {
            seq: 2,
            offer: "duel".to_string(),
            seat: Seat::Attacker,
            spectators: Some(false),
        }),
        r#"{"CreateGame":{"seq":2,"offer":"duel","seat":"Attacker","spectators":false}}"#
    );
    assert_eq!(
        text(&ClientMessage::CreateMapGame {
            seq: 2,
            offer: "duel".to_string(),
            player: 1,
            spectators: Some(true),
            computers: vec![2],
        }),
        r#"{"CreateMapGame":{"seq":2,"offer":"duel","player":1,"spectators":true,"computers":[2]}}"#
    );
    // Left out, the game takes no spectators (E16 M5 T22a) and no computer's colour (E24 M8 T4b).
    assert_eq!(
        crate::codec::decode_client(
            br#"{"CreateMapGame":{"seq":2,"offer":"duel","player":1}}"#,
            4096
        ),
        Ok(ClientMessage::CreateMapGame {
            seq: 2,
            offer: "duel".to_string(),
            player: 1,
            spectators: None,
            computers: vec![],
        })
    );
    // A host's map (E24 M8 T2c2a): its opening, a piece in base64, the server's answer.
    assert_eq!(
        crate::codec::decode_client(
            br#"{"UploadMap":{"seq":4,"rules":"custom","size":29429,"player":0}}"#,
            4096
        ),
        Ok(ClientMessage::UploadMap {
            seq: 4,
            rules: "custom".to_string(),
            size: 29_429,
            player: 0,
            spectators: None,
            computers: vec![],
        })
    );
    assert_eq!(
        text(&ClientMessage::MapPiece {
            index: 0,
            data: crate::upload::encode(b"\x1f\x8b\x08"),
        }),
        r#"{"MapPiece":{"index":0,"data":"H4sI"}}"#
    );
    assert_eq!(
        serde_json::to_string(&ServerMessage::UploadReady {
            seq: 4,
            piece: 3039
        })
        .unwrap(),
        r#"{"UploadReady":{"seq":4,"piece":3039}}"#
    );
    assert_eq!(
        text(&ClientMessage::GameWatch { game: 5 }),
        r#"{"GameWatch":{"game":5}}"#
    );
    // E16 M7 T3 (v105): a seat's resignation.
    assert_eq!(
        text(&ClientMessage::Resign { seq: 4 }),
        r#"{"Resign":{"seq":4}}"#
    );
    // E16 M5 T11 (v50): a whole game's query and its answer.
    assert_eq!(
        text(&ClientMessage::GameQuery {
            seq: 3,
            query: game::GameQuery::Moves { hero: 2 },
        }),
        r#"{"GameQuery":{"seq":3,"query":{"Moves":{"hero":2}}}}"#
    );
    assert_eq!(
        serde_json::to_string(&ServerMessage::GameAnswer {
            n: 5,
            seq: 3,
            answer: game::GameAnswer::Moves {
                hero: 2,
                moves: Some(moves()),
            },
        })
        .unwrap(),
        concat!(
            r#"{"GameAnswer":{"n":5,"seq":3,"answer":{"Moves":{"hero":2,"moves":{"#,
            r#""origin":{"x":5,"y":5,"level":0},"points":1500,"steps":[2,11,0,26],"#,
            r#""left":[1401,1201,0,1301],"guarded":[2],"#,
            r#""defended":[{"x":9,"y":4,"level":0}]}}}}}"#
        )
    );
    // A creation that does not say takes spectators (E16 M2 T4c).
    assert_eq!(
        serde_json::from_str::<ClientMessage>(
            r#"{"CreateGame":{"seq":2,"offer":"duel","seat":"Attacker"}}"#
        )
        .unwrap(),
        ClientMessage::CreateGame {
            seq: 2,
            offer: "duel".to_string(),
            seat: Seat::Attacker,
            spectators: None,
        }
    );
    assert_eq!(
        text(&ClientMessage::SetSpectators {
            seq: 3,
            open: false
        }),
        r#"{"SetSpectators":{"seq":3,"open":false}}"#
    );
    let info = GameInfo {
        game: 3,
        offer: "duel".to_string(),
        phase: Phase::Running,
        open: vec![],
        spectators: true,
        seated: vec![Seated {
            seat: Seat::Attacker,
            display: "Alice".to_string(),
            bot: false,
        }],
        ladder: Some("arena".to_string()),
    };
    assert_eq!(
        serde_json::to_string(&info).unwrap(),
        r#"{"game":3,"offer":"duel","phase":"Running","open":[],"spectators":true,"seated":[{"seat":"Attacker","display":"Alice","bot":false}],"ladder":"arena"}"#
    );
    // E16 M4 T2: the ladders' messages.
    assert_eq!(
        text(&ClientMessage::Queue {
            seq: 4,
            ladder: "arena".to_string(),
            bots: Some(false)
        }),
        r#"{"Queue":{"seq":4,"ladder":"arena","bots":false}}"#
    );
    // E16 M4 T5b: `bots` left out welcomes them.
    assert_eq!(
        serde_json::from_str::<ClientMessage>(r#"{"Queue":{"seq":4,"ladder":"arena"}}"#).unwrap(),
        ClientMessage::Queue {
            seq: 4,
            ladder: "arena".to_string(),
            bots: None
        }
    );
    let server = |m: &ServerMessage| String::from_utf8(serde_json::to_vec(m).unwrap()).unwrap();
    assert_eq!(
        server(&ServerMessage::MatchFound {
            ladder: "arena".to_string(),
            accept_ms: 30_000,
            bot: false
        }),
        r#"{"MatchFound":{"ladder":"arena","accept_ms":30000,"bot":false}}"#
    );
    assert_eq!(
        server(&ServerMessage::Unqueued {
            reason: UnqueueReason::Expired
        }),
        r#"{"Unqueued":{"reason":"Expired"}}"#
    );
    // E16 M4 T3a: a forfeit and a no-show.
    assert_eq!(
        server(&ServerMessage::GameEnded {
            n: 3,
            result: Outcome::Forfeit {
                side: Side::Defender
            }
        }),
        r#"{"GameEnded":{"n":3,"result":{"Forfeit":{"side":"Defender"}}}}"#
    );
    assert_eq!(
        server(&ServerMessage::GameEnded {
            n: 4,
            result: Outcome::NoShow {}
        }),
        r#"{"GameEnded":{"n":4,"result":{"NoShow":{}}}}"#
    );
    // E16 M4 T3b: a void ranked game, a rating.
    assert_eq!(
        server(&ServerMessage::GameEnded {
            n: 5,
            result: Outcome::Unverified {}
        }),
        r#"{"GameEnded":{"n":5,"result":{"Unverified":{}}}}"#
    );
    assert_eq!(
        server(&ServerMessage::Rating {
            n: 6,
            ladder: "arena".to_string(),
            before: Points {
                rating: 1500,
                deviation: 350
            },
            after: Points {
                rating: 1662,
                deviation: 290
            }
        }),
        r#"{"Rating":{"n":6,"ladder":"arena","before":{"rating":1500,"deviation":350},"after":{"rating":1662,"deviation":290}}}"#
    );
    // E16 M5 T5a (v39): the whole game's messages, its commands inside them as `wire::game`'s.
    assert_eq!(
        server(&ServerMessage::GameTurn {
            n: 7,
            legal: vec![
                game::GameCommand::EndTurn {},
                game::GameCommand::Battle {
                    command: Command::Wait {}
                }
            ],
            castable: vec![15],
        }),
        r#"{"GameTurn":{"n":7,"legal":[{"EndTurn":{}},{"Battle":{"command":{"Wait":{}}}}],"castable":[15]}}"#
    );
    assert_eq!(
        server(&ServerMessage::GameEvents {
            n: 8,
            events: vec![game::GameEvent::DayStarted { day: 2 }]
        }),
        r#"{"GameEvents":{"n":8,"events":[{"DayStarted":{"day":2}}]}}"#
    );
    assert_eq!(
        server(&ServerMessage::GameRejected {
            n: 9,
            seq: 3,
            code: game::GameReject::DecisionOpen {}
        }),
        r#"{"GameRejected":{"n":9,"seq":3,"code":{"DecisionOpen":{}}}}"#
    );
    // E16 M5 T8a (v45): a whole game's seat and its command; the session's rejections.
    assert_eq!(
        text(&ClientMessage::GameJoin {
            game: 4,
            player: 1,
            token: Some("t".to_string())
        }),
        r#"{"GameJoin":{"game":4,"player":1,"token":"t"}}"#
    );
    assert_eq!(
        text(&ClientMessage::GameCommand {
            seq: 2,
            command: game::GameCommand::EndTurn {}
        }),
        r#"{"GameCommand":{"seq":2,"command":{"EndTurn":{}}}}"#
    );
    assert_eq!(
        server(&ServerMessage::GameRejected {
            n: 0,
            seq: 3,
            code: game::GameReject::NotSeated {}
        }),
        r#"{"GameRejected":{"n":0,"seq":3,"code":{"NotSeated":{}}}}"#
    );
    assert_eq!(
        server(&ServerMessage::Refused {
            reason: Refusal::NoSuchSeat
        }),
        r#"{"Refused":{"reason":"NoSuchSeat"}}"#
    );
    // E16 M5 T5c (v43): what a viewer newly sees, its parts as the observation's.
    let mut nothing = reveal();
    nothing.adventure.heroes.clear();
    nothing.adventure.objects.clear();
    nothing.adventure.boats.clear();
    nothing.adventure.towns.clear();
    nothing.heroes.clear();
    nothing.towns.clear();
    nothing.garrisons.clear();
    nothing.lost = game::LostView::default();
    assert_eq!(
        server(&ServerMessage::GameReveal {
            n: 10,
            reveal: nothing
        }),
        r#"{"GameReveal":{"n":10,"reveal":{"adventure":{"viewer":1,"palette":[{"explored":true,"view":{"Hidden":{}}}],"areas":[{"corner":{"x":2,"y":1,"level":0},"width":2,"tiles":[1,0]}],"heroes":[],"objects":[],"boats":[],"towns":[],"pictures":{"palette":[],"tiles":[],"templates":[],"objects":[],"places":[]}},"heroes":[],"towns":[],"garrisons":[],"lost":{"heroes":[],"objects":[],"boats":[],"towns":[],"garrisons":[]}}}}"#
    );
    // E24 M8 T2b2 (v113): the map's pictures, a tile's as the file's 7-byte record.
    let pictures = game::Pictures {
        palette: vec![game::TilePicture([2, 13, 1, 4, 0, 0, 0x41])],
        tiles: vec![1, 0, 1],
        templates: vec![game::TemplatePicture {
            def: "AVLtree0.def".into(),
            passable: [255, 255, 255, 255, 255, 127],
            visitable: [0, 0, 0, 0, 0, 1],
            class: 155,
            subclass: 2,
            priority: 0,
        }],
        objects: vec![
            game::ObjectPicture(4, 5, 1, None, 0),
            game::ObjectPicture(9, 5, 1, Some(17), 0),
        ],
        // E24 M8 T2b3b1 (v115): in a reveal, where each object goes among all told.
        places: vec![0, 2],
    };
    assert_eq!(
        serde_json::to_string(&pictures).unwrap(),
        r#"{"palette":[[2,13,1,4,0,0,65]],"tiles":[1,0,1],"templates":[{"def":"AVLtree0.def","passable":[255,255,255,255,255,127],"visitable":[0,0,0,0,0,1],"class":155,"subclass":2,"priority":0}],"objects":[[4,5,1,null,0],[9,5,1,17,0]],"places":[0,2]}"#
    );
    // E09 T81b2 (v125): a puzzle's pictures, each object `[column, row, template]` by its place in
    // the view (past its last column for one reaching in from the right), never a map coordinate.
    let puzzle = game::PuzzlePictures {
        palette: vec![game::TilePicture([4, 21, 0, 0, 0, 0, 2])],
        tiles: vec![0, 1, 1],
        edges: vec![],
        templates: vec![],
        objects: vec![game::PuzzleObject(20, 3, 0)],
    };
    assert_eq!(
        serde_json::to_string(&puzzle).unwrap(),
        r#"{"palette":[[4,21,0,0,0,0,2]],"tiles":[0,1,1],"templates":[],"objects":[[20,3,0]]}"#
    );
    // E24 L8 (v171): the tiles open but off the map, `[place, frame]`, left out where none is.
    let edged = game::PuzzlePictures {
        edges: vec![game::PuzzleEdge(19, 16)],
        ..puzzle.clone()
    };
    assert_eq!(
        serde_json::to_string(&edged).unwrap(),
        r#"{"palette":[[4,21,0,0,0,0,2]],"tiles":[0,1,1],"edges":[[19,16]],"templates":[],"objects":[[20,3,0]]}"#
    );
    assert_eq!(
        (puzzle.objects[0].place(), puzzle.objects[0].template()),
        ((20, 3), 0)
    );
    // E09 T91e (v141): a building's week's creatures are a list, SoD's bytes the array's (the base
    // and its upgrade, null without one), a longer line's each step.
    let week = |creatures| {
        serde_json::to_string(&game::Week::Of {
            creatures,
            bonus: 15,
        })
    };
    assert_eq!(
        week(vec![Some(28), None]).unwrap(),
        r#"{"Of":{"creatures":[28,null],"bonus":15}}"#
    );
    assert_eq!(
        week(vec![Some(28), Some(29), Some(30)]).unwrap(),
        r#"{"Of":{"creatures":[28,29,30],"bonus":15}}"#
    );
    // E16 M5 T16 (v58): a clock's times are plain numbers (32 bits: far below 2^53).
    assert_eq!(
        server(&ServerMessage::GameClock {
            n: 3,
            clock: game::GameClock {
                turn: Some(game::Timer {
                    left_ms: 90_000,
                    running: true,
                }),
                ..game::GameClock::default()
            },
        }),
        r#"{"GameClock":{"n":3,"clock":{"turn":{"left_ms":90000,"running":true},"begins":false,"battle":null,"level_up":null,"waits":false}}}"#
    );
    // E16 M4 T6: a proposal's length is a plain number (at most a year: far below 2^53).
    assert_eq!(
        text(&ClientMessage::ProposePause {
            seq: 1,
            ms: 600_000
        }),
        r#"{"ProposePause":{"seq":1,"ms":600000}}"#
    );
    // E16 M4 T4: a leaderboard's page; the season left out is the current one.
    assert_eq!(
        serde_json::from_str::<ClientMessage>(
            r#"{"Leaderboard":{"seq":1,"ladder":"arena","page":0}}"#
        )
        .unwrap(),
        ClientMessage::Leaderboard {
            seq: 1,
            ladder: "arena".to_string(),
            season: None,
            page: 0
        }
    );
    assert_eq!(
        server(&ServerMessage::LeaderboardPage {
            seq: 1,
            ladder: "arena".to_string(),
            season: 2,
            total: 1,
            rows: vec![row(1, false)]
        }),
        r#"{"LeaderboardPage":{"seq":1,"ladder":"arena","season":2,"total":1,"rows":[{"rank":1,"display":"Ann B","rating":{"rating":1662,"deviation":290},"games":3,"wins":2,"losses":0,"draws":1,"bot":false}]}}"#
    );
    // E16 M3 T1: a login, keys and signatures as hex.
    assert_eq!(
        text(&ClientMessage::Login {
            seq: 1,
            login: "ann".to_string(),
            key: "ab".to_string(),
            signature: "cd".to_string(),
            display: None,
        }),
        r#"{"Login":{"seq":1,"login":"ann","key":"ab","signature":"cd","display":null}}"#
    );
}

#[test]
fn a_game_in_setups_json_is_serdes_default_enum_form() {
    // E24 M8 T7b1 (v150): the requests, a record's choice a newtype variant.
    let text = |m: &ClientMessage| serde_json::to_string(m).unwrap();
    assert_eq!(
        text(&ClientMessage::JoinSetup {
            game: 4,
            player: "Bob".to_string()
        }),
        r#"{"JoinSetup":{"game":4,"player":"Bob"}}"#
    );
    assert_eq!(
        text(&ClientMessage::SetupSet {
            colour: 2,
            choice: setup::SetupChoice::Town(None)
        }),
        r#"{"SetupSet":{"colour":2,"choice":{"Town":null}}}"#
    );
    assert_eq!(
        text(&ClientMessage::SetupSet {
            colour: 0,
            choice: setup::SetupChoice::Bonus(setup::SetupBonus::Gold)
        }),
        r#"{"SetupSet":{"colour":0,"choice":{"Bonus":"Gold"}}}"#
    );
    assert_eq!(
        text(&ClientMessage::SetupColours {
            colours: [Some(3), None, None, None, None, None, None, Some(0)]
        }),
        r#"{"SetupColours":{"colours":[3,null,null,null,null,null,null,0]}}"#
    );
    // The causes and the list as a client reads them.
    let server = |m: &ServerMessage| serde_json::to_string(m).unwrap();
    assert_eq!(
        server(&ServerMessage::SetupOpened { seq: 1, game: 4 }),
        r#"{"SetupOpened":{"seq":1,"game":4}}"#
    );
    assert_eq!(
        server(&ServerMessage::SetupList {
            from: 2,
            entries: vec![],
            last: true
        }),
        r#"{"SetupList":{"from":2,"entries":[],"last":true}}"#
    );
    let state = server(&ServerMessage::SetupState {
        cause: setup::SetupCause::Joined { slot: 1 },
        state: std::boxed::Box::new(super::setup::view()),
    });
    assert!(
        state.starts_with(r#"{"SetupState":{"cause":{"Joined":{"slot":1}},"state":{"game":7,"#),
        "{state}"
    );
    // An unknown field is refused, a record's choice past its fields too.
    let refused = |text: &str| serde_json::from_str::<ClientMessage>(text).is_err();
    assert!(refused(r#"{"SetupPanel":{"panel":1,"slot":0}}"#));
    assert!(refused(
        r#"{"SetupSet":{"colour":0,"choice":{"Town":1,"Hero":2}}}"#
    ));
}

#[test]
fn a_64_bit_value_is_a_decimal_string() {
    let damage = Event::Reflected {
        stack: 1,
        damage: WireU64(u64::MAX),
        kills: 0,
    };
    let json = String::from_utf8(serde_json::to_vec(&damage).unwrap()).unwrap();
    assert_eq!(
        json,
        r#"{"Reflected":{"stack":1,"damage":"18446744073709551615","kills":0}}"#
    );
    assert_eq!(WireU64(42).to_string(), "42");
    // A number, a word or a value beyond 64 bits is refused.
    for bad in [r#"42"#, r#""forty""#, r#""18446744073709551616""#] {
        assert!(serde_json::from_str::<WireU64>(bad).is_err(), "{bad}");
    }
}

#[test]
fn unknown_fields_are_refused() {
    // A command names no side: the actor is the seat (ADR-0018 point 6).
    let with_side = r#"{"Command":{"seq":7,"command":{"Move":{"to":3,"side":"Attacker"}}}}"#;
    assert!(serde_json::from_str::<ClientMessage>(with_side).is_err());
    let extra = r#"{"Ping":{"nonce":1,"admin":true}}"#;
    assert!(serde_json::from_str::<ClientMessage>(extra).is_err());
    let unknown = r#"{"Shutdown":{}}"#;
    assert!(serde_json::from_str::<ClientMessage>(unknown).is_err());
}

/// A chat line (E24 M8 T5b2c4a): 1 to 126 characters, counted as characters (the original's
/// room), none a control character.
#[test]
fn a_chat_line_is_1_to_126_characters_without_a_control_character() {
    use crate::wire::{LINE_CHARS, is_line};
    assert_eq!(LINE_CHARS, 126);
    assert!(is_line("Well met."));
    assert!(is_line(" "));
    assert!(is_line("{gold}"));
    assert!(is_line(&"x".repeat(126)));
    assert!(is_line(&"é".repeat(126)));
    assert!(!is_line(""));
    assert!(!is_line(&"x".repeat(127)));
    assert!(!is_line("two\nlines"));
    assert!(!is_line("a\tb"));
    assert!(!is_line("\u{7f}"));
    assert!(!is_line("\u{85}"));
}

// covers: TWN-PUZ-002
#[test]
fn a_puzzle_s_edge_is_the_original_s_picture_by_the_tile_s_place_beside_the_map() {
    let frame = |x, y| game::PuzzleEdge::frame(x, y, 36);
    assert_eq!(
        [(-1, -1), (36, -1), (36, 36), (-1, 36)].map(|(x, y)| frame(x, y)),
        [16, 17, 18, 19]
    );
    assert_eq!((frame(0, -1), frame(35, -1)), (20, 23));
    assert_eq!((frame(36, 1), frame(36, 35)), (25, 27));
    assert_eq!((frame(2, 36), frame(33, 36)), (30, 29));
    assert_eq!((frame(-1, 3), frame(-1, 4)), (35, 32));
    // Further out by both coordinates, the negative ones from 3 down.
    assert_eq!((frame(-2, -1), frame(-3, 5), frame(40, 38)), (14, 5, 8));
}
