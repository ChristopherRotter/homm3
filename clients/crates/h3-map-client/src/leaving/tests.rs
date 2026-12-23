//! The seats kept in their file, and a session's close (E24 M8 T8b).

use h3_protocol::wire::{GoodbyeReason, Refusal};

use super::{Seat, Seats, lost};
use crate::play::End;
use crate::remote::Gone;

fn seat(game: u32, player: u8, token: &str) -> Seat {
    Seat {
        address: "ws://h:1".to_owned(),
        game,
        player,
        token: token.to_owned(),
        name: "tester".to_owned(),
    }
}

#[test]
fn seats_are_kept_replaced_and_forgotten() {
    let dir = std::env::temp_dir().join(format!("h3-map-client-seats-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let seats = Seats::beside(&dir.join("pins.txt"));
    assert_eq!(seats, Seats::at(dir.join("seats.toml")));
    assert_eq!(seats.read().unwrap(), []);
    let mut odd = seat(9, 7, "t\"o\\k");
    odd.name = "a \t \u{7f} Ä".to_owned();
    seats.keep(odd.clone()).unwrap();
    assert_eq!(seats.read().unwrap(), [odd]);
    seats.forget("ws://h:1", 9, 7).unwrap();
    seats.keep(seat(1, 0, "a")).unwrap();
    seats.keep(seat(1, 1, "b")).unwrap();
    seats.keep(seat(1, 0, "c")).unwrap();
    assert_eq!(seats.read().unwrap(), [seat(1, 1, "b"), seat(1, 0, "c")]);
    let token = |game, player| seats.token("ws://h:1", game, player).unwrap();
    assert_eq!(token(1, 0).as_deref(), Some("c"));
    assert_eq!((token(2, 0), token(1, 2)), (None, None));
    assert_eq!(seats.token("ws://h:2", 1, 0).unwrap(), None);
    seats.forget("ws://h:1", 1, 0).unwrap();
    seats.forget("ws://h:1", 5, 0).unwrap();
    assert_eq!(seats.read().unwrap(), [seat(1, 1, "b")]);
    // The token is no part of what a line may show; the file is its owner's alone.
    assert!(!format!("{:?}", seat(1, 1, "secret")).contains("secret"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(dir.join("seats.toml"))
            .unwrap()
            .permissions();
        assert_eq!(mode.mode() & 0o777, 0o600);
    }
    // A file that is no seats' names itself, its text never.
    std::fs::write(dir.join("seats.toml"), "token = \"secret\"\n").unwrap();
    let why = seats.read().unwrap_err();
    assert!(
        why.contains("seats.toml") && !why.contains("secret"),
        "{why}"
    );
    assert!(seats.keep(seat(1, 0, "a")).is_err() && seats.forget("a", 1, 0).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_seat_s_token_is_forgotten_once_it_takes_nothing() {
    let refused = |r| Some(Gone::Refused(r));
    for gone in [
        Some(Gone::HandedOver),
        Some(Gone::Void),
        refused(Refusal::NoSuchGame),
        refused(Refusal::HandedOver),
    ] {
        assert!(lost(None, gone.as_ref(), false), "{gone:?}");
    }
    for gone in [
        None,
        Some(Gone::Closed(GoodbyeReason::Paused)),
        Some(Gone::Replaced),
        Some(Gone::Fault),
    ] {
        assert!(
            !lost(Some(&End::MainMenu), gone.as_ref(), false),
            "{gone:?}"
        );
        assert!(lost(None, gone.as_ref(), true));
        assert!(lost(
            Some(&End::Eliminated { day: 3 }),
            gone.as_ref(),
            false
        ));
    }
}
