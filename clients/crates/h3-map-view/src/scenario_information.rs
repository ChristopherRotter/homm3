//! The scenario information during a game (E24 L8b, `docs/epics/E24-design-last.md` §9.87): what the
//! original's window tells (`scenario_info_players_create` 0x567290) put together from what the game
//! tells its viewers, for the scenario screen's in-play mode to draw
//! ([`h3_view::shell::scenario::Informed`]):
//!
//! - **The players** ([`rows`]): each colour's name, its faction and its first hero as the game was
//!   begun (`GameQuery::Scenario`, GAM-SCN-001), the hero by its own name and portrait
//!   (`HeroLooks::of`), its bonus and its handicap (the view's);
//! - **The victory's and the loss's words** ([`victory`] 0x5139E0, [`loss`] 0x513800) with what they
//!   name: a castle where the town has a Fort, a Citadel or a Castle, else a town; a monster by its
//!   creature and the part of the map it stands in; the last day by its month, week and day.

use alloc::format;
use alloc::string::String;

use h3_protocol::wire::game::{
    GameObservation, Goal, Handicap, Loss, NamedTown, Scenario, StartBonus, Victory,
};
use h3_ui::text::{Args, Catalogue};
use h3_view::shell::scenario::{Bonus, Row};

use crate::status::{hero_key, listed_town, town_key};

/// Its texts' keys: the title; the victory's, by the goal's code, and what is added where the
/// standard one counts too; the loss's; the words for a town.
pub const KEYS: [&str; 23] = [
    "map.scenario.title",
    "map.scenario.victory.standard",
    "map.scenario.victory.standard-also",
    "map.scenario.victory.grail-artifact",
    "map.scenario.victory.artifact",
    "map.scenario.victory.creatures",
    "map.scenario.victory.resources",
    "map.scenario.victory.upgrade",
    "map.scenario.victory.grail",
    "map.scenario.victory.grail-town",
    "map.scenario.victory.hero",
    "map.scenario.victory.capture",
    "map.scenario.victory.monster",
    "map.scenario.victory.monster-underground",
    "map.scenario.victory.dwellings",
    "map.scenario.victory.mines",
    "map.scenario.victory.transport",
    "map.scenario.loss.standard",
    "map.scenario.loss.town",
    "map.scenario.loss.hero",
    "map.scenario.loss.time",
    "map.scenario.castle",
    "map.scenario.town",
];

/// The Grail's number among the artifacts (0x513B09).
const GRAIL: u16 = 2;

/// The days of a week and of a month (0x51382B to 0x513878).
const WEEK: u16 = 7;
const MONTH: u16 = 28;

/// What the words are taken from.
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    /// The viewer's view.
    pub view: &'a GameObservation,
    /// The game's answer.
    pub told: &'a Scenario,
    /// The texts.
    pub texts: &'a Catalogue,
    /// The original's number of a creature's handle.
    pub creature: &'a dyn Fn(u16) -> u16,
}

impl core::fmt::Debug for Sources<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        (f.debug_struct("Sources").field("told", self.told)).finish_non_exhaustive()
    }
}

impl Sources<'_> {
    /// The text of `key` with `args`.
    fn text(&self, key: &str, args: &Args) -> String {
        self.texts.text(&format!("map.scenario.{key}"), args)
    }

    /// The name `key` stands for, empty for one the catalogue lacks.
    fn name(&self, key: &str) -> String {
        self.texts.known(key, &Args::new()).unwrap_or_default()
    }

    /// The name of the hero `hero` a condition names, of the type `hero_type`: its own by its look,
    /// whoever has met it, else its type's.
    fn hero(&self, hero: Option<u16>, hero_type: Option<u16>) -> String {
        let look = |(hero, hero_type)| self.view.hero_looks.of(hero, hero_type).name;
        let own = hero.zip(hero_type).and_then(look);
        let hero_type = hero_type.and_then(|t| u8::try_from(t).ok());
        own.or_else(|| hero_type.map(|t| self.name(&hero_key(t))))
            .unwrap_or_default()
    }

    /// `town`'s name: its listed one of the catalogue, else the map's own; empty for none.
    fn town(&self, town: Option<&NamedTown>) -> String {
        let listed = town.and_then(|t| t.listed.as_ref());
        let listed = listed.and_then(|l| {
            let key = town_key(listed_town(l));
            self.texts.known(&key, &Args::new())
        });
        listed.unwrap_or_else(|| town.map(|t| t.name.clone()).unwrap_or_default())
    }

    /// `town`'s name and the word before it: a castle, or a town.
    fn town_args(&self, town: Option<&NamedTown>) -> Args {
        let castle = town.is_some_and(|t| t.fortified);
        let word = self.text(if castle { "castle" } else { "town" }, &Args::new());
        Args::new()
            .text("kind", &word)
            .text("town", &self.town(town))
    }

    /// The victory's words (`scenario_victory_text` 0x5139E0): the goal's, and GENRLTXT 234 after
    /// them where the standard one counts too; the standard one's alone.
    #[must_use]
    pub fn victory(&self) -> String {
        let Victory::Special {
            goal,
            standard_also,
            ..
        } = self.view.conditions.victory
        else {
            return self.text("victory.standard", &Args::new());
        };
        let none = Args::new();
        let town = self.told.victory_town.as_ref();
        let named = || Args::new().text("town", &self.town(town));
        let artifact = |artifact: u16| self.name(&format!("artifact.{artifact}"));
        let mut text = match goal {
            Goal::Artifact { artifact: GRAIL } => self.text("victory.grail-artifact", &none),
            Goal::Artifact { artifact: a } => self.text(
                "victory.artifact",
                &Args::new().text("artifact", &artifact(a)),
            ),
            Goal::Creatures { creature, count } => {
                let args = Args::new().number("amount", count.into());
                let args = args.text("creature", &self.creatures(creature));
                self.text("victory.creatures", &args)
            }
            Goal::Resources { resource, amount } => {
                let args = Args::new().number("amount", amount.into());
                let args = args.text("resource", &self.name(&format!("resource.{resource}")));
                self.text("victory.resources", &args)
            }
            Goal::Upgrade { .. } => self.text("victory.upgrade", &named()),
            Goal::Grail { town: None } => self.text("victory.grail", &none),
            Goal::Grail { .. } => self.text("victory.grail-town", &named()),
            Goal::Hero { hero_type } => {
                let args = Args::new().text("hero", &self.hero(self.told.victory_hero, hero_type));
                self.text("victory.hero", &args)
            }
            Goal::Capture { .. } => self.text("victory.capture", &self.town_args(town)),
            Goal::Monster {} => {
                let monster = self.told.monster.as_ref();
                let key = match monster.is_some_and(|m| m.underground) {
                    true => "victory.monster-underground",
                    false => "victory.monster",
                };
                let creature = monster.map(|m| self.creatures(m.creature));
                let place = monster.map(|m| self.name(&format!("rumour-region.{}", m.direction)));
                let args = Args::new().text("creature", &creature.unwrap_or_default());
                self.text(key, &args.text("place", &place.unwrap_or_default()))
            }
            Goal::Dwellings {} => self.text("victory.dwellings", &none),
            Goal::Mines {} => self.text("victory.mines", &none),
            Goal::Transport { artifact: a, .. } => {
                let args = named().text("artifact", &artifact(a));
                self.text("victory.transport", &args)
            }
        };
        if standard_also {
            text.push_str(&self.text("victory.standard-also", &none));
        }
        text
    }

    /// The victory's and the loss's pictures by their conditions' codes (0 to 10, 0 to 2), none for a
    /// standard one: the game's own, as the words. The build drops a goal or a loss that cannot count
    /// (GAM-VIC-002), and the original's start writes that over the map's (`victory_standard_set`
    /// 0x4BF9BD and 0x4BFCEA), from where it reads both the picture (0x56875B, 0x568900) and the text.
    #[must_use]
    pub const fn marks(&self) -> (Option<u8>, Option<u8>) {
        let victory = match self.view.conditions.victory {
            Victory::Standard {} => None,
            Victory::Special { goal, .. } => Some(match goal {
                Goal::Artifact { .. } => 0,
                Goal::Creatures { .. } => 1,
                Goal::Resources { .. } => 2,
                Goal::Upgrade { .. } => 3,
                Goal::Grail { .. } => 4,
                Goal::Hero { .. } => 5,
                Goal::Capture { .. } => 6,
                Goal::Monster {} => 7,
                Goal::Dwellings {} => 8,
                Goal::Mines {} => 9,
                Goal::Transport { .. } => 10,
            }),
        };
        let loss = match self.view.conditions.loss {
            Loss::Standard {} => None,
            Loss::Town { .. } => Some(0),
            Loss::Hero { .. } => Some(1),
            Loss::Time { .. } => Some(2),
        };
        (victory, loss)
    }

    /// The name of several of the creature `creature`.
    fn creatures(&self, creature: u16) -> String {
        let key = format!("creature.{}", (self.creature)(creature));
        self.texts
            .known(&key, &Args::new().count(2))
            .unwrap_or_default()
    }

    /// The loss's words (`scenario_loss_text` 0x513800).
    #[must_use]
    pub fn loss(&self) -> String {
        match self.view.conditions.loss {
            Loss::Standard {} => self.text("loss.standard", &Args::new()),
            Loss::Town { .. } => {
                self.text("loss.town", &self.town_args(self.told.loss_town.as_ref()))
            }
            Loss::Hero { hero_type } => self.text(
                "loss.hero",
                &Args::new().text("hero", &self.hero(self.told.loss_hero, hero_type)),
            ),
            Loss::Time { days } => {
                let day = days.saturating_sub(1);
                let args = Args::new()
                    .number("month", (day / MONTH + 1).into())
                    .number("week", (day % MONTH / WEEK + 1).into())
                    .number("day", (day % WEEK + 1).into());
                self.text("loss.time", &args)
            }
        }
    }

    /// Each colour's row, red first, `name` naming a human by its colour; none for a colour that is
    /// not in the game.
    #[must_use]
    pub fn rows(&self, name: &dyn Fn(u8) -> String) -> [Option<Row>; 8] {
        let mut rows = [const { None }; 8];
        for (player, begun) in self.view.players.iter().zip(&self.told.players) {
            let first = begun.hero.and_then(|first| {
                let hero_type = u8::try_from(first.hero_type).ok();
                hero_type.map(|hero_type| (first, hero_type))
            });
            let hero = first.map(|(first, hero_type)| {
                let look = self.view.hero_looks.of(first.hero, first.hero_type);
                let own = look.name.unwrap_or_else(|| self.name(&hero_key(hero_type)));
                (look.portrait.unwrap_or(hero_type), hero_type, own)
            });
            let row = Row {
                name: player.human.then(|| name(player.colour)),
                town: begun.faction.and_then(|f| u8::try_from(f).ok()),
                hero,
                bonus: match player.bonus {
                    Some(StartBonus::Artifact) => Bonus::Artifact,
                    Some(StartBonus::Gold) => Bonus::Gold,
                    Some(StartBonus::Resource) => Bonus::Resource,
                    None => Bonus::Random,
                },
                handicap: match player.handicap {
                    Handicap::None => 0,
                    Handicap::Mild => 1,
                    Handicap::Severe => 2,
                },
            };
            rows[usize::from(player.colour & 7)] = Some(row);
        }
        rows
    }
}

#[cfg(test)]
mod tests;
