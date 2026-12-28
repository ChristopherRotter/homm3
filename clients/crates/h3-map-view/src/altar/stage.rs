//! What an Altar of Sacrifice's window holds of its hero while it is open (E24 M6 T6f, design-m6
//! §6.43): the artifacts on the altar's 22 places and the cursor, and the hero without them. The
//! original takes each off the hero (`hero_remove_artifact` 0x4E2BD0,
//! `hero_remove_backpack_artifact` 0x4E2D50) and gives it back at Done; the engine takes them only
//! at a sacrifice, named by their places there (`AltarAnswer::Artifacts`; A-48 fixed: nothing lies
//! on an altar between commands). [`Stage`] keeps the engine's hero as it is and where the window
//! holds each of its artifacts, each named by its place in the engine; every rule it asks is the
//! hero model's (`h3_heroes`: [`takes`], [`first_position`], [`check_change`], [`move_changes`]).
//!
//! What the hero was left with is the original's too: an artifact put on another position or into
//! the backpack stays there after Done, one given back to the backpack goes to its end.
//! [`Stage::moves`] gives the engine's moves that make its hero so once the Altar is left.

use alloc::vec::Vec;

use h3_content::{ArtifactTypeId, Ruleset};
use h3_heroes::{
    ArtifactInstance, ArtifactMove, ArtifactPlace, HeroChange, HeroDetails, Position, apply_change,
    check_change, first_position, move_changes, takes,
};

/// The altar's places (`altar_slot_row_counts` 0x6412E8: 5, 5, 5, 5, 2).
pub const PLACES: usize = 22;

/// The worn positions `altar_all_to_altar` 0x564340 takes, in its order (the original's 0 to 15:
/// the Ballista, the Ammo Cart and the First Aid Tent among them; not the Catapult 16, the book
/// 17 nor SoD's fifth misc position 18).
pub const ALL_WORN: usize = 16;

/// An artifact taken off the hero (the original's 16-byte record, `altar_artifact_entry`
/// 0x55FC30).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Taken {
    /// Its place in the engine's hero.
    pub from: ArtifactPlace,
    /// The worn position (the original's order) it was last taken off, none for the backpack
    /// (the record's 19).
    pub at: Option<usize>,
}

/// Why the backpack refuses the artifact on the cursor (`backpack_refusal_text` 0x4E2ED0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Its 64 places are full (GENRLTXT 153).
    Full,
    /// It carries no such thing: a war machine (GENRLTXT 154 with its name).
    Large,
}

/// The hero's artifacts as the window holds them: the engine's hero, the engine's position of each
/// of the original's worn positions, the places of the engine's hero whose artifacts the hero now
/// wears (by the engine's position) and carries, those on the altar and the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stage {
    hero: HeroDetails,
    positions: Vec<usize>,
    worn: Vec<Option<ArtifactPlace>>,
    bag: Vec<ArtifactPlace>,
    altar: [Option<Taken>; PLACES],
    held: Option<Taken>,
    /// The backpack's place the cursor's artifact was picked up from; none for any other.
    picked: Option<usize>,
}

/// The artifact at `place` of `hero`.
fn at(hero: &HeroDetails, place: ArtifactPlace) -> Option<ArtifactInstance> {
    match place {
        ArtifactPlace::Worn(p) => hero.worn.get(p.0).copied().flatten(),
        ArtifactPlace::Backpack(i) => hero.backpack.get(i).copied(),
    }
}

/// The places of `hero`'s artifacts as it holds them: the worn ones by position, the backpack's.
fn places(hero: &HeroDetails) -> (Vec<Option<ArtifactPlace>>, Vec<ArtifactPlace>) {
    let worn = (hero.worn.iter().enumerate())
        .map(|(p, a)| a.map(|_| ArtifactPlace::Worn(Position(p))))
        .collect();
    let bag = (0..hero.backpack.len())
        .map(ArtifactPlace::Backpack)
        .collect();
    (worn, bag)
}

impl Stage {
    /// The engine's `hero` as the window opens on it, `positions` the engine's position of each of
    /// the original's worn positions (`crate::hero::engine_worn`).
    #[must_use]
    pub fn new(hero: HeroDetails, positions: Vec<usize>) -> Self {
        let (worn, bag) = places(&hero);
        Self {
            hero,
            positions,
            worn,
            bag,
            altar: [None; PLACES],
            held: None,
            picked: None,
        }
    }

    /// The engine's hero.
    #[must_use]
    pub const fn hero(&self) -> &HeroDetails {
        &self.hero
    }

    /// The worn positions shown (19 in SoD, 18 before).
    #[must_use]
    pub fn positions(&self) -> usize {
        self.positions.len()
    }

    /// The artifact at `place` of the engine's hero.
    #[must_use]
    pub fn artifact(&self, place: ArtifactPlace) -> Option<ArtifactInstance> {
        at(&self.hero, place)
    }

    /// The place in the engine of what the hero wears at the original's position `p`.
    #[must_use]
    pub fn worn(&self, p: usize) -> Option<ArtifactPlace> {
        self.worn.get(*self.positions.get(p)?).copied().flatten()
    }

    /// The places in the engine of what the hero carries, in the backpack's order.
    #[must_use]
    pub fn bag(&self) -> &[ArtifactPlace] {
        &self.bag
    }

    /// What lies on the altar's place `k`.
    #[must_use]
    pub fn placed(&self, k: usize) -> Option<Taken> {
        self.altar.get(k).copied().flatten()
    }

    /// What the cursor holds.
    #[must_use]
    pub const fn held(&self) -> Option<Taken> {
        self.held
    }

    /// The places in the engine of everything taken: the altar's in order, then the cursor's.
    pub fn taken(&self) -> impl Iterator<Item = ArtifactPlace> + '_ {
        (self.altar.iter())
            .chain([&self.held])
            .flatten()
            .map(|t| t.from)
    }

    /// The artifacts the hero wears otherwise than in the engine, each once by its engine's place:
    /// the engine's position it is on in the window, or none for one the engine has it wear and the
    /// window does not (on the altar, the cursor or in the backpack).
    #[must_use]
    pub fn moved(&self) -> Vec<(ArtifactPlace, Option<usize>)> {
        let own = |q: usize| ArtifactPlace::Worn(Position(q));
        let on = (self.worn.iter().enumerate())
            .filter_map(|(q, place)| place.filter(|&p| p != own(q)).map(|p| (p, Some(q))));
        let off = (self.hero.worn.iter().enumerate())
            .filter(|(q, worn)| worn.is_some() && !self.worn.contains(&Some(own(*q))))
            .map(|(q, _)| (own(q), None));
        on.chain(off).collect()
    }

    /// The hero as the window leaves it: its worn artifacts and backpack without what is taken.
    #[must_use]
    pub fn left(&self) -> HeroDetails {
        let item = |place: ArtifactPlace| at(&self.hero, place);
        HeroDetails {
            worn: self.worn.iter().map(|p| p.and_then(item)).collect(),
            backpack: self.bag.iter().copied().filter_map(item).collect(),
            ..self.hero.clone()
        }
    }

    /// The type of the artifact at `place` of the engine's hero.
    fn kind(&self, place: ArtifactPlace) -> Option<ArtifactTypeId> {
        at(&self.hero, place).map(|a| a.artifact)
    }

    /// Whether the original's position `p` takes the artifact of the engine's `place`, its own
    /// artifact gone (`hero_can_replace_artifact` 0x4E2840).
    fn fits(&self, rules: &Ruleset, place: ArtifactPlace, p: usize) -> bool {
        let (Some(&q), Some(artifact)) = (self.positions.get(p), self.kind(place)) else {
            return false;
        };
        let mut worn = self.left().worn;
        worn.get_mut(q).into_iter().for_each(|a| *a = None);
        takes(&worn, rules, artifact, Position(q))
    }

    /// Whether the original's position `p` takes the cursor's artifact (lit: `altar_worn_show`
    /// 0x562840); not without one.
    #[must_use]
    pub fn lit(&self, rules: &Ruleset, p: usize) -> bool {
        (self.held).is_some_and(|t| self.fits(rules, t.from, p))
    }

    /// The artifact worn at the original's position `p` taken onto the empty cursor.
    pub fn take_worn(&mut self, p: usize) {
        let place = (self.positions.get(p))
            .and_then(|&q| self.worn.get_mut(q))
            .and_then(Option::take);
        self.held = place.map(|from| Taken { from, at: Some(p) });
        self.picked = None;
    }

    /// The backpack's artifact `i` taken onto the empty cursor, the later ones moved up.
    pub fn take_carried(&mut self, i: usize) {
        if i < self.bag.len() {
            let from = self.bag.remove(i);
            self.held = Some(Taken { from, at: None });
            self.picked = Some(i);
        }
    }

    /// The cursor's artifact put on the original's position `p` that takes it, the one worn there
    /// onto the cursor in turn.
    pub fn wear(&mut self, p: usize) {
        let put = self.held.take().map(|t| t.from);
        self.take_worn(p);
        (self.positions.get(p).copied())
            .and_then(|q| self.worn.get_mut(q))
            .into_iter()
            .for_each(|w| *w = put);
    }

    /// The cursor's artifact put into the backpack at `i` (its end past it:
    /// `hero_give_backpack_artifact` 0x4E2F90), or why it is refused, still held.
    ///
    /// # Errors
    /// The backpack full, or an artifact it does not carry.
    pub fn carry(&mut self, rules: &Ruleset, i: usize) -> Result<(), Refused> {
        let Some(held) = self.held else {
            return Ok(());
        };
        let i = i.min(self.bag.len());
        self.carries(rules, held.from, i)?;
        self.bag.insert(i, held.from);
        self.held = None;
        Ok(())
    }

    /// Whether the hero as it is left carries the artifact of `place` at `i` of its backpack.
    fn carries(&self, rules: &Ruleset, place: ArtifactPlace, i: usize) -> Result<(), Refused> {
        let most = rules
            .hero_params()
            .map_or(0, |params| usize::from(params.backpack));
        if self.bag.len() >= most {
            return Err(Refused::Full);
        }
        let at = ArtifactPlace::Backpack(i);
        (self.artifact(place))
            .map(|artifact| HeroChange::PlaceArtifact { artifact, at })
            .and_then(|change| check_change(&self.left(), rules, change).ok())
            .ok_or(Refused::Large)
    }

    /// The altar's place `k` pressed (`altar_place_click` 0x563A80): its artifact and the
    /// cursor's exchanged.
    pub fn exchange(&mut self, k: usize) {
        if let Some(place) = self.altar.get_mut(k) {
            core::mem::swap(place, &mut self.held);
            self.picked = None;
        }
    }

    /// `taken` put on the altar's first free place; whether there was one.
    fn lay(&mut self, taken: Taken) -> bool {
        let free = self.altar.iter_mut().find(|place| place.is_none());
        let found = free.is_some();
        free.into_iter().for_each(|place| *place = Some(taken));
        found
    }

    /// The backpack's artifacts in order onto the altar's free places until either ends
    /// (`altar_backpack_to_altar` 0x564060).
    pub fn lay_carried(&mut self) {
        while let Some(&from) = self.bag.first() {
            if !self.lay(Taken { from, at: None }) {
                return;
            }
            self.bag.remove(0);
        }
    }

    /// The worn artifacts of the original's positions 0 to 15, then the backpack's, onto the
    /// altar's free places until they end (`altar_all_to_altar` 0x564340).
    pub fn lay_all(&mut self) {
        for p in 0..ALL_WORN {
            let Some(from) = self.worn(p) else {
                continue;
            };
            if !self.lay(Taken { from, at: Some(p) }) {
                return;
            }
            let q = self.positions.get(p).copied();
            (q.and_then(|q| self.worn.get_mut(q)))
                .into_iter()
                .for_each(|w| *w = None);
        }
        self.lay_carried();
    }

    /// Whether the hero wears anything [`Self::lay_all`] lays (the original's positions 0 to 15).
    #[must_use]
    pub fn wears(&self) -> bool {
        (0..ALL_WORN).any(|p| self.worn(p).is_some())
    }

    /// The backpack turned: its first artifact last (`right`: `hero_backpack_first_last`
    /// 0x4DBE10), else its last first (0x4DBDB0).
    pub fn turn(&mut self, right: bool) {
        if self.bag.is_empty() {
            return;
        }
        if right {
            self.bag.rotate_left(1);
        } else {
            self.bag.rotate_right(1);
        }
    }

    /// The cursor's artifact, if it was picked up from the backpack, put back at its place there
    /// (play's, before [`Self::give_back`]: the user, 2026-12-22, MCL-Q211's principle, nothing
    /// changes before a drop; the original puts it at the backpack's end). One picked up off a
    /// worn position goes back there by the give-back itself.
    pub fn put_back(&mut self) {
        if let Some(i) = self.picked.take()
            && let Some(held) = self.held.take()
        {
            self.bag.insert(i.min(self.bag.len()), held.from);
        }
    }

    /// Everything taken given back to the hero (`altar_done` 0x564A80, the screens' buttons
    /// 0x564910 and 0x564E70): the altar's in order, then the cursor's, each to the position it was
    /// taken off, else the first that takes it, else the backpack's end.
    pub fn give_back(&mut self, rules: &Ruleset) {
        let taken: Vec<Taken> = (self.altar.iter_mut().chain([&mut self.held]))
            .filter_map(Option::take)
            .collect();
        for t in taken {
            let own = (t.at)
                .filter(|&p| self.worn(p).is_none() && self.fits(rules, t.from, p))
                .and_then(|p| self.positions.get(p).copied());
            let any = || {
                (self.kind(t.from))
                    .and_then(|artifact| first_position(&self.left(), rules, artifact))
                    .map(|p| p.0)
            };
            let carried = || self.carries(rules, t.from, self.bag.len()).is_ok();
            let to = match t.at {
                Some(_) => own.or_else(any),
                None if carried() => None,
                None => any(),
            };
            match to.and_then(|q| self.worn.get_mut(q)) {
                Some(worn) => *worn = Some(t.from),
                None => self.bag.push(t.from),
            }
        }
    }

    /// The engine's `hero` after it sacrificed what was taken: it is gone, the rest stays where
    /// the window had it. A hero that holds other artifacts than those left is shown as it is.
    pub fn sacrificed(&mut self, hero: HeroDetails) {
        let gone: Vec<ArtifactPlace> = self.taken().collect();
        self.altar = [None; PLACES];
        self.held = None;
        // The engine's backpack closed up over what is gone.
        let kept = |place: ArtifactPlace| match place {
            ArtifactPlace::Worn(_) => place,
            ArtifactPlace::Backpack(i) => {
                let before = |g: &&ArtifactPlace| matches!(g, ArtifactPlace::Backpack(j) if *j < i);
                ArtifactPlace::Backpack(i - gone.iter().filter(before).count())
            }
        };
        for place in self.worn.iter_mut().flatten().chain(&mut self.bag) {
            *place = kept(*place);
        }
        self.renewed(hero);
    }

    /// The engine's `hero` again (its level-ups, its skills): the artifacts where the window has
    /// them, or as the engine has them when it holds others.
    pub fn renewed(&mut self, hero: HeroDetails) {
        self.hero = hero;
        let (worn, bag) = places(&self.hero);
        let mut own: Vec<ArtifactPlace> = worn.iter().flatten().chain(&bag).copied().collect();
        let mut here: Vec<ArtifactPlace> = (self.worn.iter().flatten().chain(&self.bag))
            .copied()
            .chain(self.taken())
            .collect();
        for places in [&mut own, &mut here] {
            places.sort_unstable_by_key(|place| match *place {
                ArtifactPlace::Worn(p) => (false, p.0),
                ArtifactPlace::Backpack(i) => (true, i),
            });
        }
        if here != own {
            self.worn = worn;
            self.bag = bag;
            self.altar = [None; PLACES];
            self.held = None;
        }
    }

    /// The engine's moves, in order, that leave its hero as the window leaves it once everything
    /// is given back ([`Self::give_back`]): each artifact worn elsewhere to its position, the
    /// others off, then the backpack's order. A move the hero model refuses is left out (its
    /// artifact stays where the engine has it).
    #[must_use]
    pub fn moves(&self, rules: &Ruleset) -> Vec<(ArtifactPlace, ArtifactPlace)> {
        let (worn, bag) = places(&self.hero);
        let mut track = Track {
            hero: self.hero.clone(),
            worn,
            bag,
            moves: Vec::new(),
        };
        loop {
            let before = track.moves.len();
            for (q, &wanted) in self.worn.iter().enumerate() {
                if track.worn.get(q).copied().flatten() == wanted {
                    continue;
                }
                let here = ArtifactPlace::Worn(Position(q));
                match wanted {
                    Some(place) => track.go(rules, place, here),
                    None => {
                        let end = ArtifactPlace::Backpack(track.bag.len());
                        track.shift(rules, here, end);
                    }
                }
            }
            if track.moves.len() == before {
                break;
            }
        }
        for (i, &wanted) in self.bag.iter().enumerate() {
            if track.bag.get(i) != Some(&wanted) {
                track.go(rules, wanted, ArtifactPlace::Backpack(i));
            }
        }
        track.moves
    }
}

/// The engine's hero while [`Stage::moves`] walks it: where it holds each artifact of the hero it
/// began with.
struct Track {
    hero: HeroDetails,
    worn: Vec<Option<ArtifactPlace>>,
    bag: Vec<ArtifactPlace>,
    moves: Vec<(ArtifactPlace, ArtifactPlace)>,
}

impl Track {
    /// The artifact that was at `place` moved to `to`, if the hero model takes it.
    fn go(&mut self, rules: &Ruleset, place: ArtifactPlace, to: ArtifactPlace) {
        let worn = (self.worn.iter().position(|&w| w == Some(place)))
            .map(|q| ArtifactPlace::Worn(Position(q)));
        let carried = || (self.bag.iter().position(|&b| b == place)).map(ArtifactPlace::Backpack);
        let from = worn.or_else(carried);
        from.into_iter()
            .for_each(|from| self.shift(rules, from, to));
    }

    /// The artifact at `from` moved to `to` (HER-ART-005: the target's goes back to `from`), if
    /// the hero model takes it.
    fn shift(&mut self, rules: &Ruleset, from: ArtifactPlace, to: ArtifactPlace) {
        let wanted = ArtifactMove { from, to };
        let Ok(changes) = move_changes(&self.hero, None, rules, wanted) else {
            return;
        };
        for change in changes.from {
            apply_change(&mut self.hero, rules, change);
        }
        let moving = self.off(from);
        let displaced = match to {
            ArtifactPlace::Worn(_) => self.off(to),
            ArtifactPlace::Backpack(_) => None,
        };
        self.on(to, moving);
        self.on(from, displaced);
        self.moves.push((from, to));
    }

    /// What `place` holds, taken off it.
    fn off(&mut self, place: ArtifactPlace) -> Option<ArtifactPlace> {
        match place {
            ArtifactPlace::Worn(p) => self.worn.get_mut(p.0).and_then(Option::take),
            ArtifactPlace::Backpack(i) => (i < self.bag.len()).then(|| self.bag.remove(i)),
        }
    }

    /// `what`, if anything, put on `place`.
    fn on(&mut self, place: ArtifactPlace, what: Option<ArtifactPlace>) {
        let Some(what) = what else {
            return;
        };
        match place {
            ArtifactPlace::Worn(p) => {
                (self.worn.get_mut(p.0).into_iter()).for_each(|w| *w = Some(what));
            }
            ArtifactPlace::Backpack(i) => self.bag.insert(i.min(self.bag.len()), what),
        }
    }
}
