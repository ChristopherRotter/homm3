//! Tests of the wire types, the codec and the mapping (E16 M1 T1), the connection and the session
//! core (M1 T2), the lobby (M2 T1), the decoder under mutated frames (M2 T5d), the ladders' queues
//! (M4 T2), the server's card (M6 T2), lists of servers (M6 T5), the whole game's wire (M5 T2), its
//! commands and rejections (M5 T3a), its events (M5 T3b), its seats (M5 T8a), its resends, pause
//! and restore with seats (M5 T8b), its computer (M5 T10), its queries (M5 T11); the record's
//! reader (E24 M5 T2c); a game in setup (E24 M8 T7b1).

mod card;
mod codec;
mod connection;
mod game;
mod game_auto;
mod game_bounds;
mod game_chat;
mod game_clock;
mod game_command;
mod game_computer;
mod game_end;
mod game_event;
mod game_fold;
mod game_leave;
mod game_limits;
mod game_loaded;
mod game_manifest;
mod game_mutation;
mod game_pictures;
mod game_players;
mod game_presence;
mod game_query;
mod game_resume;
mod game_saving;
mod game_screens;
mod game_seats;
mod game_session;
mod game_texts;
mod game_trade;
mod game_walking;
mod game_watch;
mod game_word;
mod game_world;
mod ladder;
mod list;
mod lobby;
mod mapping;
mod mutation;
mod record;
mod session;
mod setup;
mod setup_load;
mod upload;
mod wire;

use h3_battle::{BattleSetup, BattleState};
use h3_content_battle::BattleRuleset;

/// A stand-in for the server's key (E16 M6 T1): its signature folds the message into 64 bytes, so
/// a test sees which bytes were signed.
#[derive(Debug)]
struct Fold;

impl crate::connection::Signer for Fold {
    fn key(&self) -> [u8; 32] {
        [0x5a; 32]
    }

    fn sign(&self, message: &[u8]) -> [u8; 64] {
        let mut out = [0u8; 64];
        for (i, b) in message.iter().enumerate() {
            out[i % 64] = out[i % 64].rotate_left(3) ^ b;
        }
        out
    }
}

/// The synthetic `full` scenario: seven stacks a side, both led by casting heroes.
fn full() -> (BattleRuleset, BattleSetup) {
    h3_pack_battle::synthetic(h3_pack_battle::SYNTHETIC_FULL).unwrap()
}

/// A battle of the `full` scenario.
fn battle() -> (BattleRuleset, BattleState) {
    let (ruleset, setup) = full();
    let state = BattleState::new(&ruleset, &setup, 7).unwrap();
    (ruleset, state)
}
