//! The map generation context's generated map (`h3_rmg::GeneratedMap`) to the [`writer`]'s input,
//! so that the writer gives the original generator's uncompressed `.h3m` byte for byte (ADR-0029
//! point 2; E14 increment 7, T7c). The rmg lane's path (`lanes.toml`): its rules are the
//! generator's writer (`RMG-WRT-*`, `docs/rules/catalog/rmg.toml`).
//!
//! [`writer`]: crate::writer
