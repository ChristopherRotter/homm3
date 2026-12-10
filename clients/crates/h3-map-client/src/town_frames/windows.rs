//! The windows over the replayed town screen (E24 M7 T5c2; `docs/epics/E24-design-m7.md` §7.34):
//! the fort's and the guild's facts the engine's as the stills take them
//! (`crate::town_window`), the guild's spells a kept guild still's of the sequence's situation
//! and seed (the original's start drew them: the engine's generator does not repeat it), the
//! book's offer by the engine's hero and the kept treasury; a hire the engine's
//! `TownCommand::Recruit` laid out as M6's recruit dialog ([`Hire`], driven by the sequence's
//! inputs, its cards stepped at the screen's ticks; a town's dialog closed after a purchase as the
//! original's, MCL-Q308). *Provisional* (the agent's): the hire's cards' generator, the model's
//! state at the hire's opening (no card of the recordings draws a group).

use std::fs;
use std::path::Path;

use h3_contracts::TownId;
use h3_game::Actor;
use h3_map_view::creature::Sources;
use h3_map_view::recruit::{self, After, Answer};
use h3_map_view::town::sequence::{
    Book, FortFacts, GuildFacts, Input, Key, SmithFacts, TransformerFacts,
};
use h3_map_view::town::transformer::Sale;
use h3_map_view::town::{guild, smith};
use h3_protocol::map::game::command_to_engine;
use h3_protocol::wire::game::{
    Answer as WireAnswer, GameCommand, HireAnswer, HireSeen, TownCommand,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::stats::{Memory, Steps};
use h3_ui::ui::Draw;
use serde::Deserialize;

use super::{Engine, RED};
use crate::town_screen::Kit;
use crate::town_window;

/// The spell book's price in gold (GENRLTXT 214 and 215: the original's test, 0x5CE5D7).
const BOOK_PRICE: i32 = 500;
/// Gold's place in a treasury.
const GOLD: usize = 6;

/// A hire over the screen: the recruit dialog, its cards' steps, whether its source is a town's
/// dwelling (its dialog closes after a purchase), the frames' deadline its cards last stepped at.
pub(super) struct Hire {
    pub open: recruit::Open,
    steps: Vec<Steps>,
    town: bool,
    deadline: u32,
}

/// What an input did to the hire.
pub(super) enum Done {
    /// Nothing shown changed.
    Nothing,
    /// It changed.
    Changed,
    /// Its answer for the engine.
    Command(GameCommand),
}

impl Hire {
    /// Its draws in the colours of `players`.
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        self.open.draws(players)
    }

    /// The dialog shown with the screen's frames' `deadline` as it opened (its cards standing).
    pub const fn start(&mut self, deadline: u32) {
        self.deadline = deadline;
    }

    /// The cards stepped when the screen's frames' `deadline` moved (the dialog's tick).
    pub fn tick(&mut self, deadline: u32) {
        if deadline == self.deadline {
            return;
        }
        self.deadline = deadline;
        for (card, steps) in self.steps.iter_mut().enumerate() {
            steps.step();
            self.open.dialog.show(card, [steps.group, steps.frame]);
        }
    }

    /// `input` given to the dialog: the mouse's moves its hover, a click its press then its
    /// release, a press and a release, the right button's, Enter and Escape.
    pub fn drive(&mut self, input: Input) -> Done {
        let open = &mut self.open;
        let answer = match input {
            Input::Pointer(point) => {
                return if open.moved(point) {
                    Done::Changed
                } else {
                    Done::Nothing
                };
            }
            Input::Click(point) => {
                let moved = open.moved(point);
                match open.press(point) {
                    Answer::Nothing | Answer::Changed => match open.release() {
                        Answer::Nothing if !moved => Answer::Nothing,
                        Answer::Nothing => Answer::Changed,
                        released => released,
                    },
                    pressed => pressed,
                }
            }
            Input::Press(point) => open.press(point),
            Input::Release(_) => open.release(),
            Input::RightPress(point) => open.right_press(point),
            Input::RightRelease(_) => open.right_release(),
            Input::KeyDown(Key::Return) => open.key(Scan::plain(RETURN), "Return"),
            Input::KeyDown(Key::Escape) => open.key(Scan::plain(ESCAPE), "Escape"),
            Input::KeyUp(Key::Return) => open.key_up("Return"),
            Input::KeyUp(Key::Escape) => open.key_up("Escape"),
            Input::KeyDown(_) | Input::KeyUp(_) => Answer::Nothing,
        };
        match answer {
            Answer::Nothing => Done::Nothing,
            Answer::Changed | Answer::Open(_) => Done::Changed,
            Answer::Command(command) => Done::Command(command),
        }
    }

    /// Whether it is a town's dwelling's (its dialog closes after a purchase).
    pub const fn town(&self) -> bool {
        self.town
    }
}

/// Whether `command` is the hire's close (Cancel, Close, Escape).
pub(super) fn closes(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Answer {
            answer: WireAnswer::Hire {
                answer: HireAnswer::Close {}
            }
        }
    )
}

/// The hire's close as the engine's answer.
pub(super) fn close() -> GameCommand {
    GameCommand::Answer {
        answer: WireAnswer::Hire {
            answer: HireAnswer::Close {},
        },
    }
}

/// A guild still's kept part (`kept/guild-<id>.toml`): its counts and slots, the spells' alone.
#[derive(Debug, Deserialize)]
struct KeptGuild {
    guild_counts: Vec<usize>,
    guild_slots: Vec<Vec<i64>>,
}

/// A guild still's entry (`guild.toml`): its situation and seed.
#[derive(Debug, Deserialize)]
struct GuildStill {
    id: String,
    situation: String,
    #[serde(default)]
    seed: u32,
}

/// The guild stills' file.
#[derive(Debug, Deserialize)]
struct GuildSet {
    still: Vec<GuildStill>,
}

/// The guild's spells the original's start drew in `situation` with `seed` (E24 M7 T5c2): the
/// first guild still of the set `town` (`<map>/town`) of the same situation and seed, its kept
/// slots' first spells by its counts.
///
/// # Errors
/// No such still, its kept part does not read.
pub(super) fn kept_spells(
    town: &Path,
    (situation, seed): (&str, u32),
) -> Result<(Vec<usize>, Vec<Vec<u16>>), String> {
    let read =
        |path: &Path| fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()));
    let path = town.join("guild.toml");
    let set: GuildSet =
        toml::from_str(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
    let still = (set.still.iter())
        .find(|s| s.situation == situation && s.seed == seed)
        .ok_or_else(|| format!("no guild still of `{situation}` with the seed {seed}"))?;
    let path = town.join("kept").join(format!("guild-{}.toml", still.id));
    let kept: KeptGuild =
        toml::from_str(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
    let spells = (kept.guild_slots.iter())
        .zip(&kept.guild_counts)
        .map(|(level, &count)| {
            level
                .iter()
                .take(count)
                .map(|&n| u16::try_from(n).unwrap_or(u16::MAX))
                .collect()
        })
        .collect();
    Ok((kept.guild_counts, spells))
}

impl Engine {
    /// The engine's town anchored at `anchor`: its id, its record, the town and its owner's view
    /// of its buildings.
    fn town_parts(
        &self,
        anchor: [u8; 2],
    ) -> Result<
        (
            u16,
            h3_protocol::wire::game::GameObservation,
            &h3_towns::Town,
            &h3_towns::TownRecord,
        ),
        String,
    > {
        let (state, rules) = (&self.begun.state, &self.begun.rules);
        let raw = self.town_at(anchor)?;
        let town = state
            .towns()
            .get(TownId::new(raw))
            .ok_or("the engine has no such town")?;
        let record = rules
            .towns()
            .town(town.faction())
            .ok_or("the rules have no record of the town's faction")?;
        Ok((raw, self.view(), town, record))
    }

    /// The fort's facts of the town at `anchor` of the original's `faction` (the stills' rows,
    /// `town_window::fort_rows`), each row's creature's DEF's groups decoded by `kit`.
    pub(super) fn fort(
        &self,
        (anchor, faction): ([u8; 2], u8),
        tables: &h3_view::tables::Tables,
        kit: &mut Kit<'_>,
    ) -> Result<FortFacts, String> {
        let (raw, view, town, record) = self.town_parts(anchor)?;
        let seen = view.towns.iter().find(|t| t.town == raw);
        let shown = seen
            .and_then(|t| t.buildings.as_ref())
            .ok_or("the town's buildings are not Red's to see")?;
        let owned = seen.is_some_and(|t| t.owner.is_some());
        let standing = town_window::originals(record, town.standing(record));
        let every_built = town_window::originals(record, town.built());
        let (rows, _) = town_window::fort_rows(
            (&self.begun.rules, tables),
            (town, shown, owned),
            (faction, &standing, &every_built),
        )?;
        let frames = rows
            .iter()
            .map(|row| kit.groups(&row.creature.def))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(FortFacts {
            faction,
            viewer: 0,
            standing,
            rows,
            frames,
        })
    }

    /// The guild's facts of the town at `anchor` of the original's `faction`: its slots the
    /// engine's (`guild::slots`), its spells the kept ones (`spells`: the counts checked against
    /// the engine's), the Aurora the view's; and the book's offer when the engine's hero (the
    /// visitor, else the garrison hero) lacks one: by the kept `gold` (the original's test).
    pub(super) fn guild(
        &self,
        (anchor, faction): ([u8; 2], u8),
        (counts, spells): (&[usize], Vec<Vec<u16>>),
        gold: i32,
    ) -> Result<(GuildFacts, Option<Book>), String> {
        let (raw, view, town, _) = self.town_parts(anchor)?;
        let shown = (view.towns.iter().find(|t| t.town == raw))
            .and_then(|t| t.buildings.as_ref())
            .ok_or("the town's buildings are not Red's to see")?;
        let engine: Vec<usize> = shown.guild.iter().map(Vec::len).collect();
        if counts.get(..engine.len()) != Some(&engine[..]) {
            return Err(format!(
                "the engine's guild is not the original's: counts {engine:?} (kept {counts:?})"
            ));
        }
        let slots = guild::slots(&self.begun.rules, town).ok_or("the rules have no guild")?;
        // The book's offer: the engine's purchase tried on a copy (no hero, or one with a book,
        // refuses before the price).
        let mut copy = self.begun.state.clone();
        let command = command_to_engine(book(raw)).map_err(|e| format!("{e:?}"))?;
        let tried = h3_game::apply(
            &mut copy,
            &self.begun.rules,
            Actor::Player(RED),
            command,
            &mut h3_game::NoopSink,
        );
        let lacks = match &tried {
            Ok(()) => true,
            Err(e) => format!("{e:?}").contains("CannotPay"),
        };
        let offer = lacks.then_some(if gold >= BOOK_PRICE {
            Book::Offered
        } else {
            Book::Poor
        });
        Ok((
            GuildFacts {
                faction,
                viewer: 0,
                slots,
                spells,
                aurora: shown.aurora,
            },
            offer,
        ))
    }

    /// The hire of the original's `building` in the town at `anchor` (`TownCommand::Recruit` of
    /// its index in the record; a horde's its creature level's dwelling when the engine refuses the
    /// horde) laid out as the recruit dialog with `sources`' tables, its cards' creatures stepped
    /// from `seed`.
    pub(super) fn hire(
        &mut self,
        (anchor, building): ([u8; 2], u8),
        (layout, kit, tables, catalogue): (
            &h3_map_view::layout::AdventureLayout,
            &mut Kit<'_>,
            &h3_view::tables::Tables,
            &h3_ui::text::Catalogue,
        ),
        (horde_dwelling, seed): (Option<u8>, u32),
    ) -> Result<Hire, String> {
        let mut refused = None;
        for original in std::iter::once(building).chain(horde_dwelling) {
            let (raw, _, _, record) = self.town_parts(anchor)?;
            let index = (record.buildings.iter())
                .position(|b| b.original_id == Some(original))
                .and_then(|at| u8::try_from(at).ok())
                .ok_or_else(|| format!("no building {original} in the town's record"))?;
            let command = GameCommand::Town {
                command: TownCommand::Recruit {
                    town: raw,
                    building: index,
                },
            };
            match self.apply(command)? {
                None => {
                    refused = None;
                    break;
                }
                Some(why) => refused = Some(why),
            }
        }
        if let Some(why) = refused {
            return Err(format!("the hire refused: {why}"));
        }
        let view = self.view();
        let sources = Sources {
            manifest: &self.begun.manifest,
            rules: &self.begun.rules,
            tables,
            catalogue,
        };
        let open = recruit::open(
            &sources,
            &view,
            (&layout.recruit, 0),
            Memory::new(Bugs::Original),
        )
        .ok_or_else(|| format!("no hire open: {:?}", view.decision))?;
        let town = matches!(open.hire.source, HireSeen::Town { .. });
        let manifest = &self.begun.manifest;
        let steps = (open.hire.creatures.iter())
            .map(|sold| {
                let def = (manifest.keys.creatures.get(usize::from(sold.creature)))
                    .and_then(|key| tables.creatures.get(key))
                    .map(|e| e.def.clone())
                    .ok_or("a card's creature not in the tables")?;
                Ok(Steps::new(kit.groups(&def)?, false, seed))
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Hire {
            open,
            steps,
            town,
            deadline: 0,
        })
    }

    /// What the hire's answer `command` left: the engine's refusal shown in the dialog again (none:
    /// taken), the dialog closed (the engine's decision closed, or a town's dialog after its
    /// purchase: the original's close, the engine's `Close` sent).
    pub(super) fn answered(
        &mut self,
        hire: &mut Hire,
        command: GameCommand,
        (tables, catalogue): (&h3_view::tables::Tables, &h3_ui::text::Catalogue),
    ) -> Result<(Option<String>, bool), String> {
        let closing = closes(&command);
        let refused = self.apply(command)?;
        if refused.is_none()
            && !closing
            && hire.town()
            && recruit::hire(&self.view()).is_some()
            && let Some(why) = self.apply(close())?
        {
            return Err(format!("the town's hire's close refused: {why}"));
        }
        let view = self.view();
        let sources = Sources {
            manifest: &self.begun.manifest,
            rules: &self.begun.rules,
            tables,
            catalogue,
        };
        let after = hire.open.after(&sources, &view, refused.as_deref());
        Ok((refused, after == After::Closed))
    }

    /// Red's treasury now (the engine's).
    pub(super) fn treasury(&self) -> [i32; 7] {
        let view = self.view();
        let mut out = [0; 7];
        for (have, &n) in out.iter_mut().zip(&view.treasury) {
            *have = i32::try_from(n).unwrap_or(i32::MAX);
        }
        out
    }

    /// The Blacksmith's facts of the building of original id `building` in the town at `anchor`
    /// (E24 M7 T6a3): its machine by the engine's ruleset (`smith::machine`), the frames of its
    /// standing group decoded by `kit`, Buy enabled when the engine's purchase tried on a copy is
    /// taken (refused: too little gold, the machine worn).
    pub(super) fn smith(
        &self,
        anchor: [u8; 2],
        building: u8,
        (tables, kit): (&h3_view::tables::Tables, &mut Kit<'_>),
    ) -> Result<SmithFacts, String> {
        let (_, _, town, _) = self.town_parts(anchor)?;
        let machine = smith::machine(&self.begun.rules, tables, town.faction().raw(), building)
            .ok_or_else(|| format!("no war machine sold by the building {building}"))?;
        let frames = kit.groups(&machine.def)?.get(&2).copied().unwrap_or(1);
        let mut copy = self.begun.state.clone();
        let command =
            command_to_engine(self.machine(anchor, building)?).map_err(|e| format!("{e:?}"))?;
        let tried = h3_game::apply(
            &mut copy,
            &self.begun.rules,
            Actor::Player(RED),
            command,
            &mut h3_game::NoopSink,
        );
        Ok(SmithFacts {
            viewer: 0,
            building,
            machine,
            frames,
            buy: tried.is_ok(),
        })
    }

    /// The Skeleton Transformer's facts (E24 M7 T6a3): its targets the engine's town part's
    /// (`TownParams`' Transformer's: TWN-TRF-001), numbered by the battle's asset tables `tables`.
    pub(super) fn transformer(
        &self,
        tables: &h3_view::tables::Tables,
    ) -> Result<TransformerFacts, String> {
        let rules = &self.begun.rules;
        let params = rules
            .towns()
            .params()
            .ok_or("the rules have no town parameters")?;
        let number = |handle: h3_content::CreatureTypeId| {
            rules
                .core()
                .creature_key(handle)
                .and_then(|key| tables.creatures.get(key.as_str()))
                .map(|entry| entry.original)
                .ok_or("a Transformer's creature not in the tables")
        };
        Ok(TransformerFacts {
            viewer: 0,
            sale: Sale {
                into: number(params.transformer_into)?,
                dragons_into: number(params.transformer_dragons_into)?,
                dragons: (params.transformer_dragons.iter())
                    .map(|&d| number(d))
                    .collect::<Result<_, _>>()?,
            },
        })
    }

    /// The war machine of the building of original id `building` in the town at `anchor` bought
    /// (Buy): the engine's refusal, if any.
    pub(super) fn buy_machine(
        &mut self,
        anchor: [u8; 2],
        building: u8,
    ) -> Result<Option<String>, String> {
        let command = self.machine(anchor, building)?;
        self.apply(command)
    }

    /// The engine's purchase of the war machine of the building of original id `building` in the
    /// town at `anchor` (`TownCommand::BuyWarMachine` of its index in the record).
    fn machine(&self, anchor: [u8; 2], building: u8) -> Result<GameCommand, String> {
        let (raw, _, _, record) = self.town_parts(anchor)?;
        let index = (record.buildings.iter())
            .position(|b| b.original_id == Some(building))
            .and_then(|at| u8::try_from(at).ok())
            .ok_or_else(|| format!("no building {building} in the town's record"))?;
        Ok(GameCommand::Town {
            command: TownCommand::BuyWarMachine {
                town: raw,
                building: index,
            },
        })
    }

    /// The town at `anchor`'s spell book bought (the offer's Yes): the engine's refusal, if any.
    pub(super) fn buy_book(&mut self, anchor: [u8; 2]) -> Result<Option<String>, String> {
        let raw = self.town_at(anchor)?;
        self.apply(book(raw))
    }
}

/// The spell book's purchase at the town `raw`.
fn book(raw: u16) -> GameCommand {
    GameCommand::Town {
        command: TownCommand::BuySpellBook { town: raw },
    }
}

/// The kept treasury `kept` after the engine's charge between `before` and `after`.
pub(super) fn paid(kept: [i32; 7], (before, after): ([i32; 7], [i32; 7])) -> [i32; 7] {
    let mut out = kept;
    for ((have, b), a) in out.iter_mut().zip(before).zip(after) {
        *have -= b - a;
    }
    out
}

/// The kept treasury's gold.
pub(super) const fn gold(treasury: &[i32; 7]) -> i32 {
    treasury[GOLD]
}
