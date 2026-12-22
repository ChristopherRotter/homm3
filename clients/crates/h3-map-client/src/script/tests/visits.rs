//! Common visits as play's window answers them (E24 M6 T8, R1-1, R1-2, R1-4; design-m6 §6.53):
//! Red's step onto an object, its question laid out from the session's frames (`paint::live_walks`),
//! asked where the find is told (`paint::asked_at`), answered by its OK (`window::wire_answer`) and
//! the answer's reply laid out again, as `window`'s loop does; its texts the installation's
//! (skipped without it).

use std::sync::Arc;

use h3_map_view::asks::Ask;
use h3_map_view::hover::Hover;
use h3_map_view::notice::Notice;
use h3_map_view::reach::Pick;
use h3_map_view::scholar;
use h3_protocol::wire::game::{Answer, Decision, GameCommand, HireAnswer, Object, Pos as WirePos};
use h3_ui::message::MessageBox;
use h3_ui::text::Args;

use super::*;
use crate::paint::{self, Assets, Painter};

/// `Objects.txt`'s lines (the identifiers and numbers alone): a Guardhouse, a Refugee Camp, the
/// random dwellings of level 1 and of level 3.
const GUARDHOUSE: &str = "AVGpike0.def 001111111011111111111111111111111111111111111111 \
    100000000000000000000000000000000000000000000000 111111111 011111111 17 56 0 0";
const CAMP: &str = "AVGrefg0.def 001111111111111111111111111111111111111111111111 \
    100000000000000000000000000000000000000000000000 111111111 011111111 78 0 0 0";
const RANDOM_1: &str = "avrcgen1.def 001111110011111111111111111111111111111111111111 \
    110000000000000000000000000000000000000000000000 111111111 011111111 217 0 0 0";
const RANDOM_3: &str = "avrcgen3.def 001111110011111111111111111111111111111111111111 \
    110000000000000000000000000000000000000000000000 111111111 011111111 217 2 0 0";

/// A Marksmen's stack and one of each of six other creatures: an army with no room.
const FULL: &str = "[[3, 5], [5, 1], [7, 1], [9, 1], [11, 1], [13, 1], [15, 1]]";
const ROOM: &str = "[[3, 5]]";

/// The object of `template` just north of Red's hero with the army `army`.
fn beside(name: &str, template: &str, army: &str) -> MapFile {
    let def = template.split(' ').next().unwrap();
    let text = format!(
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{{ at = [5, 5], class = 2, map_army = {army} }}, \
         {{ at = [32, 32], owner = 1 }}]\n\
         view = [0, 0, 0]\nobjects = [{{ def = \"{def}\", at = [5, 4] }}]\n"
    );
    MapFile::with(name, &text, &[template])
}

/// The texts a box shows, its buttons' none.
fn texts(shown: &MessageBox) -> Vec<String> {
    shown.shown.texts.values().cloned().collect()
}

/// Red's view of a game: its host, what draws it, its start's mouse-over and what its walks asked.
struct View<'a> {
    hot: HotSeat<'a>,
    rules: &'a GameRuleset,
    painter: Painter<'a>,
    hover: Option<Arc<Hover>>,
    walks: usize,
    opened: Vec<(usize, Decision)>,
}

/// What a step told: the question and its box's texts, or the boxes a find shows; the boxes before
/// the question.
#[derive(Debug)]
struct Told {
    ask: Option<Ask>,
    texts: Vec<String>,
    first: Vec<String>,
}

impl<'a> View<'a> {
    fn new(assets: &'a Assets<'a>, game: &Game, rules: &'a GameRuleset) -> Self {
        let hot = HotSeat::start(game, rules).unwrap();
        let (record, live) = hot.since(RED, None).unwrap();
        let (setup, _) = paint::for_live(assets, (record, rules, live), "Red".into()).unwrap();
        Self {
            hot,
            rules,
            painter: setup.painter,
            hover: setup.start.hover.clone(),
            walks: 0,
            opened: Vec::new(),
        }
    }

    /// The one object of the map's the view shows.
    fn object(&self) -> Object {
        let view = self.hot.seat(RED).unwrap().view.as_ref().unwrap();
        view.adventure.objects[0].clone()
    }

    fn command(&mut self, command: GameCommand) {
        assert_eq!(
            self.hot.play(RED, command.clone()).unwrap(),
            None,
            "{command:?}"
        );
    }

    /// The finds the record tells now.
    fn finds(&mut self) -> Vec<h3_map_view::timeline::Found> {
        let (record, live) = self.hot.since(RED, None).unwrap();
        let (_, finds) = paint::live_walks(
            &mut self.painter,
            (record, self.rules, live),
            (self.hover.as_deref(), &self.opened),
            "Red".into(),
        )
        .unwrap();
        finds
    }

    /// Red's hero walked onto `to`: what its visit tells.
    fn step(&mut self, to: WirePos) -> Told {
        let (ours, _) = hero(&self.hot, RED);
        self.command(crate::hot_seat::tests::walk(ours, vec![to]));
        let known = self.walks;
        self.walks += 1;
        if let Some(decision) = self.hot.decision(RED) {
            self.opened.push((known, decision));
        }
        let finds = self.finds();
        let Some(found) = finds.iter().find(|f| f.walk == Some(known)) else {
            return Told {
                ask: None,
                texts: Vec::new(),
                first: Vec::new(),
            };
        };
        let asked = self.opened.iter().find(|(w, _)| *w == known);
        let numbered =
            asked.map(|(_, d)| h3_map_view::engine::Creatures::new(self.rules).decision(d));
        let hover = self.hover.as_deref().unwrap();
        Told {
            ask: numbered.and_then(|d| paint::asked_at(&d, (hover, found.at)).map(|(_, a)| a)),
            texts: match &found.ask {
                Some(question) => texts(&question.asked),
                None => found.first.iter().flat_map(|(b, _)| texts(b)).collect(),
            },
            first: found.first.iter().flat_map(|(b, _)| texts(b)).collect(),
        }
    }

    /// The visit's question's OK, as the window answers it: its reply's boxes' texts.
    fn ok(&mut self, told: &Told) -> Vec<String> {
        let (walk, decision) = self.opened.last().cloned().unwrap();
        let notice = matches!(told.ask, Some(Ask::Notice(_)));
        let answer = crate::window::wire_answer(&decision, Pick::Yes, notice).unwrap();
        self.command(GameCommand::Answer { answer });
        let finds = self.finds();
        let found = finds.iter().find(|f| f.walk == Some(walk)).unwrap();
        let reply = found.ask.as_ref().unwrap().yes.as_ref().unwrap();
        reply.boxes.iter().flat_map(|(b, _)| texts(b)).collect()
    }
}

/// The entrance `object` is visited on, of the tiles beside Red's hero: the first cell its view's
/// mask names.
fn entrance(object: &Object) -> WirePos {
    let bit = (0..48_u16)
        .find(|b| object.visitable.0 >> b & 1 == 1)
        .unwrap();
    WirePos {
        x: object.anchor.x - bit % 8,
        y: object.anchor.y - bit / 8,
        level: object.anchor.level,
    }
}

const NORTH: WirePos = WirePos {
    x: 5,
    y: 4,
    level: 0,
};
const HOME: WirePos = WirePos {
    x: 5,
    y: 5,
    level: 0,
};

#[test]
fn a_guardhouse_s_yes_tells_what_became_of_its_pikemen() {
    // R1-2: Red's own Guardhouse's fourteen Pikemen joined (GENRLTXT 424), none left at the next
    // visit (423); an army with no room refused (426): each one box after the OK.
    with_assets(|assets| {
        let rules = h3_battle_client::maps::rules().unwrap();
        let said = |key: &str, count: i64| {
            let name = assets
                .tables
                .texts
                .text("creature.0", &Args::new().count(2));
            let args = Args::new().number("amount", count).text("creature", &name);
            assets.tables.texts.text(key, &args)
        };
        let file = beside("visit-guardhouse", GUARDHOUSE, ROOM);
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut view = View::new(assets, &game, &rules);
        let asked = view.step(NORTH);
        assert!(
            matches!(asked.ask, Some(Ask::Hire { dwelling: 56, .. })),
            "{asked:?}"
        );
        assert_eq!(view.ok(&asked), [said("map.ask.joined", 14)]);
        view.step(HOME);
        let asked = view.step(NORTH);
        assert_eq!(view.ok(&asked), [said("map.ask.none", 0)]);
        let file = beside("visit-guardhouse-full", GUARDHOUSE, FULL);
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut view = View::new(assets, &game, &rules);
        let asked = view.step(NORTH);
        assert_eq!(view.ok(&asked), [said("map.ask.no-room", 14)]);
    });
}

#[test]
fn a_random_dwelling_s_hire_is_accepted_under_its_drawn_name() {
    // R1-1: a random dwelling of level 1 and one of level 3 asked by what each became (its class,
    // its own name), its OK the engine's accept: the first's creatures join with their box, the
    // second's hire dialog opens. Before, a visit's notice, whose OK declined the offer.
    with_assets(|assets| {
        let rules = h3_battle_client::maps::rules().unwrap();
        for (name, template, free) in [
            ("visit-random-1", RANDOM_1, true),
            ("visit-random-3", RANDOM_3, false),
        ] {
            let file = beside(name, template, ROOM);
            for seed in 1..10 {
                let game = begin(&file.0, Some(&[0]), (seed, UNLIMITED), &rules).unwrap();
                let mut view = View::new(assets, &game, &rules);
                let object = view.object();
                let id = h3_kernel::Handle::from_raw(object.object_type);
                let key = &rules.adventure().object_type(id).unwrap().key;
                let (class, subclass) = h3_map_view::engine::dwelling_class(key.as_str()).unwrap();
                let asked = view.step(entrance(&object));
                // The Tower's of level 3 is the Golem Factory (class 20), whose golems of level 5
                // and 6 guard it: the guards' question first, under its own name too.
                let as_drawn = match asked.ask {
                    Some(Ask::Hire { dwelling, .. }) => (17, dwelling),
                    Some(Ask::Guarded {
                        dwelling,
                        several: true,
                        ..
                    }) => (20, dwelling),
                    _ => panic!("{key:?}: {asked:?}"),
                };
                assert_eq!(as_drawn, (class, subclass), "{key:?}");
                let names = if class == 17 {
                    "dwelling1"
                } else {
                    "dwelling4"
                };
                let family = format!("{names}.{subclass}");
                let named = assets.tables.texts.text(&family, &Args::new());
                assert!(asked.texts[0].contains(&named), "{named}: {asked:?}");
                if class == 20 {
                    continue;
                }
                let boxes = view.ok(&asked);
                assert_eq!(boxes.len(), usize::from(free), "{key:?}: {boxes:?}");
                let open = view.hot.decision(RED);
                assert_eq!(
                    matches!(open, Some(Decision::Hire { .. })),
                    !free,
                    "{open:?}"
                );
            }
        }
    });
}

#[test]
fn a_refugee_camp_bought_empty_is_deserted() {
    // R1-4: every creature of a camp bought, the hero back the same week: ADVEVENT 44's box with
    // the camp's name.
    with_assets(|assets| {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = beside("visit-camp", CAMP, ROOM);
        // A seed whose creature Red's treasury pays for whole.
        let bought = (1..40).any(|seed| {
            let game = begin(&file.0, Some(&[0]), (seed, UNLIMITED), &rules).unwrap();
            let mut view = View::new(assets, &game, &rules);
            let asked = view.step(NORTH);
            assert!(matches!(asked.ask, Some(Ask::Recruit(_))), "{asked:?}");
            assert_eq!(view.ok(&asked), Vec::<String>::new());
            let Some(Decision::Hire { hire }) = view.hot.decision(RED) else {
                panic!("{:?}", view.hot.decision(RED));
            };
            let sold = &hire.creatures[0];
            let treasury = treasury(&view.hot, RED);
            if !sold.cost.iter().all(|c| {
                i64::from(c.amount) * i64::from(sold.count)
                    <= i64::from(treasury[usize::from(c.resource)])
            }) {
                return false;
            }
            for answer in [
                HireAnswer::Buy {
                    creature: sold.creature,
                    amount: sold.count,
                },
                HireAnswer::Close {},
            ] {
                if view.hot.decision(RED).is_some() {
                    let answer = Answer::Hire { answer };
                    view.command(GameCommand::Answer { answer });
                }
            }
            view.step(HOME);
            let told = view.step(NORTH);
            assert!(told.ask.is_none() && view.hot.decision(RED).is_none());
            let camp = assets.tables.texts.text("object.78", &Args::new());
            let args = Args::new().text("camp", &camp);
            assert_eq!(
                told.texts,
                [assets.tables.texts.text("map.find.deserted", &args)]
            );
            assert!(told.texts[0].contains(&camp));
            true
        });
        assert!(bought, "no seed's camp is affordable");
    });
}

#[test]
fn what_scholar_taught_comes_in_a_box_before_the_meeting() {
    // R3-4 (design-m6 §6.54, `meeting_scholar` 0x4A2940): Red's hero (Basic Scholar) onto another
    // of its heroes, named by the map: the box of what both learned, with Scholar's and the spells'
    // pictures by their captions, then the meeting's window; onto an ally's the visitor's own half,
    // none where the ally alone learned (MCL-STUB-136); without the skill none.
    with_assets(|assets| {
        let rules = h3_battle_client::maps::rules().unwrap();
        let plain = |key: &str| assets.tables.texts.text(key, &Args::new());
        let of = |key: &str, hero: &str| {
            let args = Args::new().text("hero", hero);
            assets.tables.texts.text(key, &args)
        };
        let met = |name: &str, (skills, ours): (&str, &str), (owner, theirs): (u8, &str)| {
            let text = format!(
                "size = 36\nterrain = \"grass\"\nteams = [0, 0, 1, 2, 3, 4, 5, 6]\n\
                 teams_in_map = true\nview = [0, 0, 0]\nheroes = [\n\
                 {{ at = [5, 5], class = 2, name = \"Ada\", map_army = [[3, 5]], \
                 map_secondary = {skills}, spells = {ours} }},\n\
                 {{ at = [5, 4], owner = {owner}, class = 2, name = \"Ben\", \
                 map_army = [[3, 5]], map_secondary = [[7, 1]], spells = {theirs} }},\n\
                 {{ at = [32, 32], owner = 2 }}]\n"
            );
            let file = MapFile::with(name, &text, &[]);
            let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
            let mut view = View::new(assets, &game, &rules);
            let told = view.step(NORTH);
            assert!(
                matches!(told.ask, Some(Ask::Notice(Notice::Meeting))),
                "{told:?}"
            );
            told.first
        };
        let (haste, slow) = (plain("spell.53"), plain("spell.54"));
        let level = format!("{} {}", plain("skill-level.0"), plain("secondary-skill.18"));
        let [studied, learns, from, teaches, to, comma, stop] = scholar::KEYS;
        let learnt = plain(learns) + &slow + &of(from, "Ben");
        let taught = plain(teaches) + &haste + &of(to, "Ben");
        let both = learnt.clone() + &plain(comma) + &plain("map.hint.and") + &taught;
        let said = |what: &str| of(studied, "Ada") + what + &plain(stop);
        let adept = ("[[18, 1]]", "[53]");
        let shown = met("scholar-own", adept, (0, "[54]"));
        assert_eq!(shown[0], said(&both));
        assert!(shown.contains(&level), "{shown:?}");
        let ally = met("scholar-ally", adept, (1, "[54]"));
        assert_eq!(ally[0], said(&learnt));
        let alone = met("scholar-alone", ("[[18, 1]]", "[53, 54]"), (1, "[54]"));
        assert_eq!(alone, [""; 0]);
        let unskilled = met("scholar-none", ("[[7, 1]]", "[53]"), (0, "[54]"));
        assert_eq!(unskilled, [""; 0]);
    });
}
