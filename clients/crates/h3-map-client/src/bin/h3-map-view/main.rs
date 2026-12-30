//! `h3-map-view`: the adventure map client's command line (E24). An adapter: it reads files and
//! prints; what it computes comes from the pure library. Its commands are `h3-map-client`'s (this
//! binary's modules until E24 M5 T2a), this binary one host of them.

use std::process::ExitCode;

use h3_map_client::{
    altar, army, book, connect, creature, gate, hall, hero, hill_fort, market, meeting, overview,
    play, quest_log, records, recruit, render, screens, sequences, situation, soak, split,
    start_gain, tavern, thieves_window, town, town_frames, town_window, university, window, world,
};

const USAGE: &str = "\
usage: h3-map-view <command> [options]

commands:
  gate [--install <dir>] [--map <dir>] [--maps <dir>]
          the map's real-asset gate: loads the map's asset tables (<map>/assets, default
          clients/map) and the adventure screen's layout (<map>/layouts/adventure.toml), the
          string catalogue beside it (<map>/../text/keys.toml, as every command reads it), finds
          every name they hold where the game searches it in the installation copy's four LOD
          archives and decodes it, and checks that each DEF's group 0 holds the frames the view
          draws: the edge's 36, the unexplored tiles' pieces', the corner gems' 8, and for the
          terrains, rivers and roads the highest picture any shipped map (<maps>, default
          <install>/Maps; a problem if absent or none is read) gives their code. It prints each DEF's frames, their
          encodings and the pixels that came from runs (the view skips runs in the terrains',
          rivers' and roads' frames: E24 design §1.3). Then every object picture of the game's
          Objects.txt and the shipped maps' templates: its shape and the pixels its .msk leaves
          undrawn (D8), and, listed, those a random object's picture loses drawn with its random
          template's masks (design §2.7); the templates with a visitable cell outside their
          .msk and the owners' and towns' pictures (design §2.9); the map's sounds (E24 M2 T5):
          every ambient loop and step sound in the sound archives, decoded, every terrain's music
          in <install>/MP3, decoded. It exits 1 on a problem. <dir> defaults to
          $H3_INSTALL, then to the repository's original-data/install, then to the
          installation h3-client finds.
  render <map.h3m> --view <x>,<y>[,<z>] [--at <ms>] [--cycles <k>] [--live <live.toml>]
         [--record <r.jsonl> [--packs <dir>] [--check]] [--viewer <0-7>]
         [--hidden <x0>,<y0>,<x1>,<y1>]... [--bugs fixed|original]
         [--install <dir>] [--map <dir>] [--out <file.png>] [--list]
          draws the adventure screen as the original does at that view (the tile x, y of level z,
          default 0, at the view's top-left) and moment: the frame's picture in the viewer's
          colours (--viewer, default 0, red), the map's terrain, rivers, roads and edge, its
          objects and their shadows in their owners' colours, the heroes and boats, the path's
          arrows, the unexplored tiles and the corner gems, and writes a PNG (default clients/out/map/<stem>-v<x>_<y>_<z>[-<ms>ms].png). The live part is
          the map's start with every tile explored but the rectangles --hidden gives on the view's
          level; the moment is --at ms (default 0) after the map's assets were loaded, on a clock
          that never runs late (a palette cycle step every 200 ms), its cycle steps --cycles
          when given (the original's, read by the harness). --live takes the live part the
          harness read from the original's memory (h3map.py's live.toml: the view, which must
          be --view; the palette steps, the rivers' apart when the original's load set them
          apart; the frame step; the viewer; every object's anchor, phase, template and owner,
          what the random ones became; the heroes and boats; the explored tiles; the path's
          arrows); its steps and viewer override --cycles, --at and --viewer. --bugs original
          reproduces the original's drawing bugs (for the comparisons; MCL-Q2, MCL-Q3, MCL-Q4,
          MCL-Q7).
          --list prints the draw list.
          --record (E24 M4 T3) takes a whole game's record of the engine's on that map file
          (gzip-compressed, as the engine reads it; a record that does not begin at the game's
          start is refused): its start's live part (the map's view, the panels, the mouse-over),
          built on the map's own objects, applied over --live's; the record's rules are read
          from --packs (default the repository's packs/). Keys the start does not write stay
          --live's. --check (it needs --record and --live) draws nothing and
          compares the record's start with --live's capture: the viewer, the explored tiles,
          the objects in sight, the heroes and boats on explored tiles, the panels, what
          choosing each hero and town shows (when the capture chose them) and the mouse-over
          over every explored tile; it prints what it compared and exits 1 on a difference.
          The assets come from the installation copy's archives (<dir> as for gate).
  sequences [<id>] [--frames <dir>] [--live <live.toml>] [--record <r.jsonl> --record-map
            <map.h3m> [--packs <dir>]] [--bugs fixed|original] [--install <dir>] [--map <dir>]
          replays the recorded sequences (<map>/sequences.toml, E24 M2) without the original:
          each one's situation built as `situation` builds it, its live part at 0
          (<map>/timelines/<id>-live.toml, or --live) drawn as `render --live` draws it, its
          inputs played by the map's timeline (the redraws every 180 ms, the palette steps every
          200 ms, the scroll by Ctrl and the direction keys and at the frame's edges, the cursor)
          and the screen drawn wherever it can change: the timeline (the view, the objects' and
          palette steps, the cursor and the box the screen changed in outside the panels) is
          compared line by line with <map>/timelines/<id>.txt. A walk (the selected hero the
          live part's, its paths the recorded ones: E24 M2 T3a) is drawn as the timeline has it
          (the hero lifted at the view's middle, the view slid by the walk's offset, the path's
          arrows left: E24 M2 T3b). With --frames (one sequence) the frame at each time the
          screen changed and at each time <dir>/frames/ holds the original's (t<ms>.npz,
          h3map.py frames) is written as <dir>/ours/t<ms>.png, the timeline as
          <dir>/ours.txt. With --record (one sequence; E24 M4 T4a2) the sequence is played from
          a whole game's record of its script (h3map.py makes it; --record-map the map file the
          engine played, --packs its packs' folder): the record's start and turns over the live
          part at 0, its walks' paths, points and reveals; its timeline's differences from the
          recorded one (`- ` the recorded line, `+ ` ours; <dir>/gaps.txt) must be
          <map>/timelines/<id>-gaps.txt's. --bugs defaults to original
          (the comparisons: the original's edge zones, MCL-Q6, and its cursor's even x). It
          exits 1 unless every sequence played is as recorded (or its gaps as listed).
  record <r.jsonl> --record-map <map.h3m> [--packs <dir>] [--timeline <file>]
         [--bugs fixed|original] [--install <dir>] [--map <dir>]
          plays a whole game's record without a recording, headless, to its end (E24 M4 T4c):
          the map file the engine played (--packs its packs' folder, default the repository's
          packs/), the record's start as the live part at 0, the viewer's commands as its
          player's input once the map waits (a walk's hero chosen, its path walked; End Turn;
          a box's answer, else its OK; a town's, a hero's or an army's command not shown), the
          other players' turns in sight as a computer's; every screen it shows drawn. It prints
          the millisecond of its end; --timeline writes its timeline. It exits 1 on what it
          cannot play.
  creature <situation.toml> --slot <n> --out <png> [--hero <k>] [--held]
           [--press dismiss|morale|luck] [--shown <group>,<frame>] [--install <dir>] [--map <dir>]
           [--packs <dir>]
          draws the map's creature dialog (E24 M6 T1b1) of Red's hero <k>'s (default 0) stack
          in slot <n> as the hero screen opens it, from the engine's facts of the situation's map
          begun with the repository's packs: modal (its Dismiss for more than one stack), or
          --held (a right click's); --press the Dismiss clicked (its question) or a right press
          on morale's or luck's picture (its description); --shown the creature's group and
          frame. Alone on a black screen, the original's profile; prints each box drawn.
  split <situation.toml> --from <n> --to <n> --out <png> [--hero <k>] [--input <input>]...
        [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the map's split dialog (E24 M6 T1b2) of Red's hero <k>'s (default 0) stack in
          slot --from shared with slot --to, as the hero screen opens it, from the engine's view
          of the situation's map begun with the repository's packs, after the inputs in their
          order: hover:<spot>, click:<spot>, press:<spot>, move:<spot>, release (a spot an item,
          source, target, ok, cancel, left, right, background, or <x>,<y>), type:<characters>,
          key:<backspace|home|end|left|right|delete|enter|escape>. Open: alone on a black
          screen, the original's profile, its box and counts printed; closed: its answer, the
          engine's command applied and the hero's army after.
  army <situation.toml> --step <up|down|left|right> --out <png> [--hero <k>]
        [--input <input>]... [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the map's army dialog (E24 M6 T1c1) the engine opens when Red's hero <k>
          (default 0) of the situation's map begun with the repository's packs steps one tile
          (an own mine's Leave Guards, an event's creatures with no room), after the inputs in
          their order: hover:<spot>, click:<spot> (a spot upper:<slot>, lower:<slot>, portrait,
          crest, split, ok, background, or <x>,<y>), down:shift, up:shift. Open: alone on a
          black screen, the original's profile, its box, status line and mode printed; closed by
          its OK: `answer ok`.
  recruit <situation.toml> --step <up|down|left|right> --out <png> [--hero <k>]
          [--shown <group>,<frame>]... [--input <input>]... [--install <dir>] [--map <dir>]
          [--packs <dir>]
          draws the map's recruit dialog (E24 M6 T2a) the engine opens when Red's hero <k>
          (default 0) of the situation's map begun with the repository's packs steps one tile
          onto a source (its hire question accepted), each card's creature at the --shown group
          and frame (in the cards' order), after the inputs in their order: hover:<spot>,
          click:<spot>, press:<spot>, rpress:<spot>, move:<spot>, release (a spot an item, max,
          recruit, cancel, amount, card:<i>, left, right, background, or <x>,<y>),
          type:<characters>, key:<backspace|home|end|enter|escape|m>. Open: alone on a black
          screen, the original's profile, its box and what it holds printed; an answer printed.
  university <situation.toml> --step <up|down|left|right> --out <png> [--hero <k>]
          [--input <input>]... [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the map's University dialog (E24 M6 T6b) the engine opens when Red's hero <k>
          (default 0) of the situation's map begun with the repository's packs steps one tile
          onto a University, after the inputs in their order: hover:<spot>, click:<spot>,
          press:<spot>, rpress:<spot>, release, rrelease (a spot ok, buy, cancel, gold, chosen,
          icon:<i>, background, box, or <x>,<y>), key:<enter|escape>; the engine's four skills
          first. Open: alone on a black screen, the original's profile, its boxes, page and
          status line printed; closed: the hero's skills and the treasury.
  quest-log <situation.toml> --out <png> [--input <input>]... [--install <dir>] [--map <dir>]
          [--packs <dir>]
          draws the quest log (E24 L9) of Red's view after its heroes visited, in the engine, the
          quest objects the situation's visits name, after the inputs in their order:
          hover:<spot>, click:<spot>, press:<spot>, rpress:<spot>, release, rrelease (a spot ok,
          row:<0 to 15>, or <x>,<y>), key:<enter|escape|q>; each quest's anchor, variant and seer
          first. Open: alone on a black screen, the original's profile, its box and the first quest
          shown printed; closed: `answer closed`.
  altar <situation.toml> --step <up|down|left|right> --out <png> [--hero <k>]
          [--input <input>]... [--level-up <facts>]... [--shown <group>,<frame>] [--before-sod]
          [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the Altar of Sacrifice's window (E24 M6 T6f) the engine opens when Red's hero <k>
          (default 0) of the situation's map begun with the repository's packs steps one tile
          onto an Altar, after the inputs in their order: hover:<spot>, click:<spot>,
          press:<spot>, rpress:<spot>, release, rrelease (a spot worn:<p>, backpack:<i>,
          place:<k>, slot:<s>, side:<s>, an item's name, bar-left, bar-right, or <x>,<y>),
          key:<enter|escape|1|2>; --level-up <level>:<primary>:<left>,<right> the original's own
          draw of a level-up's dialog, --shown a creature type's dialog's creature. Open: alone
          on a black screen, the original's profile, its boxes, what it holds, the hero as it
          leaves it and the cursor printed; closed: the hero.
  world <map.h3m> --view <x>,<y>[,<z>] [render's options] [--spell <3|5> --mastery <0-3>]
          [--input <input>]...
          draws the view of the world (E24 M6 T6g) over the still `render` draws, for View Earth
          (3) or View Air (5) at a mastery or the plain view, after the inputs in their order:
          move:<x>,<y>, press:<x>,<y>, click:<x>,<y>, release, key:<scan code>, keydown:<scan
          code>. Prints each drawing's part of the map, `puzzle` and `closed`.
  options <map.h3m> --view <x>,<y>[,<z>] [render's options] [--dig] [--replay]
          [--hovered <id>] [--input <input>]...
  puzzle <map.h3m> --view <x>,<y>[,<z>] [render's options] [--script <file>] [--player <n>]
          [--step <0-8>] [--mark <i>,<j>] [--input <input>]...
          draw the Adventure Options window or the puzzle map (E24 L8) over the still `render`
          draws, after the inputs in their order: move:<x>,<y>, press:<x>,<y>, click:<x>,<y>,
          right:<x>,<y>, release, rightup, key:<scan code>, keydown:<scan code>. The puzzle is
          the engine's, of player <n> after the script's lines (`play --script`'s), at a step of
          its dissolve, the original's mark at a place of the view. Prints the item entered, what
          a button chose, `closed`, the puzzle's counts.
  market <situation.toml> --step <up|down|left|right> --out <png> [--hero <k>]
          [--input <input>]... [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the map's market window (E24 M6 T6d1) the engine opens when Red's hero <k>
          (default 0) of the situation's map begun with the repository's packs steps one tile
          onto a Trading Post, after the inputs in their order: hover:<spot>, click:<spot>,
          press:<spot>, rpress:<spot>, release, rrelease (a spot trade, max, ok, resources,
          transfer, give:<r>, take:<r>, player:<k>, bar-left, bar-right, background, or <x>,<y>),
          key:<enter|escape>. Open: alone on a black screen, the original's profile, its box,
          screen, picks, amount and status line printed; closed: each player's treasury.
  hill-fort <situation.toml> --step <up|down|left|right> --out <png> [--hero <k>]
          [--type-shown <group>,<frame>] [--input <input>]... [--install <dir>] [--map <dir>]
          [--packs <dir>]
          draws a Hill Fort's window (E24 M6 T6e) the engine opens when Red's hero <k> (default
          0) of the situation's map begun with the repository's packs steps one tile onto a Hill
          Fort, after the inputs in their order: hover:<spot>, click:<spot>, press:<spot>,
          rpress:<spot>, release, rrelease (a spot ok, all, portrait, title, status, row:<i>,
          creature:<i>, count:<i>, gold:<i>, second:<i>, sum:<r>, or <x>,<y>),
          key:<enter|escape|1-7|a>; a creature's dialog's picture at --type-shown. Open: alone on
          a black screen, the original's profile, its boxes, rows' states and status line
          printed; closed: the hero's army and the treasury.
  overview <situation.toml> --out <dir> [--input <input>]... [--shown <shot>:<g>,<f>[;<g>,<f>]]...
          [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the Kingdom Overview (E24 L10) of Red's game of the situation's map begun with the
          repository's packs, the heroes it puts into garrisons brought in, after the inputs in
          their order: hover:<spot>, click:<spot>, press:<spot>, rpress:<spot>, release, rrelease
          (a spot #<item's id> or <x>,<y>), key:<name>, reopen (once closed), shot:<name>: the
          whole screen into <dir>/<name>.png, a creature's picture at --shown, its report, page, top
          rows and status line printed; closed: where to.
  start <situation.toml> --out <png> [--held] [--answer <yes|no>] [--install <dir>] [--map <dir>]
        [--packs <dir>]
          draws the question of the combination a new game's artifact bonus completes on Red's hero
          (E24 M6 T9), the situation's map begun with it by the repository's packs: over the loading
          screen, the original's profile, its OK held by Enter with --held; with an answer the
          hero's worn artifacts after it.
  tavern <situation.toml> --step <up|down|left|right> --out <dir> [--hero <k>]
         [--input <ms>:<input>]... [--shot <ms>]... [--missing <0|1>] [--rumour <rumour>]
         [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the tavern dialog (E24 M6 T6c1b) the engine opens when Red's hero <k> (default 0)
          of the situation's map begun with the repository's packs steps one tile onto a map
          Tavern, its inputs at their milliseconds after the opening: hover:<spot>, click:<spot>,
          press:<spot>, rpress:<spot>, release, rrelease (a spot recruit, thieves, cancel, gold,
          offer:<0|1>, title, rumour, heroes, description, background, or <x>,<y>),
          key:<enter|escape|t>; an offer emptied (--missing), the rumour given (none, text:<row>,
          map:<i>, leader:<statistic>:<player>, region:<r>:<surface|underground>,
          terrain:<handle>) else the engine's. The engine's offers and rumour first; each shot
          alone on a black screen in <dir>/ours-<ms>.png, the original's profile, its boxes,
          status line (held and shown), clip frame and selection printed; an answer printed.
  tavern <situation.toml> --offers [--install <dir>] [--map <dir>] [--packs <dir>]
          prints the engine's offers and rumour of the situation's map begun (E24 M7 T6e2), no
          step and no dialog: a town sequence's `tavern` writes them into the original's game.
  hero <situation.toml> --out <png> [--hero <k>] [--step <up|down|left|right>]
       [--input <input>]... [--shown <group>,<frame>] [--pointer <x>,<y>] [--install <dir>]
       [--map <dir>] [--packs <dir>]
          draws the map's hero screen (E24 M6 T3b1) of Red's hero <k> (default 0) of the
          situation's map begun with the repository's packs, as it opens: alone on a black
          screen, the original's profile, its box and the facts it shows printed; after the
          inputs in their order: hover:<x>,<y>, click:<x>,<y>, sclick:<x>,<y> (Shift held),
          rpress:<x>,<y> (the right button held: last alone), rclick:<x>,<y>, press:<x>,<y> and
          release:<x>,<y> (the left button's apart), key:<enter|escape|l|t|b|d|q> (since E24 M6
          T5c1 a click on the worn Spell Book opens the spell book over the screen, its keys
          key:<a|c|left|right|up|down> too), the boxes and windows over it printed after its own;
          after a step onto the object beside it with --step (E24 M6 T9).
  book <situation.toml> --out <png> [--hero <k>] [--input <input>]... [--animated] [--install <dir>]
       [--map <dir>] [--packs <dir>]
          draws the map's spell book (E24 M6 T5c1) of Red's hero <k> (default 0) of the
          situation's map begun with the repository's packs, opened by the cast button (the
          adventure bookmark; the hero's spells, masteries, costs and damages the engine's),
          after the inputs in their order (the hero screen's: hover:, click:, rpress: last alone,
          rclick: at <x>,<y> on the screen; key:<enter|escape|a|c|left|right|up|down>; with the
          book closed key:c opens it again), the box a press shows over it; with --animated a turn
          plays its clip, the clock stepped by wait:<ms> alone (E24 M6 T9): alone on a black
          screen, the original's profile; each opening, close or cast, the book's bookmark, tab,
          page, places, spell points, status line and boxes printed.
  meeting <situation.toml> --step <up|down|left|right> --out <png> [--hero <k>]
          [--input hover:<x>,<y>]... [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the meeting's exchange screen (E24 M6 T4b1) as it opens: Red's hero <k> (default
          0) of the situation's map begun with the repository's packs stepped onto another of
          Red's heroes by the engine, the screen from Red's view after the mouse's moves (the
          status line's text), the original's profile; its box, each side's facts and the status
          line printed.
  situation <situation.toml> --out <map.h3m> [--install <dir>]
          writes a situation's map (clients/map/situations/; E24 M1 T3b2) with the adventure
          lane's writer, the shipped maps its copies name read from <dir>/Maps (a situation
          that names a shipped map whole, `map`, is the harness's to load: refused).
  town <kept.toml> --out <png> [--install <dir>] [--map <dir>]
          draws the town screen (E24 M7 T2a, T2b) at a still of the original's: the kept live
          part (clients/map/town/kept/<id>.toml) gives the town's faction, its buildings standing
          and ever built and the still's moment; the pieces from the town tables (<map>/town),
          checked against the ones the original held, and the panel from the still's facts,
          checked against its kept items (a difference fails); the view at the still's frame step,
          the panel, the resource bar and the map's arrow at the kept pointer.
  hall <kept.toml> --out <png> [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the hall (E24 M7 T4c1) at a still of the original's: the still's entry in
          <map>/town/hall.toml gives its situation, begun by the engine, its town, its hovers and
          the building whose dialog opens (held by a right press: the popup); the town's buildings
          and the hall's offer the engine's (checked against the kept live part
          clients/map/town/kept/hall-<id>.toml), the treasury, the day's mark and the water the
          kept part's; the hall's and the dialog's items checked against the kept ones (a
          difference fails); the hall, the kingdom's resource bar, the dialog and the map's arrow
          at the kept pointer.
  fort <kept.toml> --out <png> [--install <dir>] [--map <dir>] [--packs <dir>]
  guild <kept.toml> --out <png> [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the fort's window or the Mage Guild's (E24 M7 T5c1) at a still of the original's:
          the still's entry in <map>/town/fort.toml or guild.toml gives its situation, begun by
          the engine, its town, its hovers and a point pressed (right: held); the town's
          buildings, the fort's counts and Portal and the guild's counts the engine's (checked
          against the kept live part clients/map/town/kept/<fort|guild>-<id>.toml), the treasury
          and the guild's spells (the original's draw) the kept part's; the window's items and
          what the press opened (the hire, a box) checked against the kept ones; the window, the
          kingdom's resource bar, the press's dialog and the map's arrow at the kept pointer.
  thieves <kept.toml> --out <png> [--install <dir>] [--map <dir>] [--packs <dir>]
          draws the Thieves' Guild's window (E24 M7 T6b3) at a still of the original's: the
          still's entry in <map>/town/thieves.toml gives its situation, its opening, its hovers
          and a point right-pressed; the guild's facts (the places, the players, the best heroes,
          skills, tactics and creatures, the resource bar) the kept live part's
          (clients/map/town/kept/thieves-<id>.toml), the own best hero's screen and best
          creature's dialog from the situation begun by the engine; the window's items and what
          the press opened checked against the kept ones; the window, the kingdom's resource bar,
          the press's box or dialog held and the map's arrow at the kept pointer (none held).
  town-frames <id> --out <dir> [--install <dir>] [--map <dir>]
          replays a town sequence (<map>/town/sequences.toml, E24 M7 T2c1) without the original:
          its kept live part (<map>/town/timelines/<id>-live.toml) and situation give the town,
          its inputs are played millisecond by millisecond (the opening's fades, the frame steps,
          the hover and its outlines, the cursor, Exit), the numbers its timeline holds compared
          with <map>/town/timelines/<id>.txt (a difference fails, as does an input not modelled
          yet), and the whole screen written as <dir>/ours/t<ms>.png wherever ours changed or the
          timeline holds a screen, our numbers as <dir>/ours.txt.
  window <sequence | situation | --record <r.jsonl> --record-map <map.h3m> [--packs <dir>]>
         [--keys <file>] [--scale <n>] [--vsync] [--fullscreen]
         [--drawn-cursor] [--mute] [--cues <file>] [--bugs fixed|original] [--install <dir>]
         [--map <dir>] [--check <s> | --measure <s>]
          shows a recorded sequence (<map>/sequences.toml: its inputs replayed at their times,
          the cursor the recording's) or a situation (<map>/situations/<id>.toml, with its kept
          live part if any; the viewer's hero selected when it has one only) in a window at the
          original's frame times, as `sequences` draws it; past a sequence's inputs, and in a
          situation from the start, the map takes the keys and the mouse (E24 M2 T4b): Ctrl and
          a direction key (the keypad's too) scroll, a direction key steps the selected hero (a
          held key repeats), the pointer at the frame's edges scrolls with the edge cursors, a
          click shows a path the map knows and on its destination walks it; the cursor is the
          hardware one (--drawn-cursor or F9: drawn in the frame at the mouse poll's point). The
          map's sound plays (E24 M2 T5): the terrain's music, the walking hero's step sound, the
          objects' ambient loops within three tiles of the view's middle; --mute plays none,
          --cues writes each cue played with the clock's millisecond. Every key goes through a
          table of commands (E24 M2 T4a, provisional): F2 switches the music, F3 the effects,
          Ctrl+F5 pauses, Ctrl+F6 shows the next frame while paused, Ctrl+F7 restarts, Ctrl+F8
          turns vsync on or off, F9 the cursor's kind, F11 fullscreen, Esc quits (the battle
          window's own keys too); the
          panels' hotkeys are the original's letters (E24 M3 T6b1), Space chooses the selected
          hero again and visits what it stands on (T6b3), V opens the plain view of the world in
          play (E24 M6 T9), Enter and Escape a message box's OK and
          Cancel (E24 M4 T1a), 1 and 2 a level-up's offers (T2c). A user's file (--keys, else
          keys.toml in the working directory, else in the player's folder, when there is one:
          clients/README.md; its [map] table, the battle window's
          [battle]) overrides the defaults command by command, e.g. `[map]` then `pause =
          [\"P\"]`, `quit = [\"Escape\", \"Ctrl+F12\"]` (the commands: scroll-north ...
          scroll-north-west, hero-north ... hero-north-west, kingdom-overview, underground,
          quest-log, sleep, wake, move-hero, cast-spell, adventure-options, system-options,
          next-hero, end-turn, visit, view-world, box-ok, box-cancel, offer-left, offer-right,
          music, effects, pause, frame, restart, vsync, cursor,
          fullscreen, quit, faster, slower, next-command; [] unbinds one). Without the window's
          focus the effects are held and the music fades out, both coming back with it (T6b3).
          --record (E24 M4 T4c) plays a whole game's record as `record` does, in the window:
          past its last input the map takes the keys and the mouse; Ctrl+F2 plays it twice as
          fast (up to 8 times), Ctrl+F3 half as fast, Ctrl+F4 on to its next input, with the
          window's own pause, a frame on and restart.
          --bugs defaults to fixed; original reproduces the original's bugs (the drawing's as for
          render, the edge zones, MCL-Q8's ambient loops sharing a bit, MCL-Q12's music kept on
          the wrong terrain, MCL-Q22's hint hidden by a redraw, MCL-Q24's and MCL-Q28's
          hotkey released during a hold but its button left pressed).
          --check <s> and --measure <s> run unattended for <s> seconds (the window's own keys but Esc do
          nothing; the map's input is taken) and report when each frame showed against its time
          and how long the frames took to make;
          --check also reads every frame back and compares it with the frame composed, compares
          each frame made with the screen's own pixels widened one by one, and plays every
          action headless to check each change shown (exit 1 on a difference).
  play <map.h3m> [--seed <n>] [--humans <c>,...] [--duration <record>] [--keys <file>]
       [--scale <n>] [--mute] [--bugs fixed|original] [--install <dir>] [--map <dir>]
       [--check <s> | --measure <s> | --turns <n> | --script <file>] [--by-hand]
       [--records <dir>] [--replay <file>] [--cues <file>] [--frames <dir>]
          begins a game on a map file as the game shell's Begin makes it (E24 M5 T2b): the map
          imported, its humans the import's or only the colours --humans names (0 red to 7), the
          setup validated by the engine, the game's seed --seed (default 0), the turn's duration
          --duration (turndur.txt's record, 0 to 10, default 10 unlimited); and plays it as the
          shell will (`h3_map_client::play::play`), hosted in-process with a seat per player, in
          a window and on a sound of its own lent to play, with the map's keys and mouse as
          `window`'s (but the window's pause, frame, restart and playback keys, which do nothing:
          the session's clock times the turn, E24 M5 T8). It prints the window's report and how play ended (MainMenu: the quit key or
          the unattended run's end; Quit: the window closed). --check and --measure as
          `window`'s; with --by-hand (E24 M5 T7b) their battles take the window's mouse and keys
          as an attended run's (a game played by hand under --check), not the unattended
          presses, and with --frames (E24 M6 T9) the map's frames written there as they show
          (`t<ms>.xrgb`: `h3play.py against`). Headless instead: --turns, that many End Turns of the humans in turn (E24 M5
          T3a); --script, a script's lines played in turn (E24 M5 T7a): a human's command a line,
          `<player> <command>` as `h3 adventure run --script` reads it, `<player> to <hero>
          <x,y,z>` (a walk as a click on the tile gives it) or `<player> auto` (its battle by
          Auto Combat), `#` a comment; a line for each. --records writes each human's record at
          the end (`<stem>.player-<k>.jsonl`, for `record`), --replay the game's adventure replay
          (for `h3 adventure verify` and `h3-server record`).
  connect <ws://…|wss://…> ((--upload <map.h3m> --rules <id> | --offer <id> | --game <id>)
          --player <index> [--computer <index>]… [--token <t>]
          | (--host <name> --map <map.h3m> [--rules <id>] [--colour <c>] [--difficulty <d>]
          [--duration <minutes>|unlimited] [--begin-when <n>] | --join <id|name>)
          [--town <t>] [--hero <type>] [--bonus <b>] [--say <line>]…) [--name <display>]
          [--pins <file>] [--packs <dir>] [--days <n>] [--script <file>] [--drop <day>]
          [--drop-battle <day>] [--lose <day>] [--resign <day> | --leave <day>] [--seats <file>]
          [--record <file>] [--window [--install <dir>] [--map <dir>] [--keys <file>] [--scale <n>]
          [--mute] [--bugs fixed|original] [--check <s> | --measure <s>] [--drawn-cursor]
          [--pressed]]
          a seat of a server's whole game, headless (E24 M8 T4a): dials the server, checks its
          welcome (its key pinned per address in --pins, default pins.txt), creates a game of the
          map file under the server's rules for hosts' maps (--upload, --rules) or of its offer
          (--offer), the map's players --computer names the server's computer's (E24 M8 T4b), or
          joins game <id>, taking the seat of the map's player <index> (--token re-takes one
          taken before), runs the content check (the manifest's packs, profile and options
          compiled from --packs, default the repository's packs/), plays the lines of its player
          in --script (as `play --script` reads them: each waits for its turn, a battle line for
          its battle and its side's turn; E24 M8 T4b), then plays the seat with a plain player
          (its open decision's first answer, else End Turn) until the game ends or its view's day
          is past --days; a line per step. Once its view shows day --drop (outside a battle) it
          drops its connection and re-takes the seat by its token, what it missed from the seat's
          record (E24 M8 T4c); --drop-battle does so inside its first battle from that day on, once
          a command of its own was answered there. A connection lost by itself is dialed again until
          the seat is back (E24 M8 T8a: five minutes at most without --window); --lose closes it so
          at a day, for two seconds. The seat's token is kept in --seats (default seats.toml beside
          --pins) and taken from there when --game is joined without --token, forgotten once it
          takes nothing (E24 M8 T8b); in its first turn from day --resign on the seat gives its
          player up for good, from day --leave on it leaves the server, its token good. At the end
          it checks the seat's record against the server's (the part the server keeps, byte for
          byte), writes it to --record and tells the other players' chat lines it heard (E24 M8
          T5c3: `heard from player <k>: <line>`, a whisper `whispered by …`). With --window (E24 M8
          T5a) the seat is played by hand in a window
          (play's window flags, the rules compiled from --packs): its view opens at the seat's
          turn and stays through the other players' turns (End Turn waits for its next turn, the
          others' turns then played as a computer's; the reach and the hall's offer asked without
          waiting), until the game ends or the window closes; no --days or --script. Its --drop
          (E24 M8 T5c2) drops the connection at the window's first pass at that day and re-takes
          the seat, the view living on. An unattended run's battles are played by hand too (the
          window's mouse and keys), unless --pressed (E24 M8 T6a): then the battle client's
          presser plays the seat's turns and closes the result, as play's.
          Through a game in setup (E24 M8 T7b3), the original's network scenario screen by flags:
          --host opens one named <name> with the map file --map under --rules (default the
          server's first), takes --colour (red to pink or 0 to 7; default the server's), sets
          --difficulty (easy to impossible or 0 to 4) and --duration (a turn's minutes), and
          begins once --begin-when slots hold a colour (default 2); --join waits for the setup of
          that id or name and joins it. Both set their own --town (castle to conflux, 0 to 8 or
          random), --hero (a hero type's number, or random) and --bonus (random, artifact, gold,
          resource) and say each --say to the others. A line for each arrival, leaving, choice,
          line and refusal; the begun game's seat then plays on as above.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((command, rest)) if command == "creature" => match creature::Options::parse(rest) {
            Ok(options) => creature::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "army" => match army::Options::parse(rest) {
            Ok(options) => army::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "hero" => match hero::Options::parse(rest) {
            Ok(options) => hero::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "book" => match book::Options::parse(rest) {
            Ok(options) => book::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "meeting" => match meeting::Options::parse(rest) {
            Ok(options) => meeting::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "recruit" => match recruit::Options::parse(rest) {
            Ok(options) => recruit::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "tavern" => match tavern::Options::parse(rest) {
            Ok(options) => tavern::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "altar" => match altar::Options::parse(rest) {
            Ok(options) => altar::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "market" => match market::Options::parse(rest) {
            Ok(options) => market::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "hill-fort" => match hill_fort::Options::parse(rest) {
            Ok(options) => hill_fort::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "overview" => match overview::Options::parse(rest) {
            Ok(options) => overview::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "start" => match start_gain::Options::parse(rest) {
            Ok(options) => start_gain::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "options" || command == "puzzle" => {
            match screens::Options::parse(command, rest) {
                Ok(options) => screens::run(&options),
                Err(message) => {
                    eprintln!("{message}");
                    ExitCode::from(2)
                }
            }
        }
        Some((command, rest)) if command == "world" => match world::Options::parse(rest) {
            Ok(options) => world::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "university" => {
            match university::Options::parse(rest) {
                Ok(options) => university::run(&options),
                Err(message) => {
                    eprintln!("{message}");
                    ExitCode::from(2)
                }
            }
        }
        Some((command, rest)) if command == "quest-log" => match quest_log::Options::parse(rest) {
            Ok(options) => quest_log::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "split" => match split::Options::parse(rest) {
            Ok(options) => split::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "gate" => match gate::Options::parse(rest) {
            Ok(options) => gate::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "render" => match render::Options::parse(rest) {
            Ok(options) => render::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "record" => match records::Options::parse(rest) {
            Ok(options) => records::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "sequences" => match sequences::Options::parse(rest) {
            Ok(options) => sequences::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "situation" => match situation::Options::parse(rest) {
            Ok(options) => situation::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "fort" || command == "guild" => {
            let kind = if command == "fort" {
                town_window::Kind::Fort
            } else {
                town_window::Kind::Guild
            };
            match town_window::Options::parse(kind, rest) {
                Ok(options) => town_window::run(&options),
                Err(message) => {
                    eprintln!("{message}");
                    ExitCode::from(2)
                }
            }
        }
        Some((command, rest)) if command == "thieves" => {
            match thieves_window::Options::parse(rest) {
                Ok(options) => thieves_window::run(&options),
                Err(message) => {
                    eprintln!("{message}");
                    ExitCode::from(2)
                }
            }
        }
        Some((command, rest)) if command == "hall" => match hall::Options::parse(rest) {
            Ok(options) => hall::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "town" => match town::Options::parse(rest) {
            Ok(options) => town::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "town-frames" => {
            match town_frames::Options::parse(rest) {
                Ok(options) => town_frames::run(&options),
                Err(message) => {
                    eprintln!("{message}");
                    ExitCode::from(2)
                }
            }
        }
        Some((command, rest)) if command == "window" => match window::Options::parse(rest) {
            Ok(options) => window::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "connect" => match connect::Options::parse(rest) {
            Ok(options) => connect::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "play" => match play::Options::parse(rest) {
            Ok(options) => play::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Some((command, rest)) if command == "soak" => match soak::Options::parse(rest) {
            Ok(options) => soak::run(&options),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        _ => {
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
