use super::*;

use alloc::string::ToString;
use alloc::vec;

use crate::art::{COAST_BIT, ObjectArt, Piece, TemplateArt};
use crate::live::{Drawn, Explored, Facing, LiveHero, LiveObject, Moment, Walking};
use crate::objects::{Shape, Shapes};
use crate::tables;

/// The committed table's `[map.sound]`, as written.
fn art() -> SoundArt {
    let text = include_str!("../../../../map/assets/base.toml");
    tables::parse(text).unwrap().map.unwrap().sound.unwrap()
}

/// The committed tables' records.
fn records() -> Records {
    rules().records
}

/// The committed tables' sound rules.
pub(crate) fn rules() -> SoundRules {
    let text = include_str!("../../../../map/assets/base.toml");
    tables::load(&[tables::parse(text).unwrap()], "base")
        .unwrap()
        .sound
        .unwrap()
}

/// Tiles of a `size` map on one level: each tile's terrain and sound by its coordinates, no hero.
pub(crate) fn tiles(
    size: i32,
    terrain: impl Fn(i32, i32) -> u8,
    sound: impl Fn(i32, i32) -> Option<u8>,
) -> TileSounds {
    let mut terrains = Vec::new();
    let mut sounds = Vec::new();
    for y in 0..size {
        for x in 0..size {
            terrains.push(terrain(x, y));
            sounds.push(sound(x, y));
        }
    }
    TileSounds {
        size,
        levels: 1,
        terrains,
        roads: Vec::new(),
        sounds,
        heroes: Vec::new(),
    }
}

/// A sound state over `tiles` with the committed rules.
pub(crate) fn sound(tiles: TileSounds) -> Sound {
    sound_with(tiles, Bugs::Fixed)
}

/// The same with the original's shared bits or the client's set (MCL-Q8).
fn sound_with(tiles: TileSounds, bugs: Bugs) -> Sound {
    Sound::new(Arc::new(rules()), Arc::new(tiles), bugs)
}

fn pos(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

fn names(cues: &[(u32, Cue)]) -> Vec<String> {
    cues.iter().map(|(t, c)| line(*t, c)).collect()
}

#[test]
fn the_tables_sounds_are_the_originals() {
    let r = rules();
    assert_eq!(r.loops.len(), 70);
    assert_eq!(
        (r.loops[0].as_str(), r.loops[69].as_str()),
        ("LoopAnim.wav", "loopocea.wav")
    );
    let music: Vec<(u8, &str)> = r.music.iter().map(|(c, n)| (*c, n.as_str())).collect();
    assert_eq!(
        music,
        [
            (0, "Dirt"),
            (1, "Sand"),
            (2, "Grass"),
            (3, "Snow"),
            (4, "Swamp"),
            (5, "Rough"),
            (6, "Underground"),
            (7, "Lava"),
            (8, "Water")
        ]
    );
    assert_eq!(r.steps.len(), 10);
    assert_eq!(
        (r.steps[&0].as_str(), r.steps[&9].as_str()),
        ("horse00.wav", "horse09.wav")
    );
    assert_eq!(r.flying, "horse10.wav");
    // The roads' (E24 L11, MCL-Q11 (c)): each terrain's but the water's, in no list the map loads.
    let roads: Vec<(u8, &str)> = r.roads.iter().map(|(c, n)| (*c, n.as_str())).collect();
    assert_eq!(
        (roads[0], roads[7]),
        ((0, "horse20.wav"), (7, "horse27.wav"))
    );
    assert_eq!((roads.len(), roads[8]), (9, (9, "horse29.wav")));
    assert_eq!(r.road_wavs().len(), 9);
    assert!(r.road_wavs().iter().all(|name| !r.wavs().contains(name)));
    // The loops, the step sounds, the flying one, (E24 M3 T6b1) the buttons' press, (E24 M3 T5b2)
    // the day's status window's, (E24 M4 T1a) the week's and the month's message's, (E24 M4
    // T2c) a level-up's dialog's, (E24 M4 T2d3) Summon Boat's and (E24 M4 T4a) an object taken's:
    // the seven pickups' and a monster's removal's; (E24 M5 T5) a hot seat's cover's, (part
    // five) a turn's warning's; (E24 M5 T9b) the visits' 22 and a guarded mine's; (E24 M6 T5d1)
    // Fly's and Water Walk's; (E24 M6 T5d2b1) Town Portal's (and, E24 M6 T5e, Dimension Door's),
    // (E24 M6 T5e) Scuttle Boat's; (E24 M8 T5b2c4b) a chat line's and a system line's; (E24 M6
    // T5f1) Visions' and Disguise's.
    assert_eq!(r.wavs().len(), 129);
    assert_eq!(
        r.effects,
        [
            "button.wav",
            "newday.wav",
            "newweek.wav",
            "newmonth.wav",
            "NewWeek.wav",
            "timeover.wav",
            "chat.wav",
            "sysmsg.wav",
            "playexit.wav",
            "nwherolv.wav",
            "summboat.wav",
            "flyspell.wav",
            "watrwalk.wav",
            "telptout.wav",
            "scutboat.wav",
            "visions.wav",
            "disguise.wav",
            "pickup01.wav",
            "pickup02.wav",
            "pickup03.wav",
            "pickup04.wav",
            "pickup05.wav",
            "pickup06.wav",
            "pickup07.wav",
            "killfade.wav",
            "Mystery.wav",
            "Nomad.wav",
            "Treasure.wav",
            "Cavehead.wav",
            "Morale.wav",
            "Expernce.wav",
            "Lighthouse.wav",
            "Luck.wav",
            "Rogue.wav",
            "Military.wav",
            "Dragon.wav",
            "Genie.wav",
            "GetProtection.wav",
            "Gazebo.wav",
            "Faerie.wav",
            "flagmine.wav",
            "Store.wav",
            "Chest.wav",
            "Quest.wav",
            "Graveyard.wav",
            "Temple.wav",
            "Danger.wav",
            "mystery.wav"
        ]
    );
    // A visit's sound by the class (E24 M5 T9b, `visit_sound` 0x4AB410): a chest's, an
    // artifact's, a mine's by its guards; none for a resource, a monster, a town.
    let visit = |class, guarded| r.visit(class, guarded);
    assert_eq!(
        (visit(101, false), visit(82, true), visit(5, false)),
        (Some("Chest.wav"), Some("Chest.wav"), Some("Treasure.wav"))
    );
    assert_eq!(
        (visit(53, false), visit(53, true), visit(215, false)),
        (
            Some("flagmine.wav"),
            Some("mystery.wav"),
            Some("Cavehead.wav")
        )
    );
    assert_eq!(
        (visit(79, false), visit(54, true), visit(98, false)),
        (None, None, None)
    );
    assert_eq!(r.button.as_deref(), Some("button.wav"));
    let volumes: Vec<u8> = (0..5).map(|d| r.volume(d)).collect();
    assert_eq!(volumes, [32, 28, 20, 10, 0]);
    assert_eq!(
        (
            r.records.game_class(202),
            r.records.game_class(220),
            r.records.game_class(5)
        ),
        (158, 53, 5)
    );
    // `tile_ambient_sound`'s switch: by class, subclass, a dwelling's creature, a mine's type.
    for (class, subclass, map_class, want) in [
        (4, 0, 4, Some(2)),
        (16, 6, 16, Some(23)),
        (16, 7, 16, None),
        (20, 0, 20, Some(43)),
        (20, 1, 20, Some(12)),
        (33, 1, 33, Some(25)),
        (99, 0, 221, Some(26)),
        (8, 0, 8, None),
        // A dwelling: subclass 56's creature 0 (Pikemen), 0's 106, 7's 112, 59's 118 (none), past
        // the table's 80.
        (17, 56, 17, Some(36)),
        (17, 0, 17, Some(33)),
        (17, 7, 17, Some(46)),
        (17, 59, 17, Some(42)),
        (17, 200, 17, Some(42)),
        // A mine by type, abandoned (RoE's subclass 7, AB's 220), a type past the table's.
        (53, 0, 53, Some(24)),
        (53, 6, 53, Some(29)),
        (53, 7, 53, Some(7)),
        (53, 0, 220, Some(7)),
        (53, 9, 53, None),
    ] {
        assert_eq!(
            r.entrance(class, subclass, map_class),
            want,
            "{class}, {subclass}"
        );
    }
}

#[test]
fn the_tables_sounds_break_no_rule() {
    let fails = |change: fn(&mut SoundArt)| {
        let mut a = art();
        change(&mut a);
        SoundRules::new(&a, records(), BTreeMap::new(), BTreeMap::new()).unwrap_err()
    };
    assert_eq!(
        fails(|a| a.loops[0] = "LoopAnim".into()),
        "`LoopAnim` is not a .WAV name"
    );
    assert_eq!(
        fails(|a| a.flying = ".wav".into()),
        "`.wav` is not a .WAV name"
    );
    // A visit's sound's name (E24 M5 T9b) too.
    assert_eq!(
        fails(|a| a.visits[0].sound = "Mystery".into()),
        "`Mystery` is not a .WAV name"
    );
    // A class two entries name plays the first's; without a guarded mine's, a mine's own.
    let mut a = art();
    a.visits.push(VisitSound {
        classes: vec![101, 79],
        sound: "x.wav".into(),
    });
    a.guarded_mine = None;
    let r = SoundRules::new(&a, records(), BTreeMap::new(), BTreeMap::new()).unwrap();
    assert_eq!(
        (r.visit(101, false), r.visit(79, false), r.visit(53, true)),
        (Some("Chest.wav"), Some("x.wav"), Some("flagmine.wav"))
    );
    assert_eq!(
        fails(|a| a.creature_default = "nope.wav".into()),
        "`nope.wav` is not one of the loops"
    );
    assert_eq!(
        fails(|a| a.loops.push("LOOPANIM.WAV".into())),
        "`LoopAnim.wav` is named twice among the loops"
    );
    for change in [
        |a: &mut SoundArt| a.shore = "x.wav".into(),
        |a: &mut SoundArt| a.objects[0].sound = "x.wav".into(),
        |a: &mut SoundArt| a.mines[0] = "x.wav".into(),
        |a: &mut SoundArt| a.abandoned = "x.wav".into(),
        |a: &mut SoundArt| a.blocking[0].sound = "x.wav".into(),
        |a: &mut SoundArt| a.ground_loops[0].sound = "x.wav".into(),
        |a: &mut SoundArt| a.creatures[0].sound = "x.wav".into(),
    ] {
        assert_eq!(fails(change), "`x.wav` is not one of the loops");
    }
    assert_eq!(
        fails(|a| a.volumes = vec![1, 2, 3]),
        "3 volumes, not one for each distance 0 to 3"
    );
    assert_eq!(
        fails(|a| a.loops = (0..257).map(|i| format!("l{i}.wav")).collect()),
        "257 loops, more than 256"
    );
    // A step sound's name is checked too; a ground class without a loop is none.
    let mut steps = BTreeMap::new();
    steps.insert(0, "horse00".to_string());
    assert_eq!(
        SoundRules::new(&art(), records(), BTreeMap::new(), steps.clone()).unwrap_err(),
        "`horse00` is not a .WAV name"
    );
    assert_eq!(
        rules().with_roads(steps).unwrap_err(),
        "`horse00` is not a .WAV name"
    );
}

#[test]
fn the_tables_with_and_without_sound() {
    let text = include_str!("../../../../map/assets/base.toml");
    let t = tables::load(&[tables::parse(text).unwrap()], "base").unwrap();
    let sounds = t.sounds();
    // Since E24 M3 T5b2 the day's status window's sound among them, since T6b1 the buttons', since
    // E24 M4 T1a the week's and the month's message's, since T2c a level-up's dialog's, since T2d3
    // Summon Boat's, since T4a the pickups' and a monster's removal's (`Loop::take`'s cues), since
    // E24 M5 T5 part five a turn's warning's, since E24 M6 T5d1 Fly's and Water Walk's, since
    // T5d2b1 Town Portal's, since E24 M8 T5b2c4b the chat's two, since E24 M6 T5e Scuttle Boat's
    // (Dimension Door's is Town Portal's), since E24 M6 T5f1 Visions' and Disguise's.
    // Since E24 L11 the roads' nine step sounds.
    assert_eq!(sounds.len(), 136);
    assert!(
        sounds.contains("SCUTBOAT") && sounds.contains("VISIONS") && sounds.contains("DISGUISE")
    );
    assert!(
        (1..=7).all(|i| sounds.contains(&format!("PICKUP0{i}"))) && sounds.contains("KILLFADE")
    );
    assert!(sounds.contains("LOOPANIM") && sounds.contains("HORSE10") && sounds.contains("NEWDAY"));
    assert!(sounds.contains("BUTTON") && sounds.contains("NEWWEEK") && sounds.contains("NEWMONTH"));
    // Without a level-up's sound (E24 M4 T2c) none of its own.
    let silent = text.replace("sound = \"nwherolv.wav\"", "sound = \"\"");
    let quiet = tables::load(&[tables::parse(&silent).unwrap()], "base").unwrap();
    assert_eq!(quiet.sounds().len(), 135);
    // Nor without Summon Boat's (E24 M4 T2d3).
    let silent = text.replace("summon_boat = \"summboat.wav\"", "summon_boat = \"\"");
    let quiet = tables::load(&[tables::parse(&silent).unwrap()], "base").unwrap();
    assert_eq!(quiet.sounds().len(), 135);
    // Nor without a monster's removal's (E24 M4 T4a).
    let silent = text.replace("killfade = \"killfade.wav\"", "killfade = \"\"");
    let quiet = tables::load(&[tables::parse(&silent).unwrap()], "base").unwrap();
    assert_eq!(quiet.sounds().len(), 135);
    assert!(!quiet.sounds().contains("KILLFADE"));
    // Nor without a turn's warning's (E24 M5 T5 part five).
    let silent = text.replace("sound = \"timeover.wav\"", "sound = \"\"");
    let quiet = tables::load(&[tables::parse(&silent).unwrap()], "base").unwrap();
    assert_eq!(quiet.sounds().len(), 135);
    assert!(!quiet.sounds().contains("TIMEOVER"));
    // Nor without Fly's and Water Walk's (E24 M6 T5d1), and Town Portal's (T5d2b1) and Dimension
    // Door's (T5e: the same).
    let silent = text
        .replace("fly = \"flyspell.wav\"", "fly = \"\"")
        .replace("water_walk = \"watrwalk.wav\"", "water_walk = \"\"")
        .replace("town_portal = \"telptout.wav\"", "town_portal = \"\"")
        .replace("dimension_door = \"telptout.wav\"", "dimension_door = \"\"");
    let quiet = tables::load(&[tables::parse(&silent).unwrap()], "base").unwrap();
    assert_eq!(quiet.sounds().len(), 133);
    assert!(sounds.contains("FLYSPELL") && sounds.contains("WATRWALK"));
    assert!(sounds.contains("TELPTOUT") && !quiet.sounds().contains("TELPTOUT"));
    assert!(!quiet.sounds().contains("FLYSPELL") && !quiet.sounds().contains("WATRWALK"));
    // Nor without the chat's (E24 M8 T5b2c4b).
    let silent = text
        .replace("chat = \"chat.wav\"", "chat = \"\"")
        .replace("system = \"sysmsg.wav\"", "system = \"\"")
        .replace("exit = \"playexit.wav\"", "exit = \"\"");
    let quiet = tables::load(&[tables::parse(&silent).unwrap()], "base").unwrap();
    assert_eq!(quiet.sounds().len(), 133);
    assert!(
        ["CHAT", "SYSMSG", "PLAYEXIT"]
            .iter()
            .all(|s| sounds.contains(*s))
    );
    assert!(
        !["CHAT", "SYSMSG", "PLAYEXIT"]
            .iter()
            .any(|s| quiet.sounds().contains(*s))
    );
    // The terrains' nine and (E24 M4 T6, the reviewer's R6-2) a computer's turn's three.
    assert_eq!(t.tracks().len(), 12);
    assert!((0..3).all(|i| t.tracks().contains(&format!("AITheme{i}"))));
    // Without `[map.sound]`, no sound; a river's music, an error.
    let without = text.replace("[map.sound]", "[unused]");
    let start = without.find("[unused]").unwrap();
    let end = without[start..].find("\n\n").unwrap() + start;
    let mut cut = without.clone();
    cut.replace_range(start..end, "");
    let t = tables::load(&[tables::parse(&cut).unwrap()], "base").unwrap();
    assert!(t.sound.is_none() && t.sounds().is_empty() && t.tracks().is_empty());
    let river = text.replacen(
        "def = \"clrrvr.def\"",
        "def = \"clrrvr.def\"\nmusic = \"Dirt\"",
        1,
    );
    assert_eq!(
        tables::load(&[tables::parse(&river).unwrap()], "base")
            .unwrap_err()
            .to_string(),
        "`river 1`: only a terrain has music and a step sound"
    );
    let broken = text.replacen("abandoned = \"LoopCave.wav\"", "abandoned = \"x.wav\"", 1);
    assert_eq!(
        tables::load(&[tables::parse(&broken).unwrap()], "base")
            .unwrap_err()
            .to_string(),
        "`sound`: `x.wav` is not one of the loops"
    );
}

/// A template of `class` and `subclass` whose cells `blocked` block and `visited` are its
/// entrances, its DEF named by its index.
pub(crate) fn template(
    index: usize,
    class: u32,
    subclass: u32,
    blocked: &[(u8, u8)],
    visited: &[(u8, u8)],
) -> TemplateArt {
    let mut passable = [0xff; 6];
    let mut visitable = [0; 6];
    for &(dx, dy) in blocked {
        passable[usize::from(5 - dy)] &= !(1 << (7 - dx));
    }
    for &(dx, dy) in visited {
        visitable[usize::from(5 - dy)] |= 1 << (7 - dx);
    }
    TemplateArt {
        def: format!("t{index}.def"),
        passable,
        visitable,
        class,
        subclass,
        priority: 0,
    }
}

/// An 8 × 8 grass map with these objects (template, anchor), every DEF one tile but `wide`'s two.
pub(crate) fn map_with(
    objects: &[(TemplateArt, (u8, u8))],
    wide: &[usize],
) -> (MapArt, Live, Shapes) {
    let grass = TileArt {
        terrain: Piece {
            code: 2,
            picture: 0,
            mirror_x: false,
            mirror_y: false,
        },
        river: None,
        road: None,
        flags: 0,
    };
    let mut tiles = vec![grass; 64];
    for (i, picture) in [(0, 5), (1, 25), (2, 20)] {
        tiles[i].terrain.code = WATER;
        tiles[i].terrain.picture = picture;
    }
    tiles[63].flags = COAST_BIT;
    let mut shapes = Shapes::default();
    let mut art = MapArt {
        size: 8,
        levels: 1,
        tiles,
        templates: Vec::new(),
        objects: Vec::new(),
        order: Vec::new(),
        hero_names: BTreeMap::new(),
        player_names: BTreeMap::new(),
        town_names: Vec::new(),
    };
    for (i, (t, (x, y))) in objects.iter().enumerate() {
        let width = if wide.contains(&i) { 2 } else { 1 };
        shapes.insert(
            &t.def,
            Shape {
                width,
                height: 1,
                colour: [0xff; 6],
                shadow: [0xff; 6],
                frames: 1,
            },
        );
        art.templates.push(t.clone());
        art.objects.push(ObjectArt {
            anchor: pos(*x, *y),
            template: i,
        });
    }
    let live = Live {
        objects: vec![
            LiveObject {
                standing: true,
                drawn: None,
                owner: None,
                phase: 0,
            };
            objects.len()
        ],
        heroes: Vec::new(),
        boats: Vec::new(),
        viewer: 0,
        explored: Explored::all(8, 1, true),
        path: Vec::new(),
        moment: Moment::default(),
        walking: Walking::default(),
        left: Vec::new(),
        kingdom: crate::live::Kingdom::default(),
        buttons: None,
        minimap: None,
        hover: None,
        hint: None,
        chosen: crate::live::Chosen::default(),
        pressed: Vec::new(),
        turns: Vec::new(),
        computer: false,
        waiting: false,
        started: false,
        level_ups: Vec::new(),
        casts: Vec::new(),
        popups: Vec::new(),
        seats: Vec::new(),
        covered: None,
        chat: Vec::new(),
        edit: None,
    };
    (art, live, shapes)
}

#[test]
fn each_tiles_sound_is_its_recorded_objects() {
    let r = rules();
    let objects = [
        // 0: an arena's entrance at (3, 1).
        (template(0, 4, 0, &[], &[(0, 0)]), (3, 1)),
        // 1, 2: a campfire's entrance under a blocking decoration at (4, 1).
        (template(1, 12, 0, &[], &[(0, 0)]), (4, 1)),
        (template(2, 120, 0, &[(0, 0)], &[]), (4, 1)),
        // 3: a volcano as the map names it (202, loaded as 158) at (5, 1).
        (template(3, 202, 0, &[(0, 0)], &[]), (5, 1)),
        // 4, 5: a volcano at (6, 2) under a crystal mine's blocked cell, its entrance at (7, 2).
        (template(4, 202, 0, &[(0, 0)], &[]), (6, 2)),
        (template(5, 53, 4, &[(1, 0)], &[(0, 0)]), (7, 2)),
        // 6: cursed ground alone at (1, 3); 7: SoD's magic plains (230) at (2, 3); 8: clover
        // field (222, no loop) at (3, 3).
        (template(6, 21, 0, &[], &[]), (1, 3)),
        (template(7, 230, 0, &[], &[]), (2, 3)),
        (template(8, 222, 0, &[], &[]), (3, 3)),
        // 9, 10: cursed ground under a hole (175, loaded as 124), passable, at (4, 3).
        (template(9, 21, 0, &[], &[]), (4, 3)),
        (template(10, 175, 0, &[], &[]), (4, 3)),
        // 11: cursed ground on coastal land (7, 7).
        (template(11, 21, 0, &[], &[]), (7, 7)),
        // 12, 13, 14: buoys on the shore's water (0, 0), open water (1, 0), picture 20 (2, 0).
        (template(12, 11, 0, &[], &[(0, 0)]), (0, 0)),
        (template(13, 11, 0, &[], &[(0, 0)]), (1, 0)),
        (template(14, 11, 0, &[], &[(0, 0)]), (2, 0)),
        // 15: a random dwelling (216) drawn as Pikemen's (17, 56) at (5, 5); 16: one fallen at
        // (6, 5).
        (template(15, 216, 0, &[], &[(0, 0)]), (5, 5)),
        (template(16, 17, 0, &[], &[(0, 0)]), (6, 5)),
    ];
    let (art, mut live, shapes) = map_with(&objects, &[5]);
    live.objects[15].drawn = Some(Drawn {
        def: "pikes.def".into(),
        own: None,
        class: 17,
        subclass: 56,
    });
    live.objects[16].standing = false;
    live.heroes.push(LiveHero {
        at: pos(3, 1),
        class: 0,
        owner: 0,
        facing: Facing::Right,
        boat: None,
    });
    let lists = [DrawLists::build(&art, &live, &shapes, 0).unwrap()];
    // The original's shore (MCL-Q9): water below picture 21.
    let tiles = TileSounds::build(&art, &live, &lists, &r, Some(pos(3, 1)), Bugs::Original);
    let at = |x, y| tiles.sound([x, y, 0], None);
    assert_eq!(
        [
            at(3, 1),
            at(4, 1),
            at(5, 1),
            at(6, 2),
            at(7, 2),
            at(1, 3),
            at(2, 3),
            at(3, 3),
            at(4, 3),
            at(7, 7),
            at(0, 0),
            at(1, 0),
            at(2, 0),
            at(5, 5),
            at(6, 5),
            at(6, 6),
        ],
        [
            Some(2),
            Some(6),
            Some(45),
            None,
            Some(47),
            Some(48),
            Some(25),
            None,
            None,
            None,
            Some(69),
            Some(5),
            Some(69),
            Some(36),
            None,
            None
        ]
    );
    // The client's shore (MCL-Q9): the coast's water only, so picture 20's buoy sounds as on
    // open water; the shore's own water is the shore's in both.
    let fixed = TileSounds::build(&art, &live, &lists, &r, Some(pos(3, 1)), Bugs::Fixed);
    assert_eq!(
        [0, 1, 2].map(|x| fixed.sound([x, 0, 0], None)),
        [Some(69), Some(5), Some(5)]
    );
    // The selected hero on its tile hides its sound; another hero's tile is always silent.
    assert_eq!(tiles.sound([3, 1, 0], Some(pos(3, 1))), None);
    let others = TileSounds::build(&art, &live, &lists, &r, None, Bugs::Fixed);
    assert_eq!(others.sound([3, 1, 0], None), None);
    // Terrains, and a tile off the map; a level without draw lists sounds as its terrain.
    assert_eq!(
        (
            tiles.terrain([0, 0, 0]),
            tiles.terrain([7, 7, 0]),
            tiles.terrain([8, 0, 0]),
            tiles.terrain([0, -1, 0]),
            tiles.terrain([0, 0, 1])
        ),
        (Some(WATER), Some(2), None, None, None)
    );
    let bare = TileSounds::build(&art, &live, &[], &r, None, Bugs::Fixed);
    assert_eq!(
        (
            bare.sound([3, 1, 0], None),
            bare.sound([0, 0, 0], None),
            bare.sound([2, 0, 0], None)
        ),
        (None, Some(69), None)
    );
}

#[test]
fn the_ambient_slots_take_the_nearest_sounds() {
    // Around (10, 10): LoopAren on the middle, LoopDog and LoopCamp at distance 1, LoopBuoy at 2,
    // LoopCave at 3, LoopDead at 4; LoopDrag alone at (25, 25).
    let placed = [
        ((10, 10), 2),
        ((11, 10), 6),
        ((9, 9), 10),
        ((12, 12), 5),
        ((13, 10), 7),
        ((14, 10), 8),
        ((25, 25), 11),
    ];
    let mut s = sound(tiles(
        30,
        |_, _| 2,
        |x, y| placed.iter().find(|(p, _)| *p == (x, y)).map(|(_, s)| *s),
    ));
    s.start(0, [10, 10, 0], None);
    // The music, then four loops in the scan's order (a ring's tiles four at a time: the top
    // row's (9, 9) before the right column's (11, 10)); LoopCave at 3 finds no slot farther. Each
    // was found, so each takes its volume.
    assert_eq!(
        names(&s.take()),
        [
            "0 music Grass",
            "0 loop 0 LoopAren.wav 32",
            "0 loop 1 LoopDog.wav 28",
            "0 loop 2 LoopCamp.wav 28",
            "0 loop 3 LoopBuoy.wav 20",
            "0 loop-volume 0 32",
            "0 loop-volume 1 28",
            "0 loop-volume 2 28",
            "0 loop-volume 3 20",
        ]
    );
    // A step's end a tile east: the loops kept, each at its new distance's volume; LoopCave, now
    // at 2, finds no slot farther.
    s.step_end(1, [11, 10, 0], pos(11, 10), false, 0);
    assert_eq!(
        names(&s.take()),
        [
            "1 loop-volume 0 28",
            "1 loop-volume 1 20",
            "1 loop-volume 2 32",
            "1 loop-volume 3 20",
        ]
    );
    // Far away: the first slot of the farthest taken; then slot by slot, one not found stopped, a
    // found one's volume.
    s.step_end(2, [25, 25, 0], pos(25, 25), false, 0);
    assert_eq!(
        names(&s.take()),
        [
            "2 loop-stop 0",
            "2 loop 0 LoopDrag.wav 32",
            "2 loop-volume 0 32",
            "2 loop-stop 1",
            "2 loop-stop 2",
            "2 loop-stop 3",
        ]
    );
    // `hero_select` restarts every loop.
    s.select(3, [25, 25, 0], pos(25, 25), true);
    assert_eq!(
        names(&s.take()),
        [
            "3 loop-stop 0",
            "3 loop 0 LoopDrag.wav 32",
            "3 loop-volume 0 32"
        ]
    );
    // A tile that names none (x −1): the loops stopped, no scan.
    s.select(4, [NO_TILE, 5, 0], pos(25, 25), false);
    assert_eq!(names(&s.take()), ["4 loop-stop 0"]);
}

#[test]
fn two_sounds_32_apart_share_a_bit_in_the_original() {
    // MCL-Q8: sound 1 found again nearer, then sound 33 started: with the original's bits its
    // XOR clears bit 1, so neither takes a volume after the scan (1 keeps its distance 2's); the
    // client's set gives 1 its distance 1's and 33 its own again.
    let placed = [((7, 5), 1), ((9, 5), 33)];
    for (bugs, last) in [
        (Bugs::Original, vec!["1 loop 1 LoopMons.wav 10"]),
        (
            Bugs::Fixed,
            vec![
                "1 loop 1 LoopMons.wav 10",
                "1 loop-volume 0 28",
                "1 loop-volume 1 10",
            ],
        ),
    ] {
        let mut s = sound_with(
            tiles(
                20,
                |_, _| 2,
                |x, y| placed.iter().find(|(p, _)| *p == (x, y)).map(|(_, s)| *s),
            ),
            bugs,
        );
        s.start(0, [5, 5, 0], None);
        assert_eq!(
            names(&s.take())[1..],
            ["0 loop 0 LoopArch.wav 20", "0 loop-volume 0 20"]
        );
        s.step_end(1, [6, 5, 0], pos(6, 5), false, 0);
        assert_eq!(names(&s.take()), last, "{bugs:?}");
    }
    assert_eq!(bit(33, Bugs::Original), bit(1, Bugs::Original));
    assert_ne!(bit(33, Bugs::Fixed), bit(1, Bugs::Fixed));
    assert_eq!(bit(69, Bugs::Fixed), 1 << 69);
    // A sound past the set's 128 bits has none (the loops are 70).
    assert_eq!(bit(200, Bugs::Fixed), 0);
}

#[test]
fn the_music_and_the_step_sounds_follow_the_terrain() {
    // Grass but a dirt column at x 5, rock at x 6, an unknown terrain at x 7; no ambient sound.
    let mut s = sound(tiles(
        10,
        |x, _| match x {
            5 => 0,
            6 => 9,
            7 => 12,
            _ => 2,
        },
        |_, _| None,
    ));
    // Off the map, tile 0's terrain.
    s.start(0, [-3, 40, 0], None);
    s.select(1, [1, 1, 0], pos(1, 1), true);
    s.select(2, [5, 1, 0], pos(5, 1), false);
    s.select(3, [5, 1, 0], pos(5, 1), true);
    assert_eq!(names(&s.take()), ["0 music Grass", "3 music Dirt"]);
    // A walk: its start's sound, a step on the same terrain nothing, onto grass the music and the
    // sound at the frame's wrap, then rock (no music) and dirt again at frame 0 (the music asked
    // for already).
    s.walk_start(10, pos(5, 1));
    s.step_end(20, [5, 2, 0], pos(5, 2), false, 3);
    s.step_end(30, [4, 2, 0], pos(4, 2), false, 6);
    s.wrap(35);
    s.wrap(36);
    s.step_end(40, [6, 2, 0], pos(6, 2), false, 2);
    s.wrap(45);
    s.step_end(50, [5, 2, 0], pos(5, 2), false, 0);
    assert_eq!(
        names(&s.take()),
        [
            "10 step horse00.wav",
            "30 music Grass",
            "35 step-stop",
            "35 step horse02.wav",
            "45 step-stop",
            "45 step horse09.wav",
            "50 music Dirt",
            "50 step-stop",
            "50 step horse00.wav",
        ]
    );
    // The walk's last step onto grass: the sound stopped, the new terrain's started at frame 0,
    // `hero_walk_end` stopping it.
    s.step_end(60, [4, 2, 0], pos(4, 2), true, 0);
    s.walk_end(60);
    s.walk_end(61);
    assert_eq!(
        names(&s.take()),
        [
            "60 step-stop",
            "60 music Grass",
            "60 step horse02.wav",
            "60 step-stop"
        ]
    );
    // A terrain without a step sound plays none; a step's end queued and the walk ended drops it.
    s.walk_start(70, pos(7, 1));
    s.step_end(80, [5, 1, 0], pos(5, 1), false, 4);
    s.walk_end(85);
    s.wrap(90);
    assert_eq!(names(&s.take()), ["80 music Dirt"]);
    // Grass, rock (no music), grass again: the track asked for already plays on; a hero off the
    // map has no step sound.
    s.walk_start(100, pos(5, 2));
    s.step_end(110, [4, 2, 0], pos(4, 2), false, 0);
    s.step_end(120, [6, 2, 0], pos(6, 2), false, 0);
    s.step_end(130, [4, 2, 0], pos(4, 2), false, 0);
    s.walk_end(135);
    s.walk_start(140, pos(200, 1));
    assert_eq!(
        names(&s.take()),
        [
            "100 step horse00.wav",
            "110 music Grass",
            "110 step-stop",
            "110 step horse02.wav",
            "120 step-stop",
            "120 step horse09.wav",
            "130 step-stop",
            "130 step horse02.wav",
            "135 step-stop",
        ]
    );
    assert_eq!(
        line(1, &Cue::LoopStop { slot: 2 }),
        "1 loop-stop 2".to_string()
    );
    // A sound played once (E24 M3 T5b2).
    let mut s = sound(tiles(36, |_, _| 2, |_, _| None));
    s.effect(7, "newday.wav");
    assert_eq!(names(&s.take()), ["7 effect newday.wav"]);
}

#[test]
fn a_buttons_press_and_its_sound() {
    // The tables' press (E24 M3 T6b1); without one, silent.
    let mut s = sound(tiles(4, |_, _| 2, |_, _| None));
    s.press(5);
    assert_eq!(s.take(), [(5, Cue::effect("button.wav"))]);
    // The press at its own volume whatever the tables' sample (0x45688F; E24 M7 T9), the chat's
    // and the effects as their files load.
    let cue = |name: &str, volume| Cue::Effect {
        name: name.into(),
        volume,
    };
    assert_eq!(Cue::effect("button.wav"), cue("button.wav", 64));
    s.always(6, "chat.wav");
    s.effect(6, "newday.wav");
    let told = [(6, cue("chat.wav", 127)), (6, cue("newday.wav", 127))];
    assert_eq!(s.take(), told);
    let mut a = art();
    a.button = Some("other.wav".into());
    let other = SoundRules::new(&a, records(), BTreeMap::new(), BTreeMap::new()).unwrap();
    let other_tiles = Arc::new(tiles(4, |_, _| 2, |_, _| None));
    let mut s = Sound::new(Arc::new(other), other_tiles, Bugs::Fixed);
    s.press(7);
    assert_eq!(s.take(), [(7, cue("other.wav", 64))]);
    a.button = None;
    let silent = SoundRules::new(&a, records(), BTreeMap::new(), BTreeMap::new()).unwrap();
    let mut s = Sound::new(
        Arc::new(silent),
        Arc::new(tiles(4, |_, _| 2, |_, _| None)),
        Bugs::Fixed,
    );
    s.press(5);
    assert!(s.take().is_empty());
}

#[test]
fn another_s_turn_plays_its_tune_alone_and_the_own_start_the_map_s_again() {
    // E24 M8 (design-m8 §8.53; the sound manager's +0x84): the step sound and the loops ended with
    // the tune's request, then nothing of the map's but a press and the chat's; the own start asks
    // the terrain's track again on the same terrain (the second hand test: the tune played on
    // through the whole own turn) and starts the loops anew.
    let home = Pos { x: 1, y: 1, z: 0 };
    let mut s = sound(tiles(4, |_, _| 2, |x, _| (x == 2).then_some(1)));
    s.start(0, [1, 1, 0], None);
    s.walk_start(1, home);
    assert!(s.heard() && s.stepping());
    s.take();
    s.others_turn(5, Some("AITheme1"));
    assert!(!s.heard() && !s.stepping());
    // The puzzle map opened and closed on it plays nothing and leaves the turn's tune (E24 L8).
    let before = s.clone();
    s.puzzle(5, "Obelisk.wav");
    s.puzzle_over(5, "Obelisk.wav", Some(([1, 1, 0], None)));
    assert_eq!(s, before);
    assert_eq!(
        s.take(),
        [
            (5, Cue::StepStop),
            (5, Cue::LoopStop { slot: 0 }),
            (5, Cue::Music("AITheme1".into())),
        ]
    );
    // Everything the map asks on that turn, a selection onto another terrain and a town screen's
    // track among them.
    s.select(6, [1, 1, 0], home, true);
    s.walk_start(6, home);
    s.step_end(7, [2, 1, 0], home, true, 0);
    s.effect(8, "newday.wav");
    s.visit_object(8, 101, false);
    s.window_music("CstleTown");
    s.walk_music(9);
    s.again(9);
    assert_eq!(s.take(), []);
    s.press(10);
    s.always(10, "chat.wav");
    assert_eq!(
        names(&s.take()),
        ["10 effect button.wav", "10 effect chat.wav"]
    );
    // The next player's asks its own, repeated or not (the music's filter drops a repeat).
    s.others_turn(11, Some("AITheme1"));
    assert_eq!(s.take(), [(11, Cue::Music("AITheme1".into()))]);
    // The viewer's battle on it is heard, its result's tune too.
    s.defended();
    s.effect(12, "nwherolv.wav");
    s.tune(12, "LoseCombat");
    assert_eq!(
        names(&s.take()),
        ["12 effect nwherolv.wav", "12 music LoseCombat"]
    );
    s.others_turn(13, None);
    assert_eq!(s.take(), []);
    // A map entered in another's turn (a guest's as the game begins): its tune, not the terrain's
    // track first; what was asked before stays.
    let mut entered = sound(tiles(4, |_, _| 2, |x, _| (x == 2).then_some(1)));
    entered.effect(0, "newday.wav");
    entered.start(1, [1, 1, 0], None);
    entered.others_turn(1, Some("AITheme2"));
    assert_eq!(
        names(&entered.take()),
        [
            "0 effect newday.wav",
            "1 loop-volume 0 28",
            "1 loop-stop 0",
            "1 music AITheme2"
        ]
    );
    s.own_turn(20, [1, 1, 0], None);
    assert!(s.heard());
    let cues = s.take();
    assert_eq!(cues.first(), Some(&(20, Cue::Music("Grass".into()))));
    assert!(cues.iter().any(|(_, c)| matches!(c, Cue::Loop { .. })));
    s.walk_start(21, home);
    assert!(s.stepping());
    s.take();
    // Each own start asks, whatever was asked before (a single game's next day: a repeat the
    // music drops, or the track back after a battle's tune).
    s.own_turn(30, [1, 1, 0], None);
    assert!(s.take().contains(&(30, Cue::Music("Grass".into()))));
}

#[test]
fn what_another_loop_left_playing_ends_as_it_hands_back() {
    // E24 L8b: the others' turns the host shows again play in the map's slots by a sound of their
    // own; at their end each slot and the step's sample end, filled by this one or not.
    let home = Pos { x: 1, y: 1, z: 0 };
    let mut s = sound(tiles(4, |_, _| 2, |x, _| (x == 2).then_some(1)));
    s.start(0, [1, 1, 0], None);
    s.walk_start(1, home);
    s.take();
    s.handed(5);
    let slots = (0..SLOTS).map(|slot| (5, Cue::LoopStop { slot }));
    let ends: Vec<_> = core::iter::once((5, Cue::StepStop)).chain(slots).collect();
    assert_eq!(s.take(), ends);
    assert!(!s.stepping());
    // The own start fills them anew.
    s.own_turn(5, [1, 1, 0], None);
    let cues = s.take();
    assert!(cues.iter().any(|(_, c)| matches!(c, Cue::Loop { .. })));
    assert!(!cues.iter().any(|(_, c)| matches!(c, Cue::LoopStop { .. })));
}

#[test]
fn at_a_sound_volume_of_0_the_surroundings_are_not_looked_for() {
    // E24 M8, the second look (design-m8 §8.53; `ambient_sounds_at` 0x41844D): at 0 a step's end
    // leaves the loop as it stands, a selection's ends it and finds none; raised, the next scan
    // finds it anew. The Music bar reaches none of it: no cue of a loop's says the music's.
    let home = Pos { x: 1, y: 1, z: 0 };
    let mut s = sound(tiles(4, |_, _| 2, |x, _| (x == 2).then_some(1)));
    s.start(0, [1, 1, 0], None);
    let loops = |s: &mut Sound| -> Vec<Cue> {
        let cues = s.take().into_iter().map(|(_, cue)| cue);
        cues.filter(|c| {
            matches!(
                c,
                Cue::Loop { .. } | Cue::LoopStop { .. } | Cue::LoopVolume { .. }
            )
        })
        .collect()
    };
    let begun = loops(&mut s);
    assert!(
        matches!(begun[..], [Cue::Loop { slot: 0, .. }, _]),
        "{begun:?}"
    );
    assert!(s.audible(false) && !s.audible(false));
    s.step_end(5, [2, 1, 0], home, true, 0);
    assert_eq!(loops(&mut s), []);
    s.select(6, [1, 1, 0], home, true);
    assert_eq!(loops(&mut s), [Cue::LoopStop { slot: 0 }]);
    s.select(7, [1, 1, 0], home, true);
    s.step_end(8, [2, 1, 0], home, true, 0);
    assert_eq!(loops(&mut s), []);
    assert!(s.audible(true));
    s.select(9, [1, 1, 0], home, true);
    assert_eq!(loops(&mut s), begun);
}

#[test]
fn a_hot_seat_s_cover_fades_the_music_and_plays_its_sound() {
    // E24 M5 T5 (design §5.31): the music faded (its terrain forgotten: the start asks it again),
    // the cover's sound on its own channel; their lines.
    let mut s = sound(tiles(4, |_, _| 2, |_, _| None));
    s.start(0, [1, 1, 0], None);
    s.take();
    s.fade(7);
    s.cover(7, "NewWeek.wav");
    let cues = s.take();
    assert_eq!(
        cues,
        [(7, Cue::Fade), (7, Cue::Cover("NewWeek.wav".into()))]
    );
    let lines: Vec<String> = cues.iter().map(|(t, c)| line(*t, c)).collect();
    assert_eq!(lines, ["7 fade", "7 cover NewWeek.wav"]);
    // E24 M5 T9b: what is left of it ended at the wait's end.
    s.cover_end(8);
    let cues = s.take();
    assert_eq!(cues, [(8, Cue::CoverEnd)]);
    assert_eq!(line(8, &Cue::CoverEnd), "8 cover-end");
    // A spell's sound cut (E24 M6 T9).
    let end = Cue::EffectEnd("flyspell.wav".into());
    assert_eq!(line(9, &end), "9 effect-end flyspell.wav");
    let volumes = Cue::Volumes {
        music: 0,
        effects: 9,
    };
    assert_eq!(line(9, &volumes), "9 volumes 0 9");
    s.select(9, [1, 1, 0], Pos { x: 1, y: 1, z: 0 }, true);
    assert!(s.take().iter().any(|(_, c)| matches!(c, Cue::Music(_))));
}

#[test]
fn a_walk_on_a_road_sounds_as_the_player_s_option_says() {
    // E24 L11 (MCL-Q11 (c), the user, 2026-12-28): grass, dirt at x 5, water at x 6; a road along
    // y 2 from x 1 to x 6. Off (the original's), a road changes nothing; on, its step sound where it
    // begins and ends, at the hero's frame 0 or its wrap as a terrain's, the terrain's own where
    // the tables name none for it (water).
    let ground = || {
        let mut tiles = tiles(
            10,
            |x, _| match x {
                5 => 0,
                6 => 8,
                _ => 2,
            },
            |_, _| None,
        );
        tiles.roads = (0..100)
            .map(|i| i / 10 == 2 && (1..=6).contains(&(i % 10)))
            .collect();
        tiles
    };
    let walked = |on: bool| {
        let mut s = sound(ground());
        s.on_roads(on);
        s.start(0, [1, 1, 0], None);
        s.walk_start(1, pos(1, 1));
        s.step_end(2, [1, 2, 0], pos(1, 2), false, 0);
        s.step_end(3, [2, 2, 0], pos(2, 2), false, 0);
        s.step_end(4, [3, 3, 0], pos(3, 3), false, 5);
        s.step_end(5, [4, 3, 0], pos(4, 3), false, 6);
        s.wrap(6);
        s.step_end(7, [5, 2, 0], pos(5, 2), false, 0);
        s.step_end(8, [6, 2, 0], pos(6, 2), false, 0);
        // The walk's last step off the water onto a road: stopped, then the terrain's change.
        s.step_end(9, [4, 2, 0], pos(4, 2), true, 0);
        s.walk_end(9);
        // No walk's sound playing: a step off a road starts none.
        s.step_end(10, [4, 3, 0], pos(4, 3), false, 0);
        // A flying hero's its own.
        s.fly(true);
        s.walk_start(11, pos(4, 2));
        s.step_end(12, [4, 3, 0], pos(4, 3), false, 0);
        names(&s.take())
    };
    let steps = |cues: Vec<String>| -> Vec<String> {
        cues.into_iter().filter(|c| c.contains(" step ")).collect()
    };
    assert_eq!(
        steps(walked(false)),
        [
            "1 step horse02.wav",
            "7 step horse00.wav",
            "8 step horse08.wav",
            "9 step horse02.wav",
            "11 step horse10.wav",
        ]
    );
    let on = walked(true);
    assert_eq!(on.iter().filter(|c| c.contains("step-stop")).count(), 6);
    assert_eq!(
        steps(on),
        [
            "1 step horse02.wav",
            "2 step horse22.wav",
            "6 step horse02.wav",
            "7 step horse20.wav",
            "8 step horse08.wav",
            "9 step horse22.wav",
            "11 step horse10.wav",
        ]
    );
    // Off the map no road.
    assert!(!ground().road([-1, 2, 0]) && ground().road([1, 2, 0]));
}

#[test]
fn a_visit_s_end_asks_the_music_a_cover_closed_again() {
    // E24 L11 (`visit_and_update` 0x4AAB70): nothing while a track plays; after a cover's fade with
    // nothing asked since, the track the fade closed, once; a request between takes its place.
    let mut s = sound(tiles(10, |x, _| if x == 6 { 9 } else { 2 }, |_, _| None));
    s.visit_end(0);
    s.start(1, [1, 1, 0], None);
    s.visit_end(2);
    assert_eq!(names(&s.take()), ["1 music Grass"]);
    // On rock, which asks for none: the cover's fades keep the last track.
    s.fade(3);
    s.fade(4);
    s.own_turn(5, [6, 1, 0], None);
    s.visit_end(6);
    s.visit_end(7);
    assert_eq!(names(&s.take()), ["3 fade", "4 fade", "6 music Grass"]);
    s.fade(8);
    s.own_turn(9, [1, 1, 0], None);
    s.visit_end(10);
    assert_eq!(names(&s.take()), ["8 fade", "9 music Grass"]);
    // Nothing heard on another's turn.
    s.fade(11);
    s.others_turn(11, None);
    s.visit_end(12);
    assert_eq!(names(&s.take()), ["11 fade"]);
}

#[test]
fn a_visit_plays_its_class_s_sound_once() {
    // E24 M5 T9b (design §5.42, `visit_sound` 0x4AB410): a chest's, a guarded mine's; nothing for
    // a resource.
    let mut s = sound(tiles(4, |_, _| 2, |_, _| None));
    s.visit_object(3, 101, false);
    s.visit_object(4, 53, true);
    s.visit_object(5, 79, false);
    assert_eq!(
        names(&s.take()),
        ["3 effect Chest.wav", "4 effect mystery.wav"]
    );
}

#[test]
fn the_walk_s_end_asks_the_terrain_s_track_again_after_a_battle() {
    // E24 M5 T6a (design §5.33, MCL-Q47): the music's terrain's track asked with no condition (the
    // one asked last too), its own line; nothing before a terrain is asked or on rock.
    let mut s = sound(tiles(10, |x, _| if x == 6 { 9 } else { 2 }, |_, _| None));
    s.again(1);
    assert!(s.take().is_empty());
    s.start(2, [1, 1, 0], None);
    s.again(3);
    s.again(4);
    assert_eq!(
        names(&s.take()),
        [
            "2 music Grass",
            "3 music-again Grass",
            "4 music-again Grass"
        ]
    );
    s.step_end(5, [6, 1, 0], pos(6, 1), true, 0);
    s.take();
    s.again(6);
    assert!(s.take().is_empty());
}

#[test]
fn a_window_s_track_plays_on_until_the_map_asks_for_its_own() {
    // E24 M7 T8b (the hand test of kit m7a: the town's track cut at the close): the town screen's
    // track (`window_music`) cues nothing; a selection on the same terrain asks none (+0x58 kept,
    // `hero_select` 0x418117), the walk's end asks the terrain's (0x408153) once; a repeat of
    // the walk's end then none.
    let mut s = sound(tiles(10, |x, _| if x == 5 { 0 } else { 2 }, |_, _| None));
    s.start(0, [1, 1, 0], None);
    s.walk_music(1);
    s.window_music("CstleTown");
    s.select(2, [1, 1, 0], pos(1, 1), true);
    assert_eq!(names(&s.take()), ["0 music Grass"]);
    s.walk_music(3);
    s.walk_music(4);
    assert_eq!(names(&s.take()), ["3 music-again Grass"]);
    // A selection on another terrain asks for its track over the window's (a repeat not
    // dropped), the walk's end after it none.
    s.window_music("Rampart");
    s.select(5, [5, 1, 0], pos(5, 1), true);
    s.walk_music(6);
    assert_eq!(names(&s.take()), ["5 music Dirt"]);
    // Back to grass's own track over the window's by a step's end; a cover forgets the window's.
    s.window_music("Rampart");
    s.step_end(7, [1, 1, 0], pos(1, 1), true, 0);
    assert!(names(&s.take()).contains(&"7 music Grass".to_string()));
    s.window_music("Rampart");
    s.fade(8);
    s.walk_music(9);
    assert_eq!(names(&s.take()), ["8 fade"]);
}
