//! E24 M6 T7a (design-m6 §6.55): the two-human hot-seat game that opens each of M6's windows
//! (`clients/map/games/windows-game.txt` on the map of `windows-game.toml`), played headless, what
//! each line did asserted from the engine's view after it: the script says it itself, under the
//! line, in a `#=` comment (the facts of the line's player that the line changed) and, where it
//! changed any, a `#~` comment (the other human's). A line's facts are compared whole: a fact that
//! changed and is not told fails as one told and not changed.

use std::collections::BTreeMap;

use h3_game::GameCommand as EngineCommand;
use h3_protocol::wire::game::{
    ArmyStack, Artifact, Decision, GameAnswer, GameObservation, GameQuery, HireCreature,
};

use super::*;

/// The map of the game: `map/games/windows-game.toml`'s situation.
const SITUATION: &str = include_str!("../../../../../map/games/windows-game.toml");

/// The situation's objects' templates (`Objects.txt`'s lines, identifiers and numbers: no
/// installation read), in its order: the Castle's and the Tower's towns, then each object's.
const TEMPLATES: [&str; 20] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
     001000000000000000000000000000000000000000000000 011111111 011111111 \
     98 0 1 0",
    "AVCtowx0.def 000001110000011110001111111111111111111111111111 \
     001000000000000000000000000000000000000000000000 011111111 011111111 \
     98 2 1 0",
    "AVGpike0.def 001111111011111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 011111111 \
     17 56 0 0",
    "AVGgrff0.def 001111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 011111111 \
     17 25 0 0",
    "AvXAltar.def 001111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 011111111 \
     2 0 0 0",
    "avxfgld.def 000111111111111111111111111111111111111111111111 \
     010000000000000000000000000000000000000000000000 111111111 011111111 \
     213 0 0 0",
    "AVGsieg0.def 001111111111111111111111111111111111111111111111 \
     010000000000000000000000000000000000000000000000 111111111 011111111 \
     106 0 0 0",
    "AVA0062.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000001 \
     5 62 4 0",
    "AVA0020.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000001 \
     5 20 4 0",
    "AVWcent0.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000001 \
     54 14 2 0",
    "AVMsawg0.def 000011110011111111111111111111111111111111111111 \
     010000000000000000000000000000000000000000000000 111111111 000010100 \
     53 0 0 0",
    "AVCgar10.def 000111111111111111111111111111111111111111111111 \
     010000000000000000000000000000000000000000000000 111111111 011111111 \
     33 0 0 0",
    "AVXhilg0.def 001111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000100 \
     35 0 0 0",
    "AvWPike.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000100 \
     54 0 2 0",
    "AVSuniv0.def 000011110000111110001111111111111111111111111111 \
     010000000000000000000000000000000000000000000000 111111111 011111111 \
     104 0 0 0",
    "AVXtvrn0.def 001111111111111111111111111111111111111111111111 \
     010000000000000000000000000000000000000000000000 111111111 011111111 \
     95 0 0 0",
    "AVXpost0.def 001111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000101 \
     99 0 0 0",
    "AVXmktb0.def 001111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 011111111 \
     7 0 0 0",
    "AVXshyd0.def 000111111111111111111111111111111111111111111111 \
     010000000000000000000000000000000000000000000000 011111111 011111111 \
     87 0 0 0",
    "AVWgobl0.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000001 \
     54 84 2 0",
];

/// The windows each human's game opens by the engine's decisions, as `#=` names them (a decision's
/// name whole or its first words). The hero screen, the spell book, the view of the world and
/// the Thieves' Guild hold no decision: their commands and queries say them
/// ([`the_windows_game_opens_each_of_m6_s_windows`]).
const OPENED: [(PlayerId, &[&str]); 2] = [
    (
        RED,
        &[
            "offer Hire",
            "hire 4x",
            "hire 119x",
            "altar",
            "level-up of 1",
            "level-up of 0",
            "market [Sell]",
            "offer Join",
            "army dialog (join)",
            "army dialog (mine)",
            "meeting 1 0",
            "exchange",
            "hill fort",
        ],
    ),
    (
        BLUE,
        &[
            "offer Boat",
            "university",
            "tavern",
            "market [Trade, Transfer]",
            "market [Buy]",
            "meeting 6 3",
        ],
    ),
];

/// What a view says of its player, a value by its fact's name.
type Facts = BTreeMap<String, String>;

/// The resources in the wire's order.
const RESOURCES: [&str; 7] = [
    "wood", "mercury", "ore", "sulfur", "crystal", "gems", "gold",
];

/// An army's stacks, `<slot>:<creature>x<count>` each.
fn army(stacks: &[ArmyStack]) -> String {
    let stack = |s: &ArmyStack| format!("{}:{}x{}", s.slot, s.creature, s.count);
    stacks.iter().map(stack).collect::<Vec<_>>().join(" ")
}

/// An artifact by its id, a scroll with its spell.
fn artifact(a: &Artifact) -> String {
    a.spell
        .map_or_else(|| a.artifact.to_string(), |s| format!("{}/{s}", a.artifact))
}

/// The open decision's name with what tells its window apart.
fn decision(open: Option<&Decision>) -> String {
    match open {
        None => "none".into(),
        Some(Decision::Offer { offer }) => {
            let kind = format!("{:?}", offer.kind);
            let kind = kind.split([' ', '{']).next().unwrap_or_default();
            format!("offer {kind}")
        }
        Some(Decision::LevelUp { level_up }) => format!("level-up of {}", level_up.hero),
        Some(Decision::Meeting { heroes }) => format!("meeting {} {}", heroes[0], heroes[1]),
        Some(Decision::ArmyDialog { group, mine, .. }) => {
            let of = if mine.is_some() { "mine" } else { "join" };
            format!("army dialog ({of}) {}", army(group))
                .trim_end()
                .into()
        }
        Some(Decision::Choice { .. }) => "choice".into(),
        Some(Decision::University { .. }) => "university".into(),
        Some(Decision::Hire { hire }) => {
            let creature = |c: &HireCreature| format!("{}x{}", c.creature, c.count);
            let row: Vec<String> = hire.creatures.iter().map(creature).collect();
            format!("hire {}", row.join(" "))
        }
        Some(Decision::Exchange { army: upper, .. }) => format!("exchange {}", army(upper)),
        Some(Decision::Tavern { .. }) => "tavern".into(),
        Some(Decision::Market { market }) => format!("market {:?}", market.screens),
        Some(Decision::Altar { .. }) => "altar".into(),
        Some(Decision::HillFort { .. }) => "hill fort".into(),
        Some(Decision::Walk { .. }) => "walk".into(),
    }
}

/// The facts of `view`'s player: its treasury, its open decision, its heroes (tile, army and its
/// formation, spell points, level, experience, skills, artifacts), its garrisons' and mines'
/// troops, the boats it sees and the day.
fn facts(view: &GameObservation) -> Facts {
    let mut facts = Facts::new();
    let mut tell = |name: String, value: String| facts.insert(name, value);
    for (name, amount) in RESOURCES.iter().zip(&view.treasury) {
        tell((*name).into(), amount.to_string());
    }
    tell("day".into(), view.day.to_string());
    tell("window".into(), decision(view.decision.as_ref()));
    for hero in &view.adventure.heroes {
        let Some(own) = hero.own.as_ref().filter(|_| hero.owner == view.viewer) else {
            continue;
        };
        let id = hero.id;
        let aboard = if hero.boat.is_some() { " aboard" } else { "" };
        tell(
            format!("hero {id} at"),
            format!("{},{}{aboard}", hero.pos.x, hero.pos.y),
        );
        tell(format!("hero {id} army"), army(&own.army));
        let formation = format!("{:?}", own.formation).to_lowercase();
        tell(format!("hero {id} formation"), formation);
        let details = (view.heroes.iter().find(|h| h.id == id)).and_then(|h| h.details.as_ref());
        let details = details.expect("an own hero's details");
        tell(format!("hero {id} mana"), details.mana.to_string());
        tell(format!("hero {id} level"), details.level.to_string());
        tell(
            format!("hero {id} experience"),
            details.experience.to_string(),
        );
        let primary: Vec<String> = details.primary.iter().map(u8::to_string).collect();
        tell(format!("hero {id} primary"), primary.join(" "));
        let skills = details
            .skills
            .iter()
            .map(|s| format!("{}.{}", s.skill, s.level));
        tell(
            format!("hero {id} skills"),
            skills.collect::<Vec<_>>().join(" "),
        );
        let worn = details.worn.iter().enumerate();
        let worn = worn.filter_map(|(at, a)| Some(format!("{at}:{}", artifact(a.as_ref()?))));
        tell(
            format!("hero {id} worn"),
            worn.collect::<Vec<_>>().join(" "),
        );
        let pack: Vec<String> = details.backpack.iter().map(artifact).collect();
        tell(format!("hero {id} pack"), pack.join(" "));
    }
    let garrisons = view
        .garrisons
        .iter()
        .filter(|g| g.owner == Some(view.viewer));
    for own in garrisons {
        let troops = army(own.garrison.army.as_deref().unwrap_or_default());
        tell(
            format!("garrison {},{}", own.anchor.x, own.anchor.y),
            troops,
        );
    }
    let own = view
        .adventure
        .objects
        .iter()
        .filter(|o| o.owner == Some(view.viewer));
    for (object, guards) in own.filter_map(|o| Some((o, o.guards.as_ref()?))) {
        let troops = army(guards.army.as_deref().unwrap_or_default());
        let (kind, at) = (object.object_type, object.anchor);
        tell(format!("guards of {kind} at {},{}", at.x, at.y), troops);
    }
    for boat in &view.adventure.boats {
        tell(
            format!("boat {},{}", boat.tile.x, boat.tile.y),
            "seen".into(),
        );
    }
    facts
}

/// What changed from `before` to `after`, in the facts' names' order: `<name> <value>`, a fact
/// gone `no <name>`, parted by ` | `.
fn changes(before: &Facts, after: &Facts) -> String {
    let told = |(name, value): (&String, &String)| {
        (before.get(name) != Some(value)).then(|| format!("{name} {value}").trim_end().to_owned())
    };
    let gone = before.keys().filter(|name| !after.contains_key(*name));
    let mut all: Vec<String> = after.iter().filter_map(told).collect();
    all.extend(gone.map(|name| format!("no {name}")));
    all.join(" | ")
}

/// The script played line by line through `hot`: the facts each human's view held last and the
/// script with the comments of what each line did.
struct Telling<'h> {
    hot: HotSeat<'h>,
    run: Run,
    held: [Facts; 2],
    out: String,
    lines: usize,
}

impl<'h> Telling<'h> {
    fn start(hot: HotSeat<'h>) -> Self {
        Self {
            run: Run::start(&hot),
            held: [RED, BLUE].map(|p| seen(&hot, p)),
            out: String::new(),
            lines: 0,
            hot,
        }
    }

    /// `line` played, its `#=`, `#~` and (refused) `#!` comments written.
    fn step(&mut self, line: &Line) {
        let refused = self.run.played().refused;
        if let Err(error) = self.run.step(&mut self.hot, line) {
            panic!("{error}\nplayed:\n{}", self.out);
        }
        self.lines += 1;
        let own = line.step.player();
        let other = if own == RED { BLUE } else { RED };
        for (player, mark) in [(own, "#="), (other, "#~")] {
            let now = seen(&self.hot, player);
            let held = &mut self.held[usize::from(player.raw())];
            let changed = changes(held, &now);
            *held = now;
            if player == own || !changed.is_empty() {
                self.write(format!("{mark} {changed}").trim_end());
            }
        }
        if self.run.played().refused > refused {
            self.write("#! refused");
        }
    }

    fn write(&mut self, line: &str) {
        self.out.push_str(line);
        self.out.push('\n');
    }
}

/// `player`'s facts as its seat's view holds them.
fn seen(hot: &HotSeat<'_>, player: PlayerId) -> Facts {
    facts(hot.seat(player).and_then(|s| s.view.as_ref()).unwrap())
}

/// A cast's line as its windows ask it before it is played: the book's row of the spell and, for a
/// spell with a target, the engine's targets with the line's among them. The spell's cost.
fn asked(hot: &HotSeat<'_>, line: &Line) -> Option<(u16, u16)> {
    let Step::Command(
        player,
        EngineCommand::Cast {
            hero,
            spell,
            target,
        },
    ) = &line.step
    else {
        return None;
    };
    let (hero, spell) = (hero.raw(), spell.raw());
    let Some(GameAnswer::Book { spells, .. }) = hot.query(
        *player,
        GameQuery::Book {
            hero,
            moved: Vec::new(),
        },
    ) else {
        panic!("line {}: no book", line.number);
    };
    let row = spells.unwrap().into_iter().find(|s| s.spell == spell);
    if let Some(at) = target {
        let query = GameQuery::CastTargets { hero, spell };
        let Some(GameAnswer::CastTargets {
            targets, refused, ..
        }) = hot.query(*player, query)
        else {
            panic!("line {}: no targets", line.number);
        };
        assert_eq!(refused, None, "line {}", line.number);
        let listed = |t: &Pos| (t.x, t.y, t.level) == (at.x, at.y, at.level);
        assert!(
            targets.iter().any(listed),
            "line {}: {targets:?}",
            line.number
        );
    }
    Some((hero, row.unwrap().cost))
}

#[test]
fn the_windows_game_opens_each_of_m6_s_windows() {
    // E24 M6 T7a (design-m6 §6.55; M6's exit): `clients/map/games/windows-game.txt` whole, every
    // line accepted and what it did as the script tells it, each seat's view the engine's
    // projection after every line, the replay verified and its final hash pinned (the window
    // game's, T7b), each human's record read by the record player's reader, each view's pictures as
    // told; on the installation's archives each human's game drawn as on the file.
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("windows-game", SITUATION, &TEMPLATES);
    let game = begin(&file.0, None, (0, UNLIMITED), &rules).unwrap();
    let script = crate::files::default_map().join("games/windows-game.txt");
    let text = std::fs::read_to_string(script).unwrap();
    let leaked: &'static GameRuleset = Box::leak(Box::new(rules.clone()));
    let mut telling = Telling::start(HotSeat::start(&game, leaked).unwrap());
    let mut casts = 0;
    let told = |l: &&str| !["#=", "#~", "#!"].iter().any(|mark| l.starts_with(mark));
    for raw in text.lines().filter(told) {
        telling.write(raw);
        let Some(line) = parse(raw).unwrap().pop() else {
            continue;
        };
        let cast = asked(&telling.hot, &line);
        let mana = |telling: &Telling<'_>, hero: u16| -> u16 {
            let held = &telling.held[usize::from(line.step.player().raw())];
            held[&format!("hero {hero} mana")].parse().unwrap()
        };
        let before = cast.map(|(hero, _)| mana(&telling, hero));
        telling.step(&line);
        if let (Some((hero, cost)), Some(before)) = (cast, before) {
            assert_eq!(
                mana(&telling, hero),
                before - cost,
                "`{raw}`: the book's cost"
            );
            casts += 1;
        }
        // A battle held is the battle client's seat's: checked once it is handed back.
        if telling.hot.fighting().is_none() {
            crate::hot_seat::tests::views_are_the_engine_s(&telling.hot, &rules);
        }
        // The Tavern's dialog's own questions: its rumour, its Thieves' Guild's rankings.
        if telling.held[1]["window"] == "tavern" {
            let guild = telling.hot.query(BLUE, GameQuery::ThievesGuild);
            assert!(matches!(
                guild,
                Some(GameAnswer::ThievesGuild { guild: Some(_) })
            ));
            let rumour = telling.hot.query(BLUE, GameQuery::Rumour);
            assert!(matches!(
                rumour,
                Some(GameAnswer::Rumour { rumour: Some(_) })
            ));
        }
    }
    let Telling {
        hot,
        run,
        out,
        lines,
        ..
    } = telling;
    // What each line did, as the script says: else the script as it was played is written beside
    // the map's temporary file, to be read against the rules and kept.
    if out != text {
        let played = std::env::temp_dir().join("windows-game.txt");
        std::fs::write(&played, &out).unwrap();
        let (k, (is, says)) = (out.lines().zip(text.lines()).enumerate())
            .find(|(_, (is, says))| is != says)
            .unwrap_or((0, ("", "(its end)")));
        panic!(
            "line {}: `{is}`, the script says `{says}`; {}",
            k + 1,
            played.display()
        );
    }
    for (player, windows) in OPENED {
        let mut mine = false;
        let opened: Vec<&str> = (out.lines())
            .filter_map(|l| {
                if l.starts_with(|c: char| c.is_ascii_digit()) {
                    mine = l.starts_with(&player.raw().to_string());
                }
                let told = l.strip_prefix("#= ").filter(|_| mine)?;
                told.split(" | ").find_map(|f| f.strip_prefix("window "))
            })
            .collect();
        for window in windows {
            let found = opened.iter().any(|o| o.starts_with(window));
            assert!(found, "colour {}: {window} in {opened:?}", player.raw());
        }
    }
    assert_eq!(casts, 4);
    let played = run.finish(&hot, lines);
    assert_eq!(
        played.lines.last().unwrap(),
        "81 lines: 87 commands accepted, 0 refused, 2 battles; day 5"
    );
    // The game itself pinned: the replay's final hash, the window game's (T7b). When it moves (a
    // change of the engine's rules or of play's input), the window file is run again.
    // 2026-12-28: moved by the adventure state hash v37 (each town's place in its owner's list)
    // alone, the commands and the day the same.
    // E24's last task, the join with `master` (2026-12-29): moved by the game state hash v52 (the week's and the
    // month's names) alone, the commands and the day the same.
    assert_eq!(
        verified(&hot, &game, &rules),
        (89, 5, 0x8c3d_b663_bf3a_b154)
    );
    let bytes = std::fs::read(&file.0).unwrap();
    for k in 0..2 {
        let text = hot.record(PlayerId::new(k)).unwrap();
        let loaded = h3_map_view::engine::load(&text, &bytes, &rules).unwrap();
        assert_eq!(loaded.first().unwrap().viewer, k);
    }
    crate::hot_seat::tests::told_as_the_file(&hot, &file.0);
    if crate::files::default_install().join("Data").exists() {
        told_as_drawn(&hot, &file.0, &rules);
    }
}
