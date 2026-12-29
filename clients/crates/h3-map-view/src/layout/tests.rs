use super::*;
use h3_ui::ui::Item;

const LAYOUT: &str = r#"
frame = [800, 600]
picture = "AdvMap.pcx"
player_palette = "PLAYERS.PAL"

[view]
origin = [0, 8]
tile = 32
columns = [-1, 19]
rows = [-1, 17]
clip = [8, 8, 600, 552]
gems = [
    { def = "agemul.def", at = [6, 6] },
    { def = "agemur.def", at = [556, 6] },
]

[scroll]
middle = [9, 8]
edge = 16

[cursor]
def = "cradvntr.def"
arrow = 0
edges = 2
hot = [[0, 0], [1, 2], [3, 4], [5, 6], [7, 8], [9, 10], [11, 12], [13, 14], [15, 16], [17, 18]]
default_def = "crdeflt.def"
default_hot = [0, 0]
busy = 2
book = 1
battle_def = "crcombat.def"
battle_frame = 6
battle_hot = [0, 0]
artifact_def = "artifact.def"
artifact_hot = [22, 22]

[dialog]
place = [0, 0]

[[dialog.items]]
kind = "area"
id = 0
at = [8, 8]
size = [592, 544]

[[dialog.items]]
kind = "button"
id = 3
def = "iam002.def"
at = [679, 196]
size = [32, 32]

[[dialog.items]]
kind = "def"
id = 32
def = "itpa.def"
at = [747, 212]
size = [48, 32]
repeat = { count = [1, 2], step = [0, 32] }

[[dialog.items]]
kind = "text"
id = 200
picture = "AdRollvr.pcx"
at = [8, 556]
size = [592, 18]
font = "smalfont.fnt"
font_palette = "game.pal"
colour = 1
align = 1

[[dialog.items]]
kind = "label"
id = 37
at = [54, 100]
size = [520, 440]
font = "medfont.fnt"
font_palette = "game.pal"
colour = 13
align = 8

[resource_bar]
place = [3, 575]

[[resource_bar.items]]
kind = "picture"
id = 1000
picture = "AResBar.pcx"
at = [0, 0]
size = [794, 22]

[status_date]
place = [614, 400]

[[status_date.items]]
kind = "picture"
id = 2000
picture = "AdStatOt.pcx"
at = [0, 0]

[status_kingdom]
place = [614, 400]

[[status_kingdom.items]]
kind = "def"
id = 2041
def = "itgflags.def"
at = [67, 102]
size = [15, 20]
repeat = { count = [8, 1], step = [15, 0] }

[status_hero]
place = [614, 400]

[[status_hero.items]]
kind = "picture"
id = 2000
picture = "AdStatHr.pcx"
at = [0, 0]

[status_town]
place = [614, 400]

[[status_town.items]]
kind = "def"
id = 2001
def = "itpt.def"
at = [3, 2]
size = [58, 64]

[status_other]
place = [614, 400]

[[status_other.items]]
kind = "def"
id = 2191
def = "crest58.def"
at = [20, 51]
size = [58, 64]

[status_found]
place = [614, 400]

[[status_found.items]]
kind = "picture"
id = 2000
picture = "AdStatOt.pcx"
at = [0, 0]
size = [176, 166]

[meeting]
picture = "trade2.pcx"
picture_before = "trade.pcx"
arrow = "trarrowr.pcx"
arrow_back = "trarrowl.pcx"
pass = "trrecb.def"
font = "smalfont.fnt"
count_font = "tiny.fnt"
font_palette = "game.pal"
skills = "pskil32.def"
primary_frames = [0, 1, 2, 3]
experience_frame = 4
mana_frame = 5
specialty = "un32.def"
morale = "imrl30.def"
luck = "ilck30.def"
slots = "cprsmall.def"
creature_frame = 2
secondary = "secsk32.def"
artifacts = "artifact.def"
quests = "hsbtns4.def"
split = "tsbtns.def"
left = "hsbtns3.def"
right = "hsbtns5.def"
status = "TStatBar.pcx"
ok = "iOkay.def"
selection = "TradeSel.pcx"

[monster_quick_view]
place = [0, 0]
shadow = [256, 256]

[[monster_quick_view.items]]
kind = "def"
id = 1000
def = "TwCrPort.def"
at = [99, 26]
size = [58, 64]

[hero_quick_view]
place = [420, 370]
shadow = [194, 186]

[[hero_quick_view.items]]
kind = "def"
id = 2011
def = "cprsmall.def"
at = [45, 84]
size = [32, 32]
repeat = { count = [3, 1], step = [36, 0] }

[panels]
coloured = [3]
underground = ["iam010.def", "iam003.def"]
sleep = ["iam005.def", "iam011.def"]
computer = [6, 7, 8, 12]
shield = "aishield.pcx"

[message]
background = "diboxbck.pcx"
frame = "dialgbox.def"
button_back = "Box64x30.pcx"
ok = "iOkay.def"
cancel = "iCancel.def"
font = "medfont.fnt"
caption_font = "smalfont.fnt"
font_palette = "game.pal"
spell_pictures = "spellScr.def"
resources = "resour82.def"
cursor = "crdeflt.def"

[stats]
picture = "CrStkPU.pcx"
towns = ["CrBkgNeu.pcx", "CrBkgCas.pcx"]
font = "smalfont.fnt"
count_font = "Verd10B.fnt"
font_palette = "game.pal"
morale = "imrl42.def"
luck = "ilck42.def"
morale_described = "imrl82.def"
luck_described = "ilck82.def"
effects = "spellint.def"
status = "VARBack.pcx"
button_back = "Box64x30.pcx"
ok = "iOKAY.def"
cast_back = "Box46x32.pcx"
cast = "icm005.def"
dismiss = "iViewCr2.def"
upgrade = "iViewCr.def"

[split]
picture = "GPuCrDiv.pcx"
towns = ["CrBkgNeu.pcx", "CrBkgCas.pcx"]
font = "bigfont.fnt"
status_font = "smalfont.fnt"
font_palette = "game.pal"
status = "StatBar.pcx"
bar = { id = 6, at = [21, 194], size = [257, 16], def = "iGPCrDiv.def", track = "slider.pcx", button = 16, step = 0 }
ok = "iOk6432.def"
cancel = "iCancel.def"

[army]
picture = "garrison.pcx"
crest = "crest58.def"
slots = "twcrport.def"
creature_frame = 2
count_font = "Verd10B.fnt"
title_font = "medfont.fnt"
exchange_title_font = "bigfont.fnt"
exchange_picture = "AVCgar10.def"
status = "TStatBar.pcx"
status_font = "smalfont.fnt"
font_palette = "game.pal"
split = "iDv6432.def"
ok = "iOK6432.def"

[recruit]
picture = "TPrcrt.pcx"
towns = ["CrBkgNeu.pcx", "CrBkgCas.pcx"]
title_font = "bigfont.fnt"
font = "smalfont.fnt"
font_palette = "game.pal"
resources = "resource.def"
status = "StatBar.pcx"
button_back = "Box64x32.pcx"
bar = { id = 559, at = [176, 279], size = [135, 16], def = "iGPCrDiv.def", track = "slider.pcx", button = 16, step = 0 }
max = "ircbtns.def"
recruit = "iBY6432.def"
cancel = "iCN6432.def"

[hero]
picture = "heroscr4.pcx"
picture_before = "heroscr3.pcx"
name_font = "bigfont.fnt"
level_font = "medfont.fnt"
font = "smalfont.fnt"
count_font = "Verd10B.fnt"
font_palette = "game.pal"
skills = "pskil42.def"
primary_frames = [0, 1, 2, 5]
experience_frame = 4
mana_frame = 3
slots = "twcrport.def"
creature_frame = 2
secondary = "secskill.def"
artifacts = "artifact.def"
lock = 145
positions = [["base:head", 0]]
morale = "imrlb.def"
luck = "ilckb.def"
specialty = "un44.def"
crest = "crest58.def"
list_frame = "hpsyyy.pcx"
status = "HeroBar.pcx"
split = "hsbtns9.def"
quests = "hsbtns4.def"
dismiss = "hsbtns2.def"
exit = "hsbtns.def"
left = "hsbtns3.def"
right = "hsbtns5.def"
loose = "hsbtns6.def"
tight = "hsbtns7.def"
tactics = "hsbtns8.def"

[loading]
picture = "loadbar.pcx"
bar = "loadprog.def"
at = [395, 548]
step = 18
asked = 9
full = 20

[level_up.dialog]
place = [205, 65]
shadow = [385, 470]

[[level_up.dialog.items]]
kind = "picture"
id = 2000
picture = "lvlupbkg.pcx"
at = [0, 0]
size = [385, 470]

[[level_up.two]]
kind = "def"
id = 2010
def = "secskill.def"
at = [124, 326]
size = [44, 44]

[[level_up.one]]
kind = "label"
id = 2007
at = [149, 375]
size = [87, 40]
font = "smalfont.fnt"
font_palette = "game.pal"
colour = 1
align = 5

[town_gate]
picture = "TPGate.pcx"
selection = "TPGateS.pcx"
title_font = "bigfont.fnt"
font = "smalfont.fnt"
font_palette = "game.pal"
spell = "SpellScr.def"
building = "hallinfr.def"
bar = { id = 14, at = [277, 120], size = [16, 258], def = "OvButn2.def", track = "sliderV.pcx", button = 16, step = 9 }
ok = "iOkay.def"
cancel = "iCancel.def"

[shipyard]
picture = "TPShip.pcx"
backdrop = "tpshipbk.pcx"
title_font = "bigfont.fnt"
cost_font = "medfont.fnt"
font = "smalfont.fnt"
font_palette = "game.pal"
resources = "resource.def"
status = "StatBar.pcx"
build = "iBUY30.def"
cancel = "iCancel.def"
boats = ["AB02_.def", "", "", "", "AB01_.def", "", "", "AB03_.def", "AB01_.def"]

[hill_fort]
background = "APhlftBk.pcx"
status = "APhlftrt.pcx"
title_font = "bigfont.fnt"
count_font = "Verd10B.fnt"
font = "smalfont.fnt"
font_palette = "game.pal"
creatures = "TwCrPort.def"
resources = "smalres.def"
ok_box = "Box64x30.pcx"
ok = "iOkay.def"
rows = ["aphlf1y.def", "aphlf1g.def", "aphlf1r.def"]
all = ["aphlf4y.def", "aphlf4g.def", "aphlf4r.def"]

[university]
background = "univers1.pcx"
purchase = "univers2.pcx"
building = "univbldg.pcx"
town_building = "hallelem.def"
title_font = "medfont.fnt"
font = "smalfont.fnt"
font_palette = "game.pal"
skills = "SecSkill.def"
bars = "Univcolr.def"
resources = "resource.def"
ok_box = "box64x30.pcx"
buy_box = "box64x32.pcx"
ok = "iOkay.def"
buy = "iBuy30.def"
cancel = "iCancel.def"
pictures = "secsk82.def"

[tavern]
background = "TPTavern.pcx"
description = "TPTavDes.pcx"
status = "TPTavRol.pcx"
frame = "TPTavSel.pcx"
title_font = "bigfont.fnt"
font = "smalfont.fnt"
font_palette = "game.pal"
recruit = "TPTav01.def"
thieves = "TPTav02.def"
cancel = "iCancel.def"
clip = "Tavern.bik"

[overview]
background = "OvCast.pcx"
title = "OvTitle.pcx"
slot = "OVSlot.def"
flags_back = "FlagBack.pcx"
flags = "FlagPort.def"
flag_buttons = "OvButn4.def"
mines = "OvMines.def"
status = "TStatBar.pcx"
bar = { id = 10, at = [4, 4], size = [16, 482], def = "OvButn2.def", track = "sliderV.pcx", button = 16, step = 4 }
button = "OvButn1.def"
towns_button = "OvButn6.def"
tab = "OvButn3.def"
arrows = ["hsbtns3.def", "hsbtns5.def"]
title_font = "medfont.fnt"
font = "smalfont.fnt"
count_font = "tiny.fnt"
font_palette = "game.pal"
primary = "pskil32.def"
secondary = "secsk32.def"
specialty = "un32.def"
luck = "ILCK30.def"
morale = "IMRL30.def"
creatures = "cprsmall.def"
artifacts = "artifact.def"
towns = "itpt.def"
halls = "itmtl.def"
forts = "itmcl.def"

[altar]
artifacts_background = "AltrArt2.pcx"
artifacts_background_before = "AltarArt.pcx"
creatures_background = "AltarMon.pcx"
artifacts = "artifact.def"
portraits = "twcrport.def"
left = "hsbtns3.def"
right = "hsbtns5.def"
from_backpack = "AltEmBk.def"
all = "AltFill.def"
to_creatures = "AltSacC.def"
max = "IrcBtns.def"
all_creatures = "AltArmy.def"
to_artifacts = "AltArt.def"
sacrifice = "AltSacr.def"
done = "iOkay.def"
label_font = "medfont.fnt"
font = "smalfont.fnt"
font_palette = "game.pal"
bar = { id = 248, at = [230, 479], size = [138, 16], def = "iGPCrDiv.def", track = "slider.pcx", button = 16, step = 0 }

[market]
resources_background = "TPMrkReS.pcx"
transfer_background = "TPMrkPtS.pcx"
title_font = "bigfont.fnt"
font = "smalfont.fnt"
font_palette = "game.pal"
resources = "resource.def"
flags = "crest58.def"
frame = "TPMrkSe1.pcx"
recipient_frame = "TPMrkSe2.pcx"
trade = "TPMrkB.def"
max = "TPMrkBu6.def"
to_resources = "TPMrkBu5.def"
to_transfer = "TPMrkBu1.def"
to_artifacts = "TPMrkBu2.def"
to_creatures = "TPMrkBu4.def"
creatures_background = "TPMrkCrS.pcx"
portraits = "twcrport.def"
slot_frame = "TPMrkSe4.pcx"
artifacts_background = "TPMrkAbS.pcx"
artifacts = "artifact.def"
to_sale = "TPMrkBu3.def"
sale_background = "TPMrkAsS.pcx"
sale_frame = "TPMrkSe3.pcx"
backpack_left = "hsbtns3.def"
backpack_right = "hsbtns5.def"
ok = "iOk6432.def"
status = "StatBar.pcx"
bar = { id = 6, at = [231, 490], size = [137, 16], def = "iGPCrDiv.def", track = "slider.pcx", button = 16, step = 0 }

[quest_log]
picture = "QuestLog.pcx"
font = "smalfont.fnt"
font_palette = "game.pal"
bar = { id = 17, at = [335, 112], size = [16, 343], def = "OvButn2.def", track = "sliderV.pcx", button = 16, step = 16 }
ok = "QLexit.def"

[book]
schools = ["air", "fire", "water", "earth"]
ribbons = ["SPLEVA.def", "SPLEVF.def", "SPLEVW.def", "SPLEVE.def"]
cursor = "crdeflt.def"
hot = [[0, 0], [0, 0]]

[book.dialog]
place = [90, 2]
shadow = [620, 595]

[[book.dialog.items]]
kind = "def"
id = 213
def = "spells.def"
at = [117, 89]
size = [78, 65]
repeat = { count = [2, 3], step = [86, 96] }

[world]
area = [8, 8, 600, 552]
room = [608, 544]
down = 8
symbols = "VWsymbol.def"
symbols_area = [8, 0, 600, 544]
owners = 9
block = 19
towns = { classes = [98], frame = 0 }
heroes = { classes = [34], frame = 1 }
artifacts = { classes = [5], frame = 2 }
mines = { classes = [53], frame = 5 }
piles = { classes = [79], frame = 12 }
decorations = [199]
opens = 0

[[world.zooms]]
button = 18
side = 2
lines = [0, 16]
shift = 8
boxes = [{ size = 36, frame = 13 }]
box = 5

[world.dialog]
place = [0, 0]

[[world.dialog.items]]
kind = "label"
id = 0
at = [650, 260]
size = [130, 20]
font = "Calli10R.fnt"
font_palette = "game.pal"
colour = 1
align = 4
repeat = { count = [1, 5], step = [0, 20] }

[adventure_options.dialog]
place = [255, 106]

[[adventure_options.dialog.items]]
kind = "picture"
id = 200
picture = "AdvOpts.pcx"
at = [0, 0]
size = [289, 387]

[dig]
sound = "DIGSOUND.wav"
found = "UltimateArtifact.wav"

[puzzle]
area = [8, 8, 600, 552]
tint = [0x3F200000, 0]
step_ms = 220
bar = [3, 575, 797, 597]
sound = "Obelisk.wav"

[puzzle.pieces]
"base:castle" = "puzcas"

[puzzle.dialog]
place = [0, 0]

[[puzzle.dialog.items]]
kind = "picture"
id = 200
picture = "puzzle.pcx"
at = [0, 0]
size = [800, 600]
"#;

#[test]
fn loads_a_layout_and_places_its_tiles() {
    let layout = AdventureLayout::parse(LAYOUT).unwrap();
    assert_eq!(layout.frame, [800, 600]);
    // The spell book's (E24 M6 T5c1): its loops' entries made into their items.
    assert!(layout.book.dialog.item(218).is_some());
    // The view of the world's (E24 M6 T6g) alike.
    assert!(layout.world.dialog.item(4).is_some());
    // The loading screen's bar (E24 M6 T9): its pieces from the first, twenty at most.
    let loading = &layout.loading;
    let bar = |count| {
        let place = |draw: Draw| match draw {
            Draw::Button { frame, x, y, .. } => (frame, [x, y]),
            other => panic!("{other:?}"),
        };
        loading
            .pieces(count)
            .into_iter()
            .map(place)
            .collect::<Vec<_>>()
    };
    assert_eq!(bar(2), [(0, [395, 548]), (1, [413, 548])]);
    assert_eq!((bar(0).len(), bar(loading.asked).len()), (0, 9));
    assert_eq!(bar(99).last(), Some(&(19, [737, 548])));
    // The creature dialog's (E24 M6 T1b1): the map's Dismiss and Upgrade, no B DEFs given.
    let stats = &layout.stats;
    assert_eq!(
        (stats.dismiss.as_str(), stats.upgrade.as_str()),
        ("iViewCr2.def", "iViewCr.def")
    );
    assert_eq!(
        (stats.morale_frames.as_ref(), stats.luck_frames.as_ref()),
        (None, None)
    );
    let view = &layout.view;
    assert_eq!(view.place(0, 0), [0, 8]);
    assert_eq!(view.place(-1, 17), [-32, 552]);
    assert_eq!(view.place(18, 16), [576, 520]);
    assert_eq!(view.gems[1].at, [556, 6]);
    assert_eq!((layout.scroll.middle, layout.scroll.edge), ([9, 8], 16));
    assert_eq!(
        (
            layout.cursor.arrow,
            layout.cursor.edges,
            layout.cursor.hot[9]
        ),
        (0, 2, [17, 18])
    );
    // The dialog's entries made into their copies (E24 M3 T2a).
    let ids: Vec<u16> = layout.dialog.items.iter().map(Item::id).collect();
    assert_eq!(ids, [0, 3, 32, 33, 200, 37]);
    assert_eq!(layout.resource_bar.place, [3, 575]);
    // The status window's panels (E24 M3 T5b1): their names among the layout's; since T5b2 the
    // date's and the kingdom's, a repeat made into its copies.
    assert_eq!(layout.status_town.place, [614, 400]);
    let flags: Vec<u16> = layout.status_kingdom.items.iter().map(Item::id).collect();
    assert_eq!(flags, (2041..2049).collect::<Vec<u16>>());
    assert_eq!(layout.panels.sleep[1], "iam011.def");
    // A computer player's turn's (E24 M4 T1b2): its panel, the buttons it disables, the shield.
    assert_eq!(layout.status_other.place, [614, 400]);
    assert_eq!(layout.panels.computer, [6, 7, 8, 12]);
    // A resource found's (E24 M4 T2a2 part B).
    assert_eq!(layout.status_found.items[0].id(), 2000);
    // The hero quick view's (E24 M6 T3b2b2): its repeats made copies.
    let ids: Vec<u16> = layout
        .hero_quick_view
        .items
        .iter()
        .map(|i| i.id())
        .collect();
    assert_eq!(ids, [2011, 2012, 2013]);
}

#[test]
fn the_names_are_every_table_s_of_the_file() {
    // E24 M6 T8 (R7-7): the asset gate's names are the file's own, so that no table, a window's
    // added later neither, can be left out of them: every string that ends as an archive's entry,
    // found by the text alone.
    let text = include_str!("../../../../map/layouts/adventure.toml");
    let layout = AdventureLayout::parse(text).unwrap();
    let names = layout.names();
    let mut quoted = 0;
    for line in text.lines() {
        for text in line
            .split('#')
            .next()
            .unwrap()
            .split('"')
            .skip(1)
            .step_by(2)
        {
            let upper = text.to_ascii_uppercase();
            if [".PCX", ".DEF", ".FNT", ".PAL"]
                .iter()
                .any(|e| upper.ends_with(e))
            {
                assert!(names.contains(&upper), "{text}");
                quoted += 1;
            }
        }
    }
    assert!(quoted > names.len(), "{quoted}");
    // The kinds checked field by field are among them.
    for (named, _) in layout.dialog_names() {
        assert!(names.contains(&named.to_ascii_uppercase()), "{named}");
    }
    // T1's to T5's windows, which the gate left out: the creature dialog's, the split dialog's,
    // the army dialog's, the recruit dialog's, the hero screen's and its quick view's, the
    // meeting's, the book's and the held artifact's cursor.
    for name in [
        "CRSTKPU.PCX",
        "GPUCRDIV.PCX",
        "GARRISON.PCX",
        "TPRCRT.PCX",
        "HEROSCR4.PCX",
        "HEROQVBK.PCX",
        "TRADE2.PCX",
        "SPELBACK.PCX",
        "ARTIFACT.DEF",
    ] {
        assert!(names.contains(name), "{name}");
    }
    // A hint's key and the tavern's clip are no entry of an archive.
    assert!(
        !names
            .iter()
            .any(|n| n.starts_with("BOOK.") || n.ends_with(".BIK"))
    );
}

#[test]
fn refuses_a_layout_that_breaks_its_rules() {
    for (from, to, message) in [
        (
            "AdvMap.pcx",
            "AdvMap.def",
            "`AdvMap.def` is not a .PCX name",
        ),
        ("PLAYERS.PAL", ".pal", "`.pal` is not a .PAL name"),
        ("agemur.def", "agemur", "`agemur` is not a .DEF name"),
        (
            "clip = [8, 8, 600, 552]",
            "clip = [8, 8, 801, 552]",
            "the view's clip [8, 8, 801, 552] is not inside the frame",
        ),
        (
            "clip = [8, 8, 600, 552]",
            "clip = [-1, 8, 600, 552]",
            "the view's clip [-1, 8, 600, 552] is not inside the frame",
        ),
        (
            "clip = [8, 8, 600, 552]",
            "clip = [8, 8, 8, 552]",
            "the view's clip [8, 8, 8, 552] is not inside the frame",
        ),
        (
            "clip = [8, 8, 600, 552]",
            "clip = [8, -8, 600, 552]",
            "the view's clip [8, -8, 600, 552] is not inside the frame",
        ),
        (
            "clip = [8, 8, 600, 552]",
            "clip = [8, 8, 600, 8]",
            "the view's clip [8, 8, 600, 8] is not inside the frame",
        ),
        (
            "clip = [8, 8, 600, 552]",
            "clip = [8, 8, 600, 601]",
            "the view's clip [8, 8, 600, 601] is not inside the frame",
        ),
        (
            "columns = [-1, 19]",
            "columns = [19, -1]",
            "the view's columns or rows run backwards",
        ),
        (
            "rows = [-1, 17]",
            "rows = [17, -1]",
            "the view's columns or rows run backwards",
        ),
        ("tile = 32", "tile = 0", "a tile of 0 pixels"),
        (
            "schools = [\"air\", \"fire\", \"water\", \"earth\"]",
            "schools = [\"air\"]",
            "book.schools: [\"air\"], not the four distinct schools the book draws (air, fire, \
             water, earth by its index)",
        ),
        (
            "\"cradvntr.def\"",
            "\"cradvntr.pcx\"",
            "`cradvntr.pcx` is not a .DEF name",
        ),
        (
            "\"crdeflt.def\"",
            "\"crdeflt.pcx\"",
            "`crdeflt.pcx` is not a .DEF name",
        ),
        (
            "edges = 2",
            "edges = 3",
            "the cursor's hot spots end at frame 10: the arrow 0 or the edges 3 to 10 lie past \
             them",
        ),
        (
            "arrow = 0",
            "arrow = 10",
            "the cursor's hot spots end at frame 10: the arrow 10 or the edges 2 to 9 lie past \
             them",
        ),
        (
            "edge = 16",
            "edge = 0",
            "edge zones of 0 pixels in a frame of [800, 600]",
        ),
        (
            "edge = 16",
            "edge = 301",
            "edge zones of 301 pixels in a frame of [800, 600]",
        ),
        // The dialog's names (E24 M3 T2a).
        (
            "\"iam002.def\"",
            "\"iam002\"",
            "`iam002` is not a .DEF name",
        ),
        (
            "\"itpa.def\"",
            "\"itpa.pcx\"",
            "`itpa.pcx` is not a .DEF name",
        ),
        (
            "\"AdRollvr.pcx\"",
            "\"AdRollvr\"",
            "`AdRollvr` is not a .PCX name",
        ),
        (
            "\"smalfont.fnt\"",
            "\"smalfont\"",
            "`smalfont` is not a .FNT name",
        ),
        (
            "\"medfont.fnt\"",
            "\"medfont\"",
            "`medfont` is not a .FNT name",
        ),
        ("\"game.pal\"", "\"game\"", "`game` is not a .PAL name"),
        (
            "\"AResBar.pcx\"",
            "\"AResBar\"",
            "`AResBar` is not a .PCX name",
        ),
        (
            "\"iam011.def\"",
            "\"iam011\"",
            "`iam011` is not a .DEF name",
        ),
        // E24 M6 T5e part B: the town list's.
        (
            "\"TPGateS.pcx\"",
            "\"TPGateS.def\"",
            "`TPGateS.def` is not a .PCX name",
        ),
        // E24 M6 T6g: the view of the world's.
        (
            "\"VWsymbol.def\"",
            "\"VWsymbol\"",
            "`VWsymbol` is not a .DEF name",
        ),
        (
            "opens = 0",
            "opens = 1",
            "the world view opens at no zoom 1",
        ),
        // E24 L8: the puzzle map's and the dig's sounds.
        (
            "\"Obelisk.wav\"",
            "\"Obelisk.mp3\"",
            "`Obelisk.mp3` is not a .WAV name",
        ),
        (
            "\"UltimateArtifact.wav\"",
            "\"UltimateArtifact\"",
            "`UltimateArtifact` is not a .WAV name",
        ),
        (
            "step_ms = 220",
            "step_ms = 0",
            "the puzzle map's area [8, 8, 600, 552] or its dissolve's step of 0 ms",
        ),
        // E24 L9: the quest log's.
        (
            "\"QLexit.def\"",
            "\"QLexit\"",
            "`QLexit` is not a .DEF name",
        ),
        // Every table's by its keys (E24 M6 T8, R7-7: the hero screen's and the meeting's).
        (
            "list_frame = \"hpsyyy.pcx\"",
            "list_frame = \"hpsyyy.pxc\"",
            "`hpsyyy.pxc` under `list_frame` is not a .PCX or .DEF name",
        ),
        (
            "name_font = \"bigfont.fnt\"",
            "name_font = \"bigfont.pcx\"",
            "`bigfont.pcx` is not a .FNT name",
        ),
        (
            "font_palette = \"game.pal\"\nskills",
            "font_palette = \"game.def\"\nskills",
            "`game.def` is not a .PAL name",
        ),
    ] {
        let text = LAYOUT.replacen(from, to, 1);
        assert_eq!(AdventureLayout::parse(&text).unwrap_err(), message, "{to}");
    }
    let unknown = LAYOUT.replace("tile = 32", "tile = 32\nscale = 2");
    assert!(
        AdventureLayout::parse(&unknown)
            .unwrap_err()
            .contains("scale")
    );
}
