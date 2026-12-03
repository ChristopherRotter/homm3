//! A game on each generated map (E14 T7d1): the written map read and imported as any map file
//! (`h3_map::read`, `h3_map::import`: the untrusted input's checks, no generated-map path into the
//! setup, ADR-0029 point 2) and a game built on it with the original packs' rules.

use std::sync::{Arc, LazyLock};

use h3_game::{GameRuleset, GameState};

/// The original packs' game rules in `faithful`: the adventure, battle and town parts on one core.
static GAME: LazyLock<GameRuleset> = LazyLock::new(|| {
    let profile = "base:faithful";
    let (core, adventure) =
        h3_pack_adventure::compile(&h3_pack_adventure::ORIGINAL_PACKS, profile).unwrap();
    let battle = h3_pack_battle::compile(
        &[
            h3_pack_battle::BASE_PACK,
            h3_pack_battle::AB_PACK,
            h3_pack_battle::SOD_PACK,
        ],
        profile,
    )
    .unwrap();
    let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS, profile).unwrap();
    GameRuleset::new(
        Arc::new(core),
        Arc::new(adventure),
        Arc::new(battle),
        Arc::new(towns),
    )
    .unwrap()
});

/// What a game built on a written map starts with.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Started {
    /// The players seated.
    pub(super) players: usize,
    /// The players' main towns, each generating its player's hero: the hero stands on the
    /// town's entrance as its visitor (TWN-SET-009).
    pub(super) main_towns: usize,
    /// The main towns that stay neutral (RMG-QUIRK-23): the player starts without a town.
    pub(super) neutral: usize,
}

/// A game built with `seed` on `bytes`, case `id`'s uncompressed written map, taken as a map file
/// is: the bytes gzipped as the writer's file, read and imported, the setup built; then what it
/// starts with, each main town checked.
pub(super) fn game_on(id: &str, bytes: &[u8], seed: u64) -> Started {
    let file = h3_map::writer::gzip(bytes);
    let raw = h3_map::read(&file, &h3_map::Limits::default())
        .unwrap_or_else(|e| panic!("{id}: read: {e}"));
    let setup = h3_map::import(&raw, &GAME).unwrap_or_else(|e| panic!("{id}: import: {e}"));
    let game = GameState::new(&GAME, &setup, seed).unwrap_or_else(|e| panic!("{id}: setup: {e}"));
    let adventure = game.adventure();
    let map = adventure.map();
    let mut started = Started {
        players: setup.players.len(),
        ..Started::default()
    };
    for (index, player) in setup.players.iter().enumerate() {
        let Some(main) = player.start.main_town else {
            continue;
        };
        assert!(main.generates_hero, "{id}: player {index}");
        let entrance = map.town_entrance(main.town);
        let hero = adventure
            .town_visitor(main.town)
            .and_then(|hero| adventure.hero(hero))
            .unwrap_or_else(|| panic!("{id}: player {index}'s main town has no visitor"));
        assert_eq!(
            (hero.owner.index(), Some(hero.pos)),
            (index, entrance),
            "{id}"
        );
        let owner = map
            .town_object(main.town)
            .and_then(|object| adventure.owner(object));
        match owner {
            Some(owner) => assert_eq!(owner.index(), index, "{id}"),
            None => started.neutral += 1,
        }
        started.main_towns += 1;
    }
    started
}
