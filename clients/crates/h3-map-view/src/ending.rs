//! What a player is told of the eliminations and of the game's end (E24 M8 T8b,
//! `docs/epics/E24-design-m8.md` §8.49, §8.50 steps b3 and b4, *provisional*;
//! `docs/epics/E27-design.md` §5.1, §5.2: `scenario_condition_met` 0x4F2CE0,
//! `scenario_victory_test` 0x4F15E0, `scenario_loss_test` 0x4F2960): pure, from the events a seat
//! was told and its view; the host lays the boxes out and shows them over the map
//! ([`crate::replay::Replay::say_box`]).
//!
//! - **The eliminations** ([`Standing`], [`Fact`], [`Words::fact`]): the viewer's last town lost
//!   (GENRLTXT 7, only while its turn runs: `ADV-QUIRK-59`), a player out of the game (96 to
//!   itself, 6 or 9 to the others; a hot seat's human banished by the days reads 9 with its own
//!   name: `ADV-QUIRK-60`). Each player's once on a machine: a hot seat's humans share it.
//!   The days left at the viewer's turn's start (ArrayTxt 128, 129) are the turn's own
//!   ([`crate::timeline::NextTurn::days`]).
//! - **A gift of resources** ([`Fact::Sent`], [`Words::boxes`]; E24 M6 T9, `docs/epics/
//!   E24-design-m6.md` §6.60): over a server what any player sent the viewer, each resource in a box
//!   of its own that closes by itself after 15 s; on one machine a computer's alone, all it sent at
//!   a time in one box until its OK.
//! - **A computer ally's request for resources** ([`Fact::Asked`]; E24 L5b, `docs/epics/
//!   E24-design-last.md` §9.117), the same way: each its own box over a server, all of a time in one
//!   on one machine, which closes by itself only while the turns are timed.
//! - **The end** ([`Words::end`]): what the viewer is told once the game is over, and whether it
//!   won: a conquest's 660 to the winning team; a goal's own text to the player who met it (a hot
//!   seat: to any viewer, won or lost), a network game's to the others, which names the winners
//!   ([`Words::team`]); a special loss's to the losing team; the time's to all. The beaten of a
//!   conquest were told their defeat before.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{
    DefeatReason, EndReason, GameEvent, GameObservation, GameResult, Goal, Loss, Victory,
};
use h3_ui::text::{Args, Catalogue};

use crate::finds::{CREST, Told};

/// How long another player's elimination shows in a network game before its box closes by itself,
/// ms (`scenario_condition_met`'s timeout of a network game's box, E27 design §5.1).
pub const VANQUISHED_MS: u32 = 5_000;

/// How long a gift told by a server shows before its box closes by itself, ms (`network_gift_received`
/// 0x406D19).
pub const GIFT_MS: u32 = 15_000;

/// The string catalogue's keys the boxes show (`clients/text/keys.toml`): the eliminations', the
/// conquest's, the losses', then each goal's by its code;
/// a server's game lost; a gift's; a computer ally's request's.
pub const KEYS: [&str; 57] = [
    "map.end.vanquished",
    "map.end.banished",
    "map.end.eliminated",
    "map.end.conquest",
    "map.end.beaten",
    "map.end.town-lost",
    "map.end.hero-lost",
    "map.end.ally-hero-lost",
    "map.end.time-out",
    "map.end.artifact.won",
    "map.end.artifact.ally",
    "map.end.artifact.lost",
    "map.end.artifact.one",
    "map.end.artifact.several",
    "map.end.creatures.won",
    "map.end.creatures.lost",
    "map.end.creatures.one",
    "map.end.creatures.several",
    "map.end.resources.won",
    "map.end.resources.lost",
    "map.end.resources.one",
    "map.end.resources.several",
    "map.end.upgrade.won",
    "map.end.upgrade.ally",
    "map.end.upgrade.lost",
    "map.end.upgrade.one",
    "map.end.upgrade.several",
    "map.end.grail.won",
    "map.end.grail.ally",
    "map.end.grail.lost",
    "map.end.grail.one",
    "map.end.grail.several",
    "map.end.hero.won",
    "map.end.capture.won",
    "map.end.capture.lost",
    "map.end.monster.won",
    "map.end.monster.ally",
    "map.end.monster.lost",
    "map.end.monster.one",
    "map.end.monster.several",
    "map.end.dwellings.won",
    "map.end.dwellings.lost",
    "map.end.dwellings.one",
    "map.end.dwellings.several",
    "map.end.mines.won",
    "map.end.mines.lost",
    "map.end.mines.one",
    "map.end.mines.several",
    "map.end.transport.won",
    "map.end.transport.ally",
    "map.end.transport.lost",
    "map.end.transport.one",
    "map.end.transport.several",
    "map.gone.lost",
    "map.gift.sent",
    "map.gift.asked",
    "map.gift.asked-several",
];

/// Something a view's player is told of a player's standing, or of what a player sent it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fact {
    /// The viewer lost its last town in its own turn, or ended a turn without one: the days it
    /// has begin. `ended`: found as its turn ended (the box shows before the turn's change).
    TownLost {
        /// Its turn ended.
        ended: bool,
    },
    /// A player is out of the game.
    Defeated {
        /// The player.
        player: u8,
        /// Why.
        why: DefeatReason,
    },
    /// A player sent the viewer resources (ADV-MKT-004, `GameEvent::ResourceSent`; E24 M6 T9).
    Sent {
        /// The player that sent them.
        from: u8,
        /// Each resource with the amount sent, in the order they came.
        gifts: Vec<(u16, u32)>,
    },
    /// A computer ally asks the viewer for resources (ADV-MKT-009, `GameEvent::ResourceAsked`; E24
    /// L5b, design-last §9.117), beside what it sent.
    Asked {
        /// The player that asks.
        from: u8,
        /// The resources, in the order they came.
        wanted: Vec<u16>,
    },
}

/// Whose turn a seat's events are of, as they tell it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Turn {
    /// The seat's own.
    Own,
    /// The seat's own ended, no other begun yet: its end's checks.
    Ended,
    /// Another player's.
    Other,
}

/// What a machine's players were told so far of the players' standing: each player out of the
/// game once, and how far each seat's messages were looked at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Standing {
    out: BTreeSet<u8>,
    seats: BTreeMap<u8, (u32, Option<Turn>)>,
}

impl Standing {
    /// The standing known from a seat's first look: every player out of the game in `view`, and
    /// nothing of the seat of `player` before its message `n` told again.
    pub fn begin(&mut self, player: u8, n: u32, view: Option<&GameObservation>) {
        self.out
            .extend(view.into_iter().flat_map(out).map(|(p, _)| p));
        self.seats.insert(player, (n, None));
        self.turned(player, view);
    }

    /// Whose turn runs for the seat of `player` read from `view` (its messages told afresh, no
    /// event followed); unknown without a view.
    pub fn turned(&mut self, player: u8, view: Option<&GameObservation>) {
        let turn = view.map(|view| {
            let own = view.players.get(usize::from(player));
            if own.is_some_and(|p| p.acting) {
                Turn::Own
            } else {
                Turn::Other
            }
        });
        if let Some((_, of)) = self.seats.get_mut(&player) {
            *of = turn;
        }
    }

    /// The number of the last message of `player`'s seat looked at (none looked at yet: 0).
    #[must_use]
    pub fn looked(&self, player: u8) -> u32 {
        self.seats.get(&player).map_or(0, |&(n, _)| n)
    }

    /// What `events`, told the seat of `player` up to its message `n` since the last look, give its
    /// player, in order; then each player out of the game in `view` that no event told (a
    /// snapshot's: the seat was away; none looked for without a view).
    pub fn tell(
        &mut self,
        player: u8,
        n: u32,
        events: &[GameEvent],
        view: Option<&GameObservation>,
    ) -> Vec<Fact> {
        let me = player;
        let mut turn = self.seats.get(&me).and_then(|&(_, turn)| turn);
        let mut facts = Vec::new();
        for event in events {
            match *event {
                GameEvent::TurnStarted { player } if player == me => turn = Some(Turn::Own),
                GameEvent::TurnStarted { .. } => turn = Some(Turn::Other),
                GameEvent::TurnEnded { player } if player == me => turn = Some(Turn::Ended),
                GameEvent::LastTownLost { player } if player == me => {
                    let ended = turn == Some(Turn::Ended);
                    if ended || turn == Some(Turn::Own) {
                        facts.push(Fact::TownLost { ended });
                    }
                }
                GameEvent::PlayerDefeated { player, why } if self.out.insert(player) => {
                    facts.push(Fact::Defeated { player, why });
                }
                GameEvent::ResourceSent {
                    player,
                    from,
                    resource,
                    amount,
                } if player == me => {
                    let gifts = [(resource, amount)].into();
                    facts.push(Fact::Sent { from, gifts });
                }
                GameEvent::ResourceAsked {
                    player,
                    from,
                    resource,
                } if player == me => {
                    let wanted = [resource].into();
                    facts.push(Fact::Asked { from, wanted });
                }
                _ => {}
            }
        }
        for (player, why) in view.into_iter().flat_map(out) {
            if self.out.insert(player) {
                facts.push(Fact::Defeated { player, why });
            }
        }
        self.seats.insert(me, (n, turn));
        facts
    }
}

/// The players out of the game in `view`, by their places, each with why.
fn out(view: &GameObservation) -> impl Iterator<Item = (u8, DefeatReason)> + '_ {
    let players = (0..=u8::MAX).zip(&view.players);
    players.filter_map(|(k, p)| p.defeated.map(|d| (k, d.why)))
}

/// A box told over the map: its text and pictures, and how long it shows before it closes by itself
/// (none: until its OK).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The box.
    pub told: Told,
    /// Its own close, ms.
    pub ms: Option<u32>,
    /// The resources it tells of, which the resource bar takes once it closed
    /// (`network_gift_received` 0x406D30: the treasury's, then the bar's drawing).
    pub adds: [i32; 7],
    /// Whether `message_box_pictures` 0x4F7690 shows it (a gift's and a request's: up to eight
    /// pictures, the text centred), not `message_box` (three at most).
    pub listed: bool,
}

/// What the boxes' words are taken from.
#[derive(Clone, Copy)]
pub struct Words<'a> {
    /// The string catalogue.
    pub texts: &'a Catalogue,
    /// The viewer's view.
    pub view: &'a GameObservation,
    /// The viewer, by its place among the map's players.
    pub viewer: u8,
    /// Whether the game is a server's, each player on a machine of its own.
    pub online: bool,
    /// Whether its turns are timed (`turn_timer_on` 0x557A80).
    pub timed: bool,
    /// The name of the player at a place (a hot seat's typed name, else its colour's).
    pub name: &'a dyn Fn(u8) -> String,
    /// The original's number of a creature's handle.
    pub creature: &'a dyn Fn(u16) -> u16,
}

impl core::fmt::Debug for Words<'_> {
    /// Its viewer and its kind of game.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Words")
            .field("viewer", &self.viewer)
            .field("online", &self.online)
            .finish_non_exhaustive()
    }
}

impl Words<'_> {
    /// `facts` as their boxes tell them ([`Self::fact`]; E24 M6 T9): what a player sent the viewer
    /// a box for each resource over a server (`market_transfer_proc` 0x5ED610 and a computer's
    /// `ai_ally_resource_share` 0x4293F8 send each its own message 1074); on one machine nothing of
    /// a human's (it sends in a network game alone) and all a computer sent at a time in one box
    /// (0x4293E4), then all it asks for in another (0x429521; its own message 1075 each over a
    /// server, 0x429535).
    #[must_use]
    pub fn boxes(&self, facts: Vec<Fact>) -> Vec<Fact> {
        let human = |player: u8| {
            let players = &self.view.players;
            players.get(usize::from(player)).is_some_and(|p| p.human)
        };
        let mut told: Vec<Fact> = Vec::new();
        for fact in facts {
            match (&fact, told.last_mut()) {
                (Fact::Sent { from, .. }, _) if !self.online && human(*from) => continue,
                (
                    Fact::Sent { from, gifts },
                    Some(Fact::Sent {
                        from: last,
                        gifts: all,
                    }),
                ) if !self.online && from == last => {
                    all.extend(gifts);
                    continue;
                }
                (
                    Fact::Asked { from, wanted },
                    Some(Fact::Asked {
                        from: last,
                        wanted: all,
                    }),
                ) if !self.online && from == last => {
                    all.extend(wanted);
                    continue;
                }
                _ => {}
            }
            told.push(fact);
        }
        told
    }

    /// The box of `fact` (`scenario_condition_met` 0x4F2CE0): the last town's (GENRLTXT 7), a
    /// player's defeat: its own (96: in a network game whatever the reason, `network_player_
    /// eliminated` 0x556780; in a hot seat only for want of a hero and a town), another's (6, or 9
    /// when its days ran out) with its name and crest, closing by itself in a network game; a
    /// gift's (`network_gift_received` 0x406BF0: GENRLTXT 359 with the giver's name, the resources'
    /// pictures with their amounts), over a server for 15 s; a computer ally's request (GENRLTXT 360
    /// with its name and the resource's, 361 with its name for several, their pictures without a
    /// caption), over a server for 15 s (`network_gift_asked` 0x406A20), on one machine while
    /// `Words::timed` (0x429741).
    #[must_use]
    pub fn fact(&self, fact: &Fact) -> Notice {
        let named = |key: &str, player: u8| {
            let args = Args::new().text("player", &(self.name)(player));
            let colour = self.view.players.get(usize::from(player));
            Told {
                text: self.texts.text(key, &args),
                pictures: (colour.map(|p| (CREST, i32::from(p.colour))))
                    .into_iter()
                    .collect(),
            }
        };
        let own = |player: u8| player == self.viewer;
        let mut adds = [0; 7];
        let (told, ms) = match *fact {
            Fact::Sent { from, ref gifts } => {
                let args = Args::new().text("player", &(self.name)(from));
                let pictures: Vec<(u32, i32)> = (gifts.iter())
                    .map(|&(r, amount)| (r.into(), i32::try_from(amount).unwrap_or(i32::MAX)))
                    .collect();
                for (r, have) in (0..).zip(&mut adds) {
                    let of = pictures.iter().filter(|&&(resource, _)| resource == r);
                    *have = of.map(|&(_, amount)| amount).fold(0, i32::saturating_add);
                }
                let told = Told {
                    text: self.texts.text("map.gift.sent", &args),
                    pictures,
                };
                (told, self.online.then_some(GIFT_MS))
            }
            Fact::Asked { from, ref wanted } => {
                let args = Args::new().text("player", &(self.name)(from));
                let text = if let [resource] = wanted[..] {
                    let resource = self.known(&format!("resource.{resource}"), &Args::new());
                    let args = args.text("resource", &resource);
                    self.texts.text("map.gift.asked", &args)
                } else {
                    self.texts.text("map.gift.asked-several", &args)
                };
                let pictures = wanted.iter().map(|&r| (r.into(), 0)).collect();
                let closes = self.online || self.timed;
                (Told { text, pictures }, closes.then_some(GIFT_MS))
            }
            Fact::TownLost { .. } => (named("map.turn.town-lost", self.viewer), None),
            Fact::Defeated { player, why } => {
                let banished = why == DefeatReason::DaysOut;
                if own(player) && (self.online || !banished) {
                    (self.plain("map.end.eliminated", &Args::new()), None)
                } else {
                    let key = if banished {
                        "map.end.banished"
                    } else {
                        "map.end.vanquished"
                    };
                    let alone = self.online && !own(player);
                    (named(key, player), alone.then_some(VANQUISHED_MS))
                }
            }
        };
        let listed = matches!(fact, Fact::Sent { .. } | Fact::Asked { .. });
        Notice {
            told,
            ms,
            adds,
            listed,
        }
    }

    /// The end `result` as the viewer is told it: its box (none where nothing more is told) and
    /// whether the viewer won, its team the winner.
    #[must_use]
    pub fn end(&self, result: GameResult) -> (Option<Told>, bool) {
        let team = self.team_of(self.viewer);
        let won = team.is_some() && result.winner == team;
        let none = Args::new();
        let told = match result.why {
            EndReason::Conquest if won => Some(self.plain("map.end.conquest", &none)),
            // Beaten: told its defeat before, else the original's 661 (§8.49: nobody in practice).
            EndReason::Conquest => {
                let me = self.view.players.get(usize::from(self.viewer));
                (me.is_none_or(|p| p.defeated.is_none()))
                    .then(|| self.plain("map.end.beaten", &none))
            }
            EndReason::NoHumanLeft => None,
            EndReason::Goal { player, .. } => self.goal(player, won),
            EndReason::Lost { player, .. } if self.team_of(player) == team => self.loss(player),
            EndReason::Lost { .. } => None,
            EndReason::TimeOut => Some(self.plain("map.end.time-out", &none)),
        };
        (told, won)
    }

    /// The box of the scenario's special victory met by the player `met` (`scenario_victory_test`
    /// 0x4F15E0): the local text for the player who met it and in a hot seat, else the network's:
    /// a teammate's with its name where the original has a text of its own, an enemy's with the
    /// winners' names. A hero's defeat shows an enemy nothing.
    fn goal(&self, met: u8, won: bool) -> Option<Told> {
        let Victory::Special { goal, .. } = self.view.conditions.victory else {
            return None;
        };
        let args = Args::new();
        let amount = |n: u32| Args::new().number("amount", i64::from(n));
        let none = Args::new();
        // Its name in the keys, its facts, and whether the network's teammate has a text of its
        // own and its enemy the winners' names.
        let (name, args, ally, named) = match goal {
            Goal::Artifact { artifact } => {
                let artifact = self.known(&format!("artifact.{artifact}"), &none);
                ("artifact", args.text("artifact", &artifact), true, true)
            }
            Goal::Creatures { creature, count } => {
                let key = format!("creature.{}", (self.creature)(creature));
                let creature = self.known(&key, &Args::new().count(i64::from(count)));
                let args = amount(count).text("creature", &creature);
                ("creatures", args, false, true)
            }
            Goal::Resources {
                resource,
                amount: n,
            } => {
                let resource = self.known(&format!("resource.{resource}"), &none);
                let args = amount(n).text("resource", &resource);
                ("resources", args, false, true)
            }
            Goal::Upgrade { .. } => ("upgrade", args, true, true),
            Goal::Grail { .. } => ("grail", args, true, true),
            Goal::Hero { .. } if !won => return None,
            Goal::Hero { hero_type } => (
                "hero",
                args.text("hero", &self.hero(hero_type)),
                false,
                false,
            ),
            Goal::Capture { .. } => ("capture", args.text("town", &self.town()), false, false),
            Goal::Monster {} => ("monster", args, true, true),
            Goal::Dwellings {} => ("dwellings", args, false, true),
            Goal::Mines {} => ("mines", args, false, true),
            Goal::Transport { .. } => ("transport", args, true, true),
        };
        let local = !self.online || met == self.viewer;
        let (form, args) = if won && ally && !local {
            ("ally", args.text("player", &(self.name)(met)))
        } else if won {
            ("won", args)
        } else if local || !named {
            ("lost", args)
        } else {
            let (names, several) = self.team(met);
            let form = if several { "several" } else { "one" };
            (form, args.text("player", &names))
        };
        Some(self.plain(&format!("map.end.{name}.{form}"), &args))
    }

    /// The box of the scenario's special loss met by the player `met`, the viewer or a teammate
    /// (`scenario_loss_test` 0x4F2960): the town's or the hero's name, a teammate's hero with its
    /// player's.
    fn loss(&self, met: u8) -> Option<Told> {
        let args = Args::new();
        match self.view.conditions.loss {
            Loss::Town { .. } => {
                let args = args.text("town", &self.town());
                Some(self.plain("map.end.town-lost", &args))
            }
            Loss::Hero { hero_type } => {
                let args = args.text("hero", &self.hero(hero_type));
                Some(if met == self.viewer {
                    self.plain("map.end.hero-lost", &args)
                } else {
                    let args = args.text("player", &(self.name)(met));
                    self.plain("map.end.ally-hero-lost", &args)
                })
            }
            Loss::Standard {} | Loss::Time { .. } => None,
        }
    }

    /// The names of the team of the player `met` still in the game, and whether they are several
    /// (`team_names_text` 0x4F1460): one's its name alone, two joined by " & ", more by ", " and the
    /// last by ", & " (MCL-Q174 (b): the original puts ", & " at the last two joints).
    #[must_use]
    pub fn team(&self, met: u8) -> (String, bool) {
        let team = self.team_of(met);
        let players = (0..=u8::MAX).zip(&self.view.players);
        let names: Vec<String> = players
            .filter(|(_, p)| Some(p.team) == team && p.defeated.is_none())
            .map(|(k, _)| (self.name)(k))
            .collect();
        let n = names.len();
        if n < 2 {
            return ((self.name)(met), false);
        }
        let mut text = String::new();
        for (i, name) in (1..).zip(&names) {
            text.push_str(name);
            text.push_str(match n {
                _ if i == n => "",
                2 => " & ",
                _ if i < n - 1 => ", ",
                _ => ", & ",
            });
        }
        (text, true)
    }

    /// The team of the player at the place `player`.
    fn team_of(&self, player: u8) -> Option<u8> {
        self.view.players.get(usize::from(player)).map(|p| p.team)
    }

    /// A box of `key`'s text alone.
    fn plain(&self, key: &str, args: &Args) -> Told {
        Told {
            text: self.texts.text(key, args),
            pictures: Vec::new(),
        }
    }

    /// A family's entry named by the game's data, nothing where the catalogue has none.
    fn known(&self, key: &str, args: &Args) -> String {
        self.texts.known(key, args).unwrap_or_default()
    }

    /// The name of the hero of the type `hero_type`: its own in the game, else its type's.
    fn hero(&self, hero_type: Option<u16>) -> String {
        let Some(hero) = hero_type.and_then(|t| u8::try_from(t).ok()) else {
            return String::new();
        };
        let own = crate::engine::hero_names(self.view).remove(&hero);
        own.unwrap_or_else(|| self.known(&crate::status::hero_key(hero), &Args::new()))
    }

    /// The name of the town whose capture or loss it is, told with the end whether the viewer ever
    /// saw it or not (E24 M8 T10, `GameObservation::end_town`): its listed one of the catalogue,
    /// else the map's own.
    fn town(&self) -> String {
        let town = self.view.end_town.as_ref();
        let listed = town.and_then(|t| t.listed.as_ref()).and_then(|listed| {
            let key = crate::status::town_key(crate::status::listed_town(listed));
            self.texts.known(&key, &Args::new())
        });
        listed.unwrap_or_else(|| town.map(|t| t.name.clone()).unwrap_or_default())
    }
}

/// The end in a report's words, as the seat of `player` sees it in `view`: won or lost, why, its
/// score; none while the game runs.
#[must_use]
pub fn report(view: &GameObservation, player: u8) -> Option<String> {
    let result = view.result?;
    let team = view.players.get(usize::from(player)).map(|p| p.team);
    let how = if result.winner.is_some() && result.winner == team {
        "won"
    } else {
        "lost"
    };
    let score = view.score.map_or_else(String::new, |s| {
        format!(", score {} (base {})", s.total, s.base)
    });
    Some(format!("the game ended: {how}, {:?}{score}", result.why))
}
