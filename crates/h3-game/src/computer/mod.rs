//! The original's computer player on the adventure map (E31; `docs/epics/E31-original-computer-
//! player.md`): the turns of a player the original's computer plays, read from `Heroes3.exe`
//! (SoD's code) and ported as a policy outside the game state, one validated [`GameCommand`]
//! a call. Its rules are `CPU-` ids (`docs/rules/catalog/computer.toml`), its quirks `AI-QUIRK-`
//! (`docs/rules/quirks-ai.md`), its values in the original's x87 arithmetic
//! (`h3_kernel::arith::X87`, `SignedX87`).
//!
//! The ai lane's by path (`lanes.toml`; the user, AI-Q31): a module of `h3-game` for now, using
//! only the crate's public surface and the crates below it, so that its later move into a crate of
//! its own changes no choice. The design: ADR-0030 (`docs/adr/0030-original-computer-player.md`).
//!
//! Built so far (E31 increment 2): [`choose`] and [`Memory`] (ADR-0030 points 2, 5), the turn's
//! frame (T2a: the passes, the order of heroes, a hero's turn with its garrison step); what the
//! engine or E31 has not built yet is stubbed (`docs/stubs.toml`). The fight estimate (T2c,
//! `fight`) on the simulated combat, which lives in `h3_battle::estimate` (T2b and T2c, AI-Q34),
//! asked by the values (T2h) and the danger map (T2i); the turn start's records (T2d, `start`); a
//! hero's spell gains (T2e, `spells`, on `h3_battle::estimate`'s caster record, AI-Q36) and its
//! skills' values (T2e, `skills`, the flag-set path of `h3_heroes::choice`'s switch); the artifacts'
//! values (T2f, `artifacts`: the effects' table, the values to a hero and to a player, the turn
//! start's mean); the army plan's values (T2g, `armies`: a stack's worth, the exchange, the
//! purchase) and the dwelling and town values on them (T2g, `towns`); the object value (T2h,
//! `objects`, with the vision circle, `vision`); since T2i the planning (`plan`: the danger map,
//! the hero's search with its jumps and its colleagues' claims, the candidates, their value
//! field, the score and the choice, up to five runs of the search), its kept plans in the memory;
//! since T2j the walk (`walk`: the path, the stretches as moves, the casts, the Door, the boats,
//! the replans, the reveal), on the selection's kept danger map and the turn's points overlay.
//! Since T3a (increment 3) the frame's errands (`errand`, CPU-TRN-006: a routine the original runs
//! inside one call as the human's commands spanning calls, resumed first): the payment with trades
//! (`trades`, CPU-TRD-001 to -005), the army plan's run with real purchases and the formation
//! (`armies::run`, `armies::arrange`, CPU-ARM-006, -007). Since T3b the defence folds of the
//! turn's start and middle (`defence`, CPU-TWN-006: a threatened town's recruits as a run, the
//! enemies' searches shared with the threat fold) and the join without room (`armies::join`,
//! CPU-ARM-008: an open army dialog answered as the original's plan). Since T3c the middle's
//! builds (`build`, CPU-TWN-007 to -011: the excluded creatures, the buildings' values and
//! scores, the day's build paid with trades as an errand, the computer-only team's two-day mark).
//! Since T3d the middle's hire (`hire`, CPU-TWN-012 to -014: the offer, the town and the bar, the
//! prospects on the policy's copies) and its gifts to its allies (`shares`, CPU-TWN-015). Since
//! T3e the town visit (`visit`, CPU-TWN-016 to -021: at a hero's turn on its town's entrance and a
//! walk's entry into one; the exchange carried out, `armies::exchange`, CPU-ARM-009; the recruits
//! and the visit's dwelling, the guild, the book, the war machines, the University, the opening).
//! Since T3f a hero's value as equipped and the arrangement of its artifacts after a gain
//! (`equip`, CPU-ART-012, -013: the human's artifact moves) and the visit's Artifact Merchants
//! (CPU-TWN-022, -023: their building and their purchases at the window's prices). Since T4a the
//! visits' yes or no and picks (`answer`, CPU-ANS-001 to -005); since T4b the visits' purchases
//! (`shop`, CPU-ANS-006 to -009: a dwelling's and a camp's hire, the War Machine Factory, the Hill
//! Fort, the Black Market, the map's University; the other windows left), the exchanges at a
//! meeting and a map garrison (`meeting`, CPU-ANS-010, with the two heroes' artifact exchange,
//! `equip`, CPU-ART-014) and the level-up's choice (`skills`, CPU-SKL-004). Since T7d the stocks
//! a player's world does not hold (`stock`, CPU-TWN-029, CPU-OBJ-017: the fair variant's guess, its
//! memory of the Black Markets and the merchants' window opened before the purchases).
//!
//! [`GameCommand`]: crate::GameCommand

mod answer;
mod armies;
mod artifacts;
mod battle;
mod build;
mod conditions;
mod defence;
mod equip;
mod errand;
mod fight;
mod goals;
mod grail;
mod hire;
mod hourglass;
mod left;
mod meeting;
mod memory;
mod objects;
mod order;
mod plan;
mod quests;
mod shares;
mod shop;
mod skills;
mod spells;
mod start;
mod stock;
mod towns;
mod trace;
mod trades;
mod turn;
mod vision;
mod visit;
mod walk;

#[cfg(test)]
mod tests;

use h3_adventure::SearchFog;
use h3_contracts::{HeroId, PlayerId};
use h3_kernel::Rng;

pub(crate) use answer::unvalued_level_up;
pub(crate) use battle::{defending_split, retreat_facts};
pub(crate) use fight::{ground as battle_ground, walls as town_walls};
pub use goals::{AnswerError, Goal, GoalQuestion, OWN, PLACES, Reply, STAY};
pub use hourglass::{HOURGLASS_LEVELS, Hourglass};
pub use memory::{MEMORY_ENCODING_VERSION, Memory, MemoryError};
pub use trace::{Census, TraceEvent, TraceHero, TracePlan, TraceSearch, TraceStart};

use crate::{GameCommand, GameRuleset, GameState, default_answer};
use turn::Ask;

/// Whether `rules` keep the original computer's slips (AI-QUIRK-1,
/// `quirk.computer.original_ai_slips`; ADR-0030 point 10): on in `faithful`, each slip as read; off
/// in `strict-fixed`, each value as its rule (`docs/rules/quirks-ai.md` lists the slips built).
fn slips(rules: &GameRuleset) -> bool {
    rules
        .core()
        .quirks()
        .is_enabled(h3_content::ORIGINAL_COMPUTER_SLIPS)
}

/// The policy's behaviour version (ADR-0030 point 13): bumped with every change of a choice, so
/// that a record names its computer player (the ai lane's engine identity includes it). Replays
/// store commands and do not change with it. v1 (E31 T2a): the turn's frame, each hero done at
/// once, the garrison steps, the open decisions' default answers; v2 (T2j): the heroes walk to
/// their destinations; v3 (T3b): the defence recruits of the start and the middle, the middle's
/// threat fold, the join without room; v4 (T3c): the middle's builds, the demand's Grail building
/// and the original's buildable-now set, the second day of a computer-only team's mark; v5 (T3d):
/// the middle's hire, its weights and its gifts to its allies; v6 (T3e): the town visit at a hero's
/// turn on its town's entrance and at a walk's entry into one (the exchange, the recruits, the
/// dwelling, the guild, the book, the war machines, the University, the opening); v7 (T3f): the
/// visit's Artifact Merchants (their building, their purchases) and the hero's artifacts arranged
/// after them; v8 (T3g): a level-up an errand's command opened answered before the errand goes on;
/// v9 (T4a): the visits' yes or no and picks (the guarded visits and the pursuit by the fight
/// answer, the joins, the gold or experience, the Arena and the Schools; the Cartographer and a
/// Shipyard's boat declined, the border guard passed); v10 (T4b): the visits' purchases (a
/// dwelling's and a camp's hire, the War Machine Factory, the Hill Fort, the Black Market and the
/// artifacts arranged after it, the map's University; the map Tavern, the Trading Post, the
/// Freelancer's Guild and the Altar left at once), the meeting's and the map garrison's exchanges
/// with the two heroes' artifacts, and the level-up's own choice; v11 (T4c): the attacker's split
/// before a battle with a human side (the merges, the splits and the formation as an errand);
/// v12 (T4d1a): AI-QUIRK-1 read, so without it (`strict-fixed`) the object values' slips (the
/// Fountain and the Idol of Fortune, the luck clamp, the factory's near price, the Stables'
/// count, the Sirens' mark), the skills' (a new school, the University) and the Ballista's, and
/// the change value's rise from below 0, are valued as their rules; `faithful` as before; v13
/// (T4d1b): without AI-QUIRK-1 the artifacts' slips too (the list's short rows, the mana code's
/// Wisdom, the bolt without a book, the worn orb, a candidate's own magic, a worn Hourglass's own
/// luck, the visitor's Legion, the movement's terrain, the 64-bit shares, the least valuable
/// replaced); `faithful` as before; v14 (T4d1c): without AI-QUIRK-1 the army, town and start
/// values' slips too (a full spare keeps its stacks, the recruit reserve's whole counts and a
/// town's single stack, the caster record's whole counts, the scenario's bans out of the
/// artifacts' mean); `faithful` as before; v15 (T4d2): without AI-QUIRK-1 the towns' and the
/// answers' slips too (a capture's growth past the week's seventh day, the 64-bit build score,
/// the Citadel and the Castle by the growth they add, the Amplifier by the heroes with
/// Necromancy, a lone tavern offer hired, the Grail's building out of the demand, the fifth misc
/// position arranged, a University skill worth 0 left, the split's threshold whole); `faithful`
/// as before; v16 (T4d3): without AI-QUIRK-1 the planning's and the search's slips fixed (the
/// listed classes claimed, a colleague's offset held at 0, a boat priced at a town that makes
/// boats; the search's open list drops its worst, a new day's points less the step, the diagonal
/// window the node's points, the hero owner's keys, each Whirlpool exit 500 lower, the sea spell
/// a castable one); `faithful` as before; v17 (T4e1): without AI-QUIRK-1 a meeting of two
/// colleagues and its value compare the heroes' own primary skills, not their artifacts' (survey
/// §5.5 #86); in both profiles an exchange's swap of a hero's last stack (its errand was dropped),
/// and an own mine's Leave Guards closed by the policy (as by the default before); v18 (T4e2): a
/// guard's attack on the walk drops the hero's kept plan (`guard_attack` 0x481900, trace T-A);
/// v19 (T5a): the scenario's conditions and the teams in the values (the goals' and the losses'
/// 5 000 000s, the goal's hero at half its factor, an ally's dwelling, town and hero), and
/// without AI-QUIRK-1 a Lighthouse's share of the goal to flag every mine (survey §5.5 #6); v20
/// (T5b): the victory town's hold at a visit (its points 0, the exchange, the garrison's merge and,
/// with AI-QUIRK-1, its emptying: survey §5.5 #26), and a flight's stretch ending up off the
/// visitable tile of an object not visited from above, where the engine now stands the hero (F4);
/// v21 (T5f2): without AI-QUIRK-1 an army exchange's value nets the stacks its shed moved out
/// (survey §5.5 #87), so a colleague whose exchange ends where it began is not met again;
/// `faithful` as before; v22 (T5g): the Grail target at the turn start and its refreshes
/// (CPU-STA-009; without AI-QUIRK-1 the pick compares every tile in sight and reaches the map's
/// last column and row, survey §5.5 #88), the candidates' Grail step (CPU-PLN-009), the walk's
/// dig (CPU-WLK-012) and the Obelisk's value (CPU-OBJ-013); v23 (T5f3): the walk's stretch
/// priced as the engine moves it, from the original's points, not as the search priced it (a step
/// not paid ends the walk with the points 0, the original's last step tested at each node on the
/// live points; CPU-WLK-003); v24 (T5h): the visitor's Grail builds the town's Grail building at
/// the visit's start (CPU-TWN-025, AI-STUB-32 lifted); v25 (T6a): the attacker's split reads a
/// siege's visitor's army after the garrison's merge (CPU-ANS-012, TWN-SIE-002, AI-STUB-40
/// lifted), and above Easy a visit of an own town with a garrison hero exchanges the two heroes'
/// artifacts both ways where the engine admits it (CPU-TWN-026, TWN-ROW-006, AI-STUB-36 lifted);
/// v26 (T6b): a town's visit value counts its building a hero visits once to a hero without its
/// mark (CPU-TWN-004, AI-STUB-19 lifted), and a visit of an own town with points left upgrades
/// the hero's stacks (CPU-TWN-027) and buys that building or the Magic University for its worth
/// (CPU-TWN-028; without AI-QUIRK-1 the University with its gold test, survey §5.5 #31),
/// AI-STUB-34 lifted; v27 (E09 T89b2, the town lane's, `cross-lane`): with AI-QUIRK-1 the trades
/// plan at the original computer's own lot and gain and the merchants' purchases at its own
/// price, as a town's window now gives them (CPU-TRD-004, CPU-TWN-023; TWN-MKT-006,
/// `TWN-QUIRK-38`); without it as before; v28 (T6c2a, AI-Q79): the searches go through the
/// Castle Gate by the computer's answers (each town's gate and the purse, CPU-PLN-010; the threat
/// fold's built gates) and the walk buys the missing gates and jumps (CPU-WLK-013, TWN-CGT-002;
/// AI-STUB-22 narrowed to Town Portal); v29 (T6c2b, AI-Q80): the planning's searches jump by
/// Town Portal where the engine's cast, the human's, would take the hero to the same town
/// (CPU-PLN-011, `AI-STUB-43`), and the walk casts it at the path's first node (CPU-WLK-014,
/// AI-STUB-22 lifted); an exchange's offer passes a position whose own war machine would go to the
/// backpack (survey §5.5 #89, fixed, AI-Q81: the original loses it); v30 (E09 T92c, the town
/// lane's, `cross-lane`): with AI-QUIRK-1 the engine's Town Portal is the original computer's
/// jump (TWN-TPT-004), so the planning's searches jump wherever the search offers it (Cursed
/// Ground and an anti-magic garrison's tile, below Advanced the owner's nearest town on the level,
/// short of the points) and the walk casts it there (CPU-PLN-011, CPU-WLK-014; AI-STUB-43
/// lifted); without it as before; v31 (E31 T6g, AI-Q93): without AI-QUIRK-1 (the free jump) a
/// town a hero left by the Castle Gate is closed in its gate answers for the rest of the turn, so
/// that two towns no longer trade it back and forth for ever (CPU-PLN-010, CPU-WLK-013); v32
/// (E31 T7a, AI-Q94): the fair variant's world keeps the landing an event refuses on a coast tile
/// its player explored (`h3_adventure`'s world, AI-STUB-45 lifted), so a fair boat no longer
/// plans a landing there (CPU-TRN-007); the faithful one's choices unchanged; v33 (E12 T38, the
/// adventure lane's, `cross-lane`): the walk's stretch onto a tile its player has not explored is
/// moved where the rules let the original's computer into the fog (ADV-MOV-015, CPU-WLK-003), and
/// with AI-QUIRK-1 its Dimension Door takes no movement points and asks for none (ADV-SPL-007,
/// CPU-WLK-005; AI-STUB-25 lifted); `strict-fixed` and the fair variant's stretches as before;
/// v34 (E12 T41, the adventure lane's, `cross-lane`): with `quirk.adventure.computer_takes_from_allies`
/// (`ADV-QUIRK-90`) a meeting with an ally's hero exchanges as with an own one (CPU-ANS-010,
/// AI-STUB-39 lifted), and with AI-QUIRK-1 the Black Market's purchases are planned at the
/// original computer's own price, as its window now gives them (CPU-ANS-009, ADV-MKT-007,
/// `ADV-QUIRK-92`); without them, and in the fair variant's meetings, as before; v35 (E12 T39, the
/// adventure lane's, `cross-lane`): a flyer's walk stops beside a monster it goes on from by
/// `FlyTo`, the guard not met there as the original's is not (ADV-MOV-016); where it cannot, or
/// the flight leaves no points, the stop ends as a guard's fight (CPU-WLK-003, AI-STUB-24 lifted);
/// v36 (E12 T40, the adventure lane's, `cross-lane`): a hero the map gives a patrol keeps to it
/// (GAM-HER-007; CPU-TRN-003, -004, CPU-PLN-002, -003, -008, -009, `AI-STUB-5` lifted): it plays
/// after the free heroes, never moves at radius 0, plans no destination and claims no tile outside,
/// and searches at most its bound; every other hero as before; v37 (E12 T44, the
/// adventure lane's, `cross-lane`): the errands name the open exchange's map garrison without its
/// object index, the memory's encoding with them (v22); no choice moves; v38 (E12 T47, the
/// adventure lane's, `cross-lane`): a flight planned over the water a Derelict Ship or a
/// Cartographer is entered from, or off the shore a monster's, is flown where the rules let the
/// original's computer (ADV-MOV-009, AI-QUIRK-1's flag), the walk not ended before it
/// (CPU-WLK-003); without the flag, and in the fair variant, as before; v39 (E31
/// T7c, T7d, AI-Q96). Both variants: a hero's own fight factor in the fight estimate
/// (CPU-SIM-014, AI-STUB-8 lifted), a gain's combinations built and its artifacts arranged (CPU-ART-015), the
/// selected hero on or off its tile (CPU-WLK-015), a map purchase prepared before its visit
/// (CPU-ARM-010). The fair one: what its visits emptied this week remembered, unexplored ground
/// and blind teleporters worth a walk, without a town too (CPU-TRN-007), the merchants' window
/// opened and a closed stock valued (CPU-TWN-029, CPU-OBJ-017). And their games' rules: a battle
/// with no human side decided at its start under `AI-QUIRK-7` (GAM-BAT-018); v40 (AI-Q101): the
/// fair variant on a computer's seat pays for its Dimension Door on the points overlay, where the
/// engine takes nothing (CPU-WLK-005, -011), casts Town Portal only where a human's cast would be
/// taken and lead to the same town (CPU-PLN-011, CPU-WLK-014), and makes no artifact exchange
/// between a town's two heroes, nor counts on one (CPU-TWN-026, -005); for both, a flight past a
/// guarded tile is paid by the points less the overlay (CPU-WLK-003, no choice of the faithful
/// variant seen to move); v41 (AI-Q102): a teleporter with one exit (a Subterranean Gate's pair, a
/// two-way channel of two) that a hero went through and came back through is closed in its
/// searches for the rest of the turn, so that a value that reads the ground of the hero's tile no
/// longer sends it back and forth (CPU-PLN-012): the fair variant, and the faithful one without
/// AI-QUIRK-1; with it the faithful one as before; v42 (E31 T7f3, AI-Q98): the fair variant gives no
/// dig its player's listing does not show (an event on the tile, which its world does not hold):
/// it remembers the tile until the week turns and takes the next one for its Grail target
/// (CPU-TRN-007, CPU-WLK-012); the faithful one's choices unchanged; v43 (E31 T7f5): the
/// Necromancy artifacts valued by the hero's share without its cap (CPU-ART-005), so one a hero
/// over 100 % wears by what the share would lose without it, and a level-up before its first turn
/// answered on the original's start-up record (CPU-SKL-004); v44 (2026-12-28, AI-STUB-30, -41): a
/// reward's stacks joined one at a time in slot order (CPU-ARM-008), the Grail target's cells keyed
/// by the original's object class (CPU-STA-009); v45 (E24 L5, ADV-PIK-007): the fair variant's
/// world names the artifact a random one on the map became, as its player sees its picture, so it
/// is worth its value where it was worth the least; the faithful one's choices unchanged; v46
/// (2026-12-29, E24 L5b and L9b, the map client's sub-lane, `cross-lane`; R-l5-2): it names an
/// artifact the map places too (ADV-PIK-007), so that one is worth its value to the player as well
/// (CPU-OBJ-003): its candidates, walks and its answer to a guarded one's question; a guarded one
/// shows no guards until that question, as before; a find or the Pyramid it knows that another team
/// empties stays not emptied in its world until its own next visit (ADV-VIS-006, R-l5-3); and a
/// Seer's Hut it visited stays visited there, its quest gone or not (the view keeps the seer's
/// name, ADV-VIS-006), so a finished one is worth 0 to it in every week, as to the original's. The
/// faithful one's choices unchanged but for this: both ask a human ally they give something for
/// what they are short of themselves (CPU-TWN-015, ADV-MKT-009).
pub const POLICY_VERSION: u32 = 46;

/// The next command of `player`, a player the original's computer plays, whatever its `human`
/// says (ADR-0030 points 2, 11; CPU-TRN-001), with its memory `memory` and the caller's stream
/// `rng` (point 8): `None` while another player's level-up holds the game (GAM-DEC-002) and for a
/// battle, whose side the host's battle seat plays (point 7: `h3_battle_ai::choose`, or
/// `choose_fair` in the fair variant, as the player's `GameCommand::Battle`); the answer of a
/// level-up of its own (first, before an errand goes on: since E31 T3g; its own choice since T4b,
/// CPU-SKL-004, [`default_answer`]'s before its first turn, the original's then); the next command
/// of the errand in progress, its dialogs' answers too (CPU-TRN-006, since E31 T3a); an open army
/// dialog's join without room (CPU-ARM-008, since T3b); an own mine's Leave Guards closed at once
/// (CPU-ANS-013, since T4e1); an open meeting's or map garrison's
/// exchange (CPU-ANS-010, since T4b, an errand); an open offer's or choice's answer (CPU-ANS-001
/// to -006, since T4a); an open hire dialog's, Hill Fort's, market's, University's, Tavern's or
/// Altar's (CPU-ANS-006 to -009, since T4b); another open decision's ([`default_answer`],
/// `AI-STUB-6`: one outside its turn, the Seer's); in its turn the
/// next command of the turn's frame (`ai_player_turn` 0x525E80, CPU-TRN-002), the last `EndTurn`;
/// `None` outside its turn. One call, one command: the host applies it as the player's and calls
/// again. Every command is one `apply` accepts (point 3; the property tests assert it); the same
/// state, memory and stream give the same command and memory. The faithful variant: it reads
/// the whole state, its searches with the original computer's fog ([`SearchFog::Computer`]).
// rule: CPU-TRN-001
// Never inlined: the gated benchmark counts the instructions inside it (ADR-0030 point 13).
#[inline(never)]
pub fn choose(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    rng: &mut Rng,
) -> Option<GameCommand> {
    // Its state is the game: what it accepts the game does.
    let digs = |_| true;
    play(
        state,
        rules,
        player,
        memory,
        (rng, SearchFog::Computer),
        &digs,
        Ask::Never,
    )
}

/// The fair variant's next command of `player` (ADR-0030 point 14; CPU-TRN-007), with
/// [`choose`]'s signature: [`choose`]'s port run on `player`'s world of the game
/// ([`GameState::world`]: everything the player may not know replaced by the projection's fact or
/// a plain guess), its searches with the human's fog ([`SearchFog::Human`]: it plans as a human,
/// AI-Q41). The world is built only when [`choose`] would play (none while another player's
/// level-up holds the game, nor outside the player's turn without a level-up, a decision or an
/// errand of its own: what the player may know), its seed drawn from a copy of `rng`, so the
/// policy's own draws keep [`choose`]'s order (as `h3_battle_ai::choose_fair`'s world, E26). Beside
/// the world the port learns one fact of the game, at the moment it would dig on its Grail target:
/// whether its player's own listing gives that dig of its hero where it stands
/// ([`crate::legal_commands`], TWN-DIG-001), which tells its player of an event under the hero and
/// of nothing else the world leaves out (`docs/06-security.md`, "Events"; AI-Q98). Two
/// games that show `player` one projection and one listing give one world and one answer, so one
/// command and one memory; its memory only ever sees these, and a host never hands it to [`choose`]
/// or the other way round.
/// The world numbers its objects anew, but a command names none by index (an exchange's garrison by
/// the open exchange itself since E12 T44), so the command chosen on it is the game's as it stands.
/// Its battles are the host's battle seat's, `h3_battle_ai::choose_fair` (point 7).
// rule: CPU-TRN-007
// Never inlined, as `choose`: the world's cost is part of a command's (ADR-0030 point 13).
#[inline(never)]
pub fn choose_fair(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    rng: &mut Rng,
) -> Option<GameCommand> {
    fair(state, rules, player, memory, rng, Ask::Never)
}

/// [`choose_fair`] for an agent that chooses where its heroes go (E13 T2; ADR-0034): the next
/// command of `player`, or a question first ([`Reply::Question`], [`Memory::question`]) where a
/// hero with points left has planned its walk (CPU-PLN-008; never in a walk's replans). The
/// question stays open, whatever the calls without an answer, until a call gives `answer`, the
/// number of one of its rows ([`GoalQuestion::rows`]):
///
/// - [`OWN`], the first: the port's own choice, its walk as planned. An agent that always takes it
///   plays [`choose_fair`]'s game, command for command, with its memory and its stream at every
///   command;
/// - [`STAY`]: the hero is done for the turn, as one the port has no destination for;
/// - [`PLACES`] on: the port's walk to that place, which keeps it. It makes no replan, and ends
///   where the port's would (the place reached, an object visited or a guard fought on the way,
///   the points spent, a step refused) and where another player's hero comes into sight. A hero
///   with points left is asked again, the next day anew.
///
/// Everything else (the towns, the armies, the trades, the answers) is [`choose_fair`]'s. The
/// question reads the player's world alone, as the choice does.
///
/// # Errors
///
/// [`AnswerError`] for an answer without a question in the player's turn, or of no row: nothing
/// changes.
#[inline(never)]
pub fn choose_or_ask(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    rng: &mut Rng,
    answer: Option<usize>,
) -> Result<Option<Reply>, AnswerError> {
    let asked = |memory: &Memory| {
        (memory
            .question_on(state.day())
            .filter(|_| plays(state, player, memory)))
        .map(GoalQuestion::rows)
    };
    match (asked(memory), answer) {
        (Some(rows), Some(row)) if row >= rows => return Err(AnswerError::NoSuchRow(rows)),
        (Some(_), None) => return Ok(Some(Reply::Question)),
        (None, Some(_)) => return Err(AnswerError::NotAsked),
        _ => {}
    }
    let command = fair(state, rules, player, memory, rng, Ask::Goals(answer));
    let question = || asked(memory).map(|_| Reply::Question);
    Ok(command.map(Reply::Command).or_else(question))
}

/// [`choose_fair`], asking where the heroes go as `ask` says.
fn fair(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    rng: &mut Rng,
    ask: Ask,
) -> Option<GameCommand> {
    if !plays(state, player, memory) {
        return None;
    }
    let world = state.world(rules, player, rng.clone().next_u64());
    if let Some(turn) = memory.today(world.day()) {
        stock::look(&world, rules, player, &mut turn.record.seen);
    }
    let digs = |hero| {
        let reads = (rules.core(), rules.adventure(), state.heroes());
        state.adventure().check_dig(reads, (player, hero)).is_ok()
    };
    play(
        &world,
        rules,
        player,
        memory,
        (rng, SearchFog::Human),
        &digs,
        ask,
    )
}

/// Which computer player a host plays (E31 T6f2, AI-Q90; ADR-0030 points 2, 7 and 14): the
/// faithful original ([`choose`], on the whole state) or the fair variant ([`choose_fair`], on its
/// player's world). A host plays each seat in one variant for its life, the seat's battle sides
/// included (point 7: `h3_battle_ai::choose` or `choose_fair`; a battle's unowned side by its
/// foe's variant, E31 T7b1, AI-Q94): a [`Memory`] carries no variant, so a host never hands one
/// variant's memory to the other. A real game's host gives every seat one variant, the head to
/// head one each player (AI-Q95). The default is the fair variant, the game's own computer player
/// (AI-Q22, decision 3; E31 T7e); the faithful original is a game's option, a target and a ladder
/// opponent, which trains no agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Variant {
    /// The original's computer on the whole state ([`choose`]).
    Faithful,
    /// The original's computer on its player's world ([`choose_fair`]).
    #[default]
    Fair,
}

impl Variant {
    /// The variant's next command of `player`: [`choose`]'s or [`choose_fair`]'s.
    pub fn choose(
        self,
        state: &GameState,
        rules: &GameRuleset,
        player: PlayerId,
        memory: &mut Memory,
        rng: &mut Rng,
    ) -> Option<GameCommand> {
        match self {
            Self::Faithful => choose(state, rules, player, memory, rng),
            Self::Fair => choose_fair(state, rules, player, memory, rng),
        }
    }
}

/// Whether [`play`] may give `player` a command in `state` with `memory`: no other player's
/// level-up holds the game, and the player has a level-up, an errand of today in its memory, an
/// open decision or its turn. It reads only what the player may know ([`choose_fair`]'s world is
/// built only then).
fn plays(state: &GameState, player: PlayerId, memory: &Memory) -> bool {
    !state.waiting_for().is_some_and(|owner| owner != player)
        && (state.is_acting(player)
            || state.has_decision(player)
            || state.level_up(player).is_some()
            || memory.errand_on(state.day()))
}

/// [`choose`]'s port on `state` with the variant's fog `fog` and its player's listing of digs
/// `digs` ([`walk::Ctx::digs`]); none too where `ask` asks and it opened a goal question.
fn play(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    (rng, fog): (&mut Rng, SearchFog),
    digs: &dyn Fn(HeroId) -> bool,
    ask: Ask,
) -> Option<GameCommand> {
    if state.waiting_for().is_some_and(|owner| owner != player) {
        return None;
    }
    if state.level_up(player).is_some() {
        // A level-up one of its own commands opened (an experience a build, a hire or the
        // opening gave at a town's building a hero visits once, TWN-ONC-001), or a battle's: the
        // original's computer answers it inside the call that gained it, before its routine goes
        // on (CPU-TRN-006; the engine refuses every other command meanwhile).
        if let Some(command) = answer::level_up(state, rules, player, memory) {
            return Some(command);
        }
        // Before its first turn: the original's start-up record, which the default answers on.
        return default_answer(state, rules, player).map(|answer| {
            memory.defaulted(true);
            GameCommand::Answer(answer)
        });
    }
    if let Some(command) = turn::errand(state, rules, player, memory, fog) {
        return Some(command);
    }
    if state.has_decision(player) {
        if let Some(command) = turn::join(state, rules, player, memory, fog) {
            return Some(command);
        }
        if let Some(command) = turn::leave_guards(state, player) {
            return Some(command);
        }
        if let Some(command) = turn::meet(state, rules, player, memory, fog) {
            return Some(command);
        }
        if let Some(command) = answer::answer(state, rules, player, memory) {
            return Some(command);
        }
        if let Some(command) = turn::shop(state, rules, player, memory, fog) {
            return Some(command);
        }
        // stub: AI-STUB-6
        return default_answer(state, rules, player).map(|answer| {
            memory.defaulted(false);
            GameCommand::Answer(answer)
        });
    }
    state
        .is_acting(player)
        .then(|| turn::step(state, rules, player, memory, (rng, fog), digs, ask))
        .flatten()
}
