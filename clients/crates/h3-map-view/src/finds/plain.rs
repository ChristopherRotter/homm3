//! The visits whose box is its text alone (E24 L1, `docs/epics/E24-design-last.md` §9.16): a
//! Prison's prisoner freed or not, a Whirlpool's losses, a teleporter that leads nowhere; since E24 L9b
//! (§9.96) a Keymaster's Tent's key, a border closed.

/// A Prison's class (`visit_prison` 0x4A3EB0).
pub const PRISON: u32 = 62;
/// A Whirlpool's (`visit_object`'s case 111, `whirlpool_losses` 0x4ACAA0).
pub const WHIRLPOOL: u32 = 111;
/// A one-way monolith's exit's (its case 44, 0x4A9538).
pub const EXIT: u32 = 44;
/// A Subterranean Gate's (its case 103, 0x4AA35E).
pub const GATE: u32 = 103;

/// A box of its text alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plain {
    /// A Prison's prisoner freed (ADVEVENT 102): the Prison is taken, the hero comes out
    /// ([`crate::timeline::Took::freed`]).
    Freed,
    /// The visitor's owner has eight heroes on the map (ADVEVENT 103): nothing.
    Crowded,
    /// The prisoner is gone (ADVEVENT 104: a campaign's alone): the Prison is taken.
    Deserted,
    /// A Whirlpool took of the weakest stack (ADVEVENT 168).
    Whirlpool,
    /// A one-way monolith's exit entered (ADVEVENT 70).
    Exit,
    /// A Subterranean Gate without a pair (ADVEVENT 153).
    Gate,
    /// A Keymaster's Tent gave its key (ADVEVENT 19: `visit_object`'s case 10).
    Key,
    /// A Keymaster's Tent whose key the visitor's owner holds (ADVEVENT 20).
    KeyHeld,
    /// A Border Guard or a Border Gate whose key the visitor's owner does not hold (ADVEVENT 18:
    /// cases 9 and 212).
    Locked,
}

/// The boxes' texts (`clients/text/keys.toml`), in [`Plain`]'s order.
pub const KEYS: [&str; 9] = [
    "map.find.prison",
    "map.find.prison-crowded",
    "map.find.prison-deserted",
    "map.find.whirlpool",
    "map.find.monolith-exit",
    "map.find.gate-alone",
    "map.find.key",
    "map.find.key-held",
    "map.find.border-closed",
];

impl Plain {
    /// Its text's key.
    #[must_use]
    pub const fn key(self) -> &'static str {
        KEYS[self as usize]
    }

    /// Whether its object is taken off the map with the visit.
    #[must_use]
    pub const fn taken(self) -> bool {
        matches!(self, Self::Freed | Self::Deserted)
    }
}
