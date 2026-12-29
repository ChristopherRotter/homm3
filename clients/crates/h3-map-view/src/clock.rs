//! The turn's clock as shown (E24 M5 T5 part five, *provisional*; `docs/epics/E24-design.md`
//! §5.32): a timed turn's warnings (`turn_timer_poll` 0x557AF0 from the tick every 60 ms: their
//! schedule from the turn's start and limit, the text by the time left), the screen chat they go
//! into (`screen_chat` 0x69D7B0: its ring of entries, each line's life from its first view draw,
//! `chat_expire` 0x553DF0) and the expiry's box (GENRLTXT 202). The timeline (`crate::timeline`)
//! runs them; the adapter lays the box out and the scene draws the chat's text item (the
//! adventure dialog's 37) with the texts given here. Since E24 M8 T5b2c4b (design-m8 §8.30) the
//! chat's other lines ([`Said`]): a player's (chat.wav; past its life the next of them 10 s more,
//! `chat_expire`), another human's turn and a ping (system lines, sysmsg.wav); since E24 M8 T8b a
//! player who left (a system line, playexit.wav). A battle shows the same chat over its
//! battlefield (E24 M8, design-m8 §8.55: [`crate::battle_chat`]; `chat_freeze` 0x554050 holds it
//! only while the battle's screen is made and shown). *Not built:* the wrapped lines' count of the
//! text built (`chat_text_build` 0x553EE0: each line taken as one; `MCL-STUB-36`).

use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::text::{Args, Catalogue};
use serde::Deserialize;

/// The clock's numbers and sound (the tables' `[map.clock]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClockArt {
    /// The tick's period for the warnings' poll, ms (60: `tick_60ms_time` 0x6989AC, set to now +
    /// 60 when it runs).
    pub tick: u32,
    /// A chat line's life from its first view draw, ms (20 000: `chat_expire` 0x553DF0, one line
    /// removed a draw once the oldest is older).
    pub life: u32,
    /// The chat's entries (20: its ring, a 21st dropping the oldest, `chat_add_line` 0x553877).
    pub entries: usize,
    /// A warning's sound (`timeover.wav`, the chat's +0x3C: `chat_sounds_load` 0x5537B0).
    pub sound: String,
    /// The time a player's line past its life gives the next ones when the oldest leaves, ms
    /// (10 000: `chat_expire` 0x553EA4, a system line none; E24 M8 T5b2c4b).
    pub more: u32,
    /// A player's line's sound (`chat.wav`, the chat's +0x30: `chat_add_line` 0x55391D).
    pub chat: String,
    /// A system line's sound (`sysmsg.wav`, the chat's +0x38: `chat_message` 0x553AA0).
    pub system: String,
    /// A player's leaving's sound (`playexit.wav`, `chat_message_leave` 0x553B60; E24 M8 T8b).
    pub exit: String,
    /// A box's deadline when opened with less than it left in the turn, ms (15 000:
    /// `message_box_build` 0x4F6990, `turn_timer_ends_within(15 000)`; the expiry's box so).
    pub deadline: u32,
}

impl Default for ClockArt {
    /// No clock's numbers: a tick every millisecond, lines that live for ever, no sound.
    fn default() -> Self {
        Self {
            tick: 1,
            life: u32::MAX,
            entries: 0,
            sound: String::new(),
            more: 0,
            chat: String::new(),
            system: String::new(),
            exit: String::new(),
            deadline: 0,
        }
    }
}

/// The string catalogue's keys the clock shows (`clients/text/keys.toml`); since E24 M8 T6b3 the
/// wait's for another player's level-up (`crate::timeline::WaitBox`, laid out by the host).
pub const KEYS: [&str; 6] = [
    "map.clock.system",
    "map.clock.seconds",
    "map.clock.minute",
    "map.clock.minutes",
    "map.clock.expired",
    "map.wait.level-up",
];

/// The map client's own keys the clock shows (`clients/text/map/keys.toml`): a battle's chess
/// clock's run-out (E24 M8 T6b2, [`Said::Out`]); the server's connection lost and back (E24 M8
/// T8a, [`link_text`]); since E24 M8 T8b why its seat is gone (the host's boxes), and another seat
/// away and back; why a server's game was not saved (design-m8 §8.63); a chat line the server
/// refused (§8.29).
pub const OWN_KEYS: [&str; 18] = [
    "map.clock.battle-expired",
    "map.link.lost",
    "map.link.back",
    "map.chat.unsaid",
    "map.chat.saved",
    "map.save.off",
    "map.save.name",
    "map.save.full",
    "map.save.failed",
    "map.save.lost",
    "map.gone.handed",
    "map.gone.stopped",
    "map.gone.replaced",
    "map.gone.void",
    "map.gone.over",
    "map.seat.away",
    "map.seat.waits",
    "map.seat.back",
];

/// What happened to the seat's connection to its server (E24 M8 T8a, design-m8 §8.50, MCL-Q146,
/// *provisional*: the original drops a silent player from the game, no machine re-joins it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Linked {
    /// Lost, and dialed again.
    Lost,
    /// The seat re-joined.
    Back,
    /// A line the viewer typed that the server refused (E24 M8, the second look, design-m8 §8.29:
    /// the client's own; over the client's pace no line goes at all).
    Unsaid,
    /// Another player left the game, its colour (given) the computer's from then (E24 M8 T8b:
    /// `chat_message_leave` 0x553B60 at a player's leaving).
    Left(u8),
    /// Another player's seat lost its connection (E24 M8 T8b, MCL-Q150 (a): the client's own; the
    /// original drops the player at once, [`Linked::Left`]).
    Away {
        /// Its colour.
        colour: u8,
        /// What is left of its grace, ms: past it the computer plays it on; none, the game keeps
        /// its place however long.
        grace_ms: Option<u32>,
    },
    /// The seat of the colour's player is held again.
    Returned(u8),
    /// The viewer hosts the game now (`network_message`'s 1015: GENRLTXT 471 on the new host's
    /// machine alone).
    Hosts,
    /// The colour's player, the viewer too, saved a server's game under a name (E24 M8, design-m8
    /// §8.70: the user's wish; the original tells nobody).
    Saved(u8),
}

/// The connection's line ([`Linked`]): the client's own text after GENRLTXT 54, or GENRLTXT 470
/// with the name of the player who left, each colour named by `name` (as [`said_text`]'s); a
/// system line of the chat. A grace is told in whole minutes begun.
#[must_use]
pub fn link_text(texts: &Catalogue, linked: Linked, name: &dyn Fn(u8) -> String) -> String {
    let named = |key: &str, colour: u8| texts.text(key, &Args::new().text("name", &name(colour)));
    let said = match linked {
        Linked::Lost => texts.text("map.link.lost", &Args::new()),
        Linked::Back => texts.text("map.link.back", &Args::new()),
        Linked::Unsaid => texts.text("map.chat.unsaid", &Args::new()),
        Linked::Left(c) => named("map.chat.left", c),
        Linked::Away {
            colour,
            grace_ms: Some(ms),
        } => {
            let minutes = i64::from(ms.div_ceil(60_000).max(1));
            let args = Args::new()
                .text("name", &name(colour))
                .number("minutes", minutes);
            texts.text("map.seat.away", &args)
        }
        Linked::Away { colour, .. } => named("map.seat.waits", colour),
        Linked::Returned(c) => named("map.seat.back", c),
        Linked::Hosts => texts.text("map.chat.host", &Args::new()),
        Linked::Saved(c) => named("map.chat.saved", c),
    };
    system(texts, &said)
}

/// A warning's text by the time left (`turn_timer_poll`'s GENRLTXT 627 to 630).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// Whole seconds (627 for one, 628 `%d` else).
    Seconds(u32),
    /// A minute (629).
    Minute,
    /// Minutes in tenths (630, `%0.1f`).
    Minutes(u32),
}

/// The first warning's interval from a turn's start (`turn_timer_start` 0x557D90): half of a limit
/// of a minute or less, else a quarter of it.
#[must_use]
pub const fn first(limit: u32) -> u32 {
    if limit <= 60_000 {
        limit / 2
    } else {
        limit / 4
    }
}

/// The warning `left` ms before the end shows (0x557B6F to 0x557C5B): above a minute the minutes
/// (629 below 1.2 of them, *provisional*: "0.8 to 1.2 minutes", the f32's test not built; no
/// schedule of the original's shows it, survey §3), else the whole seconds, 29 shown as 30.
#[must_use]
pub fn warning(left: u32) -> Warning {
    if left > 60_000 {
        if left < 72_000 {
            Warning::Minute
        } else {
            Warning::Minutes(tenths(left))
        }
    } else {
        match left / 1_000 {
            29 => Warning::Seconds(30),
            s => Warning::Seconds(s),
        }
    }
}

/// The next warning's interval after one `left` ms before the end of a turn of `limit` ms
/// (0x557C9A to 0x557CF7): half the limit while more than half is left and the limit is above two
/// minutes, else to a minute left, else to 10 s left, then a second while 2 s or more are left;
/// 0: none.
#[must_use]
pub const fn next(left: u32, limit: u32) -> u32 {
    if left > limit / 2 && limit > 120_000 {
        limit / 2
    } else if left > 60_000 {
        left - 60_000
    } else if left > 10_000 {
        left - 10_000
    } else if left >= 2_000 {
        1_000
    } else {
        0
    }
}

/// `left` ÷ 60 000 as the executable prints it (GENRLTXT 630's `%0.1f` of an f32), in tenths:
/// the quotient's nearest f32, then its exact value rounded half away from zero to a tenth (the C
/// library's), in integers (no float in the crate). The quotient never lies halfway between two
/// f32s: 60 000 holds 2^5, the mantissa's shift 7 or more.
#[must_use]
pub fn tenths(left: u32) -> u32 {
    const MINUTE: u128 = 60_000;
    if left == 0 {
        return 0;
    }
    let n = u128::from(left);
    // The shift that brings the quotient's integer part to 24 bits (2^23 to 2^24): the f32's
    // mantissa, its value m / 2^s.
    let mut s = 0_u32;
    while (n << s) / MINUTE < 1 << 23 {
        s += 1;
    }
    let (m, rem) = ((n << s) / MINUTE, (n << s) % MINUTE);
    let m = if rem * 2 > MINUTE { m + 1 } else { m };
    // Ten times m / 2^s, half up (s ≥ 7: a quotient below 2^17).
    let half = 1_u128 << s.saturating_sub(1);
    u32::try_from((10 * m + half) >> s).unwrap_or(u32::MAX)
}

/// The points of a clock of `limit` ms its warnings fall just after, by the time left, from the
/// full clock down (E24 M8 T6b2, design-m8 §8.37, *provisional*: the turn timer's schedule from its
/// start, [`first`], then [`next`] from each warning, each warning just after its point, as
/// `turn_timer_poll` fires): a minute's 30, 10, 9, …, 2 s; three minutes' 135, 45, 10, 9, …, 2 s.
#[must_use]
pub fn points(limit: u32) -> Vec<u32> {
    let mut points = Vec::new();
    let mut point = limit - first(limit);
    loop {
        points.push(point);
        // `next` read just after the point: the time left a hair below it.
        point = if point > limit / 2 && limit > 120_000 {
            point - limit / 2
        } else if point > 60_000 {
            60_000
        } else if point > 10_000 {
            10_000
        } else if point > 2_000 {
            point - 1_000
        } else {
            return points;
        };
    }
}

/// What a battle's chess clock says in the chat ([`DuelWarnings`], each a [`Said`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuelSaid {
    /// A warning, the turn timer's text by the time left.
    Warning(Warning),
    /// The side's clock ran out: the server's computer plays the side on.
    Out,
}

impl From<DuelSaid> for Said {
    fn from(said: DuelSaid) -> Self {
        match said {
            DuelSaid::Warning(warning) => Self::Warning(warning),
            DuelSaid::Out => Self::Out,
        }
    }
}

/// The viewer's own side's chess clock's warnings in a battle against another player's side
/// (E24 M8 T6b2, design-m8 §8.37, *provisional*: the original has no battle clock, survey
/// `E16-timer-survey.md` §6; the server's, SRV-Q32: Fischer's, only the side to act's running, a
/// side at 0 the computer's for the rest of the battle): the turn timer's schedule with the
/// allowance's base as the limit ([`points`]), a warning each time the clock falls past a point
/// (an increment that lifts it above a point passed arms that point again), and one line once it
/// stopped at 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuelWarnings {
    points: Vec<u32>,
    /// The time left at the last reading (the base before the first).
    last: u32,
    /// The run-out told.
    out: bool,
}

impl DuelWarnings {
    /// The warnings of a clock whose allowance's base is `base` ms, full.
    #[must_use]
    pub fn new(base: u32) -> Self {
        Self {
            points: points(base),
            last: base,
            out: false,
        }
    }

    /// The side's clock read with `left` ms left, `running` or stopped: a warning when it fell
    /// past a point since the last reading (the text by the time left now; one however many it
    /// fell past), the run-out once it stopped at 0 (the server's word: a running clock's 0 is the
    /// reader's estimate), nothing after it.
    pub fn poll(&mut self, left: u32, running: bool) -> Option<DuelSaid> {
        if self.out {
            return None;
        }
        if left == 0 && !running {
            self.out = true;
            return Some(DuelSaid::Out);
        }
        let last = core::mem::replace(&mut self.last, left);
        let passed = self.points.iter().any(|&p| last >= p && left < p);
        (passed && left > 0).then(|| DuelSaid::Warning(warning(left)))
    }
}

/// The warning's chat line (0x5539F9 to 0x553A35): GENRLTXT 54 and the warning's text joined with
/// nothing between ("%s%s"), the numbers as shown.
#[must_use]
pub fn text(texts: &Catalogue, warning: Warning) -> String {
    let said = match warning {
        Warning::Seconds(s) => texts.text("map.clock.seconds", &Args::new().count(i64::from(s))),
        Warning::Minute => texts.text("map.clock.minute", &Args::new()),
        Warning::Minutes(t) => texts.text(
            "map.clock.minutes",
            &Args::new().text("minutes", &format!("{}.{}", t / 10, t % 10)),
        ),
    };
    system(texts, &said)
}

/// A system line (`chat_message` 0x553AA0, `chat_system_message` 0x553960): GENRLTXT 54 and the
/// text joined with nothing between.
fn system(texts: &Catalogue, said: &str) -> String {
    texts.text("map.clock.system", &Args::new()) + said
}

/// The expiry's box's text (GENRLTXT 202, the adventure manager's 0x4087F3).
#[must_use]
pub fn expired(texts: &Catalogue) -> String {
    texts.text("map.clock.expired", &Args::new())
}

/// What a line of the screen chat says (E24 M8 T5b2c4b, design-m8 §8.30): a turn timer's warning,
/// another human's turn, a ping sent and its answer (system lines, +0x84 set), or a player's line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// A turn timer's warning (`chat_system_message`), a level-up's or a battle side's clock's.
    Warning(Warning),
    /// The viewer's side's clock in a battle ran out (E24 M8 T6b2, [`DuelSaid::Out`]): the client's
    /// own text after GENRLTXT 54 (the original has no battle clock: its expiry's GENRLTXT 202
    /// moves on to the next turn).
    Out,
    /// Another human's turn begun (`network_message`'s 1016: GENRLTXT 352 with the colour's
    /// player's name, `chat_message`).
    Turn(u8),
    /// The line `ping` sent (`chat_send` 0x5547C0: GENRLTXT 75 to everyone, 74 with the colour's
    /// player's name by F1 to F8; `chat_message`).
    Pinging(Option<u8>),
    /// The server's round trip in ms (MCL-Q106 (b): GENRLTXT 67, a system line where the original
    /// shows each machine's answer as a player's line, `network_system_message` 0x552DB0).
    Ping(u32),
    /// The seat's connection lost or back (E24 M8 T8a), another player who left (T8b)
    /// ([`link_text`]).
    Link(Linked),
    /// A player's line (`chat_add_line` 0x553840 by `chat_send` and `chat_received`).
    Player(Line),
}

impl Said {
    /// Whether it is a system line (+0x84: no 10 s more, `chat_expire` 0x553EA4).
    #[must_use]
    pub const fn system(&self) -> bool {
        !matches!(self, Self::Player(_))
    }

    /// Its sound: `chat.wav` for a player's line (`chat_add_line` 0x553840), `playexit.wav` for a
    /// player's leaving (`chat_message_leave` 0x553B60), `timeover.wav` for a clock's line
    /// (`chat_system_message` 0x553960), `sysmsg.wav` for any other (`chat_message` 0x553AA0).
    #[must_use]
    pub const fn voice(&self) -> Voice {
        match self {
            Self::Warning(_) | Self::Out => Voice::Clock,
            Self::Link(Linked::Left(_)) => Voice::Exit,
            Self::Player(_) => Voice::Player,
            Self::Turn(_) | Self::Pinging(_) | Self::Ping(_) | Self::Link(_) => Voice::System,
        }
    }
}

/// Which of the chat's sounds a line plays ([`Said::voice`]); its file [`ClockArt::file`]'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Voice {
    /// `chat.wav`.
    Player,
    /// `sysmsg.wav`.
    System,
    /// `playexit.wav`.
    Exit,
    /// `timeover.wav`.
    Clock,
}

impl Voice {
    /// Every one, in the order their samples' lengths are given in ([`ClockArt::file`]).
    pub const ALL: [Self; 4] = [Self::Player, Self::System, Self::Exit, Self::Clock];
}

impl ClockArt {
    /// The file of `voice`.
    #[must_use]
    pub fn file(&self, voice: Voice) -> &str {
        match voice {
            Voice::Player => &self.chat,
            Voice::System => &self.system,
            Voice::Exit => &self.exit,
            Voice::Clock => &self.sound,
        }
    }
}

/// A player's line (E24 M8 T5b2c4b, design-m8 §8.30): "%s: %s" (0x682AB4) of its sender's name and
/// the text; on its sender's screen a whisper's "%s: (%s:%s) %s" (0x682B44: GENRLTXT 475 and the
/// addressee's name, `???` for a player not human); a whisper received its text after "(%s) "
/// (0x682B3C: GENRLTXT 474), which the original sends inside the text (the wire's `whisper`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The sender's colour.
    pub from: u8,
    /// On the sender's screen, the colour it whispered to and whether that player is human.
    pub to: Option<(u8, bool)>,
    /// Received as a whisper.
    pub whisper: bool,
    /// The text.
    pub text: String,
}

/// The string catalogue's keys a chat line shows besides the clock's (`clients/text/keys.toml`).
pub const CHAT_KEYS: [&str; 13] = [
    "map.chat.line",
    "map.chat.to",
    "map.chat.whisper-to",
    "map.chat.whispered",
    "map.chat.whisper",
    "map.chat.unknown",
    "map.chat.turn",
    "map.chat.left",
    "map.chat.host",
    "map.chat.pinging",
    "map.chat.pinging-one",
    "map.chat.ping",
    "map.chat.ping-word",
];

/// The line `said` as the screen chat shows it, each colour named by `name` (MCL-Q107 (c): the
/// colour's own name, the network scenario screen's later).
#[must_use]
pub fn said_text(texts: &Catalogue, said: &Said, name: &dyn Fn(u8) -> String) -> String {
    match said {
        Said::Warning(w) => text(texts, *w),
        Said::Out => system(texts, &texts.text("map.clock.battle-expired", &Args::new())),
        Said::Turn(c) => system(
            texts,
            &texts.text("map.chat.turn", &Args::new().text("name", &name(*c))),
        ),
        Said::Pinging(None) => system(texts, &texts.text("map.chat.pinging", &Args::new())),
        Said::Pinging(Some(c)) => system(
            texts,
            &texts.text("map.chat.pinging-one", &Args::new().text("name", &name(*c))),
        ),
        Said::Ping(ms) => system(
            texts,
            &texts.text("map.chat.ping", &Args::new().number("ms", i64::from(*ms))),
        ),
        Said::Link(linked) => link_text(texts, *linked, name),
        Said::Player(line) => {
            let mark = texts.text("map.clock.system", &Args::new());
            unmarked(&mark, &player_text(texts, line, name))
        }
    }
}

/// A player's line (`chat_send` 0x5547C0, `chat_received`): his name and his words, a whisper's
/// marks around them.
fn player_text(texts: &Catalogue, line: &Line, name: &dyn Fn(u8) -> String) -> String {
    let from = name(line.from);
    match line.to {
        Some((to, human)) => {
            let to = if human {
                name(to)
            } else {
                texts.text("map.chat.unknown", &Args::new())
            };
            let word = texts.text("map.chat.whisper-to", &Args::new());
            let args = Args::new()
                .text("name", &from)
                .text("word", &word)
                .text("to", &to)
                .text("text", &line.text);
            texts.text("map.chat.to", &args)
        }
        None => {
            let said = if line.whisper {
                let word = texts.text("map.chat.whisper", &Args::new());
                let args = Args::new().text("word", &word).text("text", &line.text);
                texts.text("map.chat.whispered", &args)
            } else {
                line.text.clone()
            };
            let args = Args::new().text("name", &from).text("text", &said);
            texts.text("map.chat.line", &args)
        }
    }
}

/// A player's `line` without the system's `mark` (GENRLTXT 54) anywhere in it, its letters alone left
/// there, so that nothing he typed, nor his name, reads as a line of the system's wherever the chat
/// breaks it (E24 M8, design-m8 §8.70, the client's own: a save's announcement is the server's word).
fn unmarked(mark: &str, line: &str) -> String {
    let (low, sought) = (line.to_ascii_lowercase(), mark.to_ascii_lowercase());
    let letters: String = mark.chars().filter(|c| c.is_alphanumeric()).collect();
    let mut shown = String::new();
    let mut from = 0;
    for (at, found) in low.match_indices(&sought).filter(|(_, m)| !m.is_empty()) {
        shown.push_str(&line[from..at]);
        shown.push_str(&letters);
        from = at + found.len();
    }
    shown.push_str(&line[from..]);
    shown
}

/// A line of the screen chat: what it says (a system line or a player's, +0x84) and the
/// millisecond of its first view draw (+0x80, 0 in memory until then: none), which may lie before
/// the loop's 0 (play: a line carried over from the view before, MCL-Q70).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatLine {
    /// What it says.
    pub said: Said,
    /// Its first draw.
    pub drawn: Option<i64>,
}

/// The screen chat (`screen_chat` 0x69D7B0, E24 M5 T5 part five): its lines oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chat {
    lines: VecDeque<ChatLine>,
}

impl Chat {
    /// The chat with `lines`, oldest first.
    #[must_use]
    pub fn of(lines: &[ChatLine]) -> Self {
        Self {
            lines: lines.iter().cloned().collect(),
        }
    }

    /// Its lines, oldest first.
    #[must_use]
    pub fn lines(&self) -> Vec<ChatLine> {
        self.lines.iter().cloned().collect()
    }

    /// What its lines say, oldest first.
    #[must_use]
    pub fn shown(&self) -> Vec<Said> {
        self.lines.iter().map(|l| l.said.clone()).collect()
    }

    /// A line added (`chat_add_line` 0x553840), not drawn yet; past the ring's `entries` the
    /// oldest dropped.
    pub fn add(&mut self, said: Said, entries: usize) {
        self.lines.push_back(ChatLine { said, drawn: None });
        while self.lines.len() > entries {
            self.lines.pop_front();
        }
    }

    /// A view's draw at `t` (`chat_draw` 0x553D00 from `view_draw_chat` 0x40F833): each line not
    /// drawn yet stamped now, then the oldest removed once first drawn more than `life` ms before
    /// (one a draw), and then each line but the newest first drawn more than `life` ms before
    /// given `more` ms unless a system line (`chat_expire` 0x553DF0: so a player's lines drawn
    /// together leave `more` apart). Whether a line changed.
    pub fn draw(&mut self, t: i64, life: u32, more: u32) -> bool {
        let mut changed = false;
        for line in self.lines.iter_mut().filter(|l| l.drawn.is_none()) {
            line.drawn = Some(t);
            changed = true;
        }
        if self
            .lines
            .front()
            .and_then(|l| l.drawn)
            .is_some_and(|d| t.saturating_sub(d) > i64::from(life))
        {
            self.lines.pop_front();
            changed = true;
            let newest = self.lines.len().saturating_sub(1);
            for line in self.lines.iter_mut().take(newest) {
                if let Some(d) = line.drawn.as_mut()
                    && !line.said.system()
                    && t.saturating_sub(*d) > i64::from(life)
                {
                    *d = d.saturating_add(i64::from(more));
                }
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests;
