//! The map's sound in the window (E24 M2 T5, *provisional*; design §3.11): the timeline's cues
//! played as the original's sound manager plays them, on `h3-sdl`'s audio (one stream a source,
//! SDL mixing them; `h3-view`'s battle sound the model, E17 design §8.2).
//!
//! - **The device and the music are the host's sound** (E24 M4 T5b1, *provisional*:
//!   `h3_battle_client::audio::HostSound`, E17 design §13.6), lent to a battle the window hosts
//!   and handed back once it closed ([`Player::lend`], [`Player::take_back`]; after a plain cut
//!   with its loops and the map's track again, [`Player::take_back_cut`], E24 M5 T6a): one music
//!   for the map and its battles, as the original's one sound manager. The music on one stream as the
//!   original's music thread plays it (M2 T6a2: `h3_ui::music`, the model of `play_music`
//!   0x59ACB0, `music_thread` 0x59A840 and `music_stop_fade` 0x59B080): a request dropped for the
//!   name pending or playing, the old track faded out (its place kept where the fade began) after
//!   any fade-in under way, then the last asked for faded in where its name last faded out. The
//!   model runs on the frames the device has played, so the fades follow the device's time
//!   (paused with it), as the original's thread follows real time; it queues a second ahead, and a
//!   request it takes takes that back. A track is decoded on a thread of its own when first asked
//!   for (the map's first before the window opens) and added to the host's sound once decoded; the
//!   music waits for it (the original opens its file at once). Every track is 44.1 kHz stereo (the
//!   nine terrain tracks are); one of another format is kept as missing, noted.
//! - **The step sound** on one stream (category 0's one sample), looping, at 127.
//! - **The ambient loops**, a stream per slot (4; the original's category 3 takes 8 handles, its
//!   slots at most 4 of them), looping, each at its cue's volume (32, 28, 20 or 10 by distance).
//! - **A sound played once** (E24 M3 T5b2: the day's status window's `newday.wav`) at its cue's
//!   volume (E24 M7 T9: a button's press 64, any other 127) on one of [`EFFECTS`] streams (E24 M5 T9b, design §5.42: category 3's eight sample handles, 6 to 13,
//!   `sample_channels` 0x684AB8): `play_sample` 0x59A210 takes the first whose sample is done,
//!   else the next in turn, cutting it; so a sound plays on under the next one. The starts of one
//!   sound in one millisecond play as one (the same waveform in phase: MCL-Q30, *provisional*).
//!   One can be ended before its end by its name (E24 M7 T9: `Cue::EffectEnd`, the Skeleton
//!   Transformer's conversions' at its dialog's end).
//! - **A hot seat's cover's sound** (E24 M5 T5: `NewWeek.wav`) on a stream of its own, ended at
//!   its wait's end (E24 M5 T9b: `Cue::CoverEnd`).
//!
//! - **The focus** (E24 M3 T6b3, design §4.15): lost, every effect playing is held where it is
//!   (its stream unbound) and the music fades out as the original's stub thread fades it;
//!   regained, the effects held play on and the music fades in where its fade began. A cue
//!   meanwhile plays, as the original starts a sample anew.
//!
//! The volumes are SDL gains of volume / 127, each through its setting (`sound_volume` 0x5996C0,
//! `h3_view::options::sound_volume`; E24 M8, design-m8 §8.53: before, both at their highest
//! whatever the player set), the music's fades scaling its samples: the host's settings at the
//! map's start, then as the system options' bars set them ([`Cue::Volumes`]) and as a battle's
//! combat options left them ([`Player::set_volumes`]). The music and the effects (the step and
//! ambient sounds) can be switched off, which holds their gains at 0.
//!
//! **A setting of 0** (E24 M8, the second look; design-m8 §8.53) as the original's: the music's
//! track fades out and nothing is asked for (`music_volume_tail` 0x59966A, `play_music` 0x59ACED);
//! raised again the track it silenced comes back where its fade began, one asked meanwhile not
//! (0x599524 to 0x5995AF), without one the map's (0x599624). No effect starts at 0 (`play_sample`
//! 0x59A24B); a loop playing goes on unheard and is heard again as the bar rises, unless a
//! selection ended it (`h3_map_view::sound::Sound::audible`).
//!
//! A sound that is missing or does not decode costs that sound, noted in the report. An adapter: it
//! reads files and drives the audio device.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

use h3_assets::wav::Pcm;
use h3_battle_client::audio::HostSound;
use h3_map_view::sound::{Cue, SLOTS, SoundRules};
use h3_render::Bugs;
use h3_sdl::Audio;
use h3_ui::music::FULL;
use h3_view::options::sound_volume;
use h3_view::sound::length_ms;

use crate::sounds::{self, Music};

/// The music stream's format: every track's (44.1 kHz stereo, as the nine terrain tracks; the host's
/// sound keeps a track of another format as missing).
const MUSIC_RATE: u32 = 44_100;
const MUSIC_CHANNELS: u16 = 2;
/// How far ahead a loop is queued, in ms.
const AHEAD_MS: u64 = 1_000;
/// The streams of the sounds played once (E24 M5 T9b): category 3's sample handles, 6 to 13
/// (`sample_channels` 0x684AB8).
pub const EFFECTS: usize = 8;

/// SDL's gain for a volume on Miles' scale (0 to 127). The adapter's only floating point: SDL
/// takes the gain as a float.
fn gain(volume: u8) -> f32 {
    f32::from(volume) / f32::from(FULL)
}

/// The highest volume setting (a sound at its own volume): the map's without a host's settings.
const LOUDEST: u8 = 9;

/// How loud the map plays: the settings (0 to 9), and whether each is heard at all (the window's
/// own keys).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Levels {
    music: u8,
    effects: u8,
    music_on: bool,
    effects_on: bool,
}

impl Levels {
    /// The music's volume (0 to 127).
    fn music(self) -> u8 {
        if self.music_on {
            sound_volume(FULL, self.music)
        } else {
            0
        }
    }

    /// An effect's of its own `volume` (0 to 127).
    fn effect(self, volume: u8) -> u8 {
        if self.effects_on {
            sound_volume(volume, self.effects)
        } else {
            0
        }
    }
}

/// The map's sounds, decoded: every WAV the rules name (when the map loads), the music tracks
/// (when first asked for, then kept by the host's sound).
#[derive(Debug)]
pub struct Library {
    install: PathBuf,
    /// The WAVs by stem, upper-cased.
    clips: BTreeMap<String, Pcm>,
    /// The tracks decoded and of the music's format, by name (the report's).
    decoded: Vec<String>,
    /// The tracks being decoded.
    decoding: BTreeMap<String, JoinHandle<Result<Music, String>>>,
}

impl Library {
    /// Decodes every WAV `rules` name from the installation's sound archives; one missing or
    /// undecodable is noted in `lines`.
    pub fn load(
        install: &Path,
        rules: &SoundRules,
        lines: &mut Vec<String>,
    ) -> Result<Self, String> {
        let bytes = sounds::read_archives(install)?;
        let archives = sounds::parse_archives(&bytes)?;
        let mut clips = BTreeMap::new();
        let mut missing = Vec::new();
        for name in rules.wavs() {
            let stem = sounds::stem(&name);
            if clips.contains_key(&stem) {
                continue;
            }
            match sounds::decode(&archives, &stem) {
                Some(Ok(pcm)) => {
                    clips.insert(stem, pcm);
                }
                Some(Err(e)) => lines.push(format!("sound: {stem}: {e}")),
                None => missing.push(stem),
            }
        }
        if !missing.is_empty() {
            lines.push(format!("sound: not found: {}", missing.join(", ")));
        }
        Ok(Self {
            install: install.to_path_buf(),
            clips,
            decoded: Vec::new(),
            decoding: BTreeMap::new(),
        })
    }

    /// A WAV by its name.
    fn clip(&self, name: &str) -> Option<&Pcm> {
        self.clips.get(&sounds::stem(name))
    }

    /// A WAV by its name, decoded (E24 M8 T6b2: the warning's, played on a hosted battle's
    /// sound with a line of its log); none not loaded.
    #[must_use]
    pub fn sample(&self, name: &str) -> Option<&Pcm> {
        self.clip(name)
    }

    /// How long a WAV plays, in ms (E24 M7 T9: a build's show waits for its sample's end); 0 for
    /// one not loaded, which never plays.
    #[must_use]
    pub fn lasts(&self, name: &str) -> u32 {
        self.clip(name)
            .map_or(0, |clip| length_ms(clip.frames() as u64, clip.rate))
    }

    /// A track's decoding started on a thread of its own, unless `host` has it or it is being
    /// decoded.
    #[expect(
        clippy::disallowed_methods,
        reason = "an adapter's thread: a track decodes while the window runs (clippy.toml forbids threads in logic)"
    )]
    pub fn request(&mut self, name: &str, host: &HostSound) {
        if host.has_track(name) || self.decoding.contains_key(name) {
            return;
        }
        let (install, track) = (self.install.clone(), name.to_owned());
        let handle = thread::spawn(move || sounds::mp3(&install, &track));
        self.decoding.insert(name.to_owned(), handle);
    }

    /// A decoding joined: the track added to `host`, as missing if it did not decode or is not of
    /// the music stream's format (noted).
    fn join(
        &mut self,
        name: String,
        handle: JoinHandle<Result<Music, String>>,
        host: &mut HostSound,
        lines: &mut Vec<String>,
    ) {
        let music = handle
            .join()
            .unwrap_or_else(|_| Err(format!("{name}: its decoding failed")))
            .and_then(|music| {
                if (music.0, music.1) == (MUSIC_RATE, MUSIC_CHANNELS) {
                    Ok(music)
                } else {
                    Err(format!(
                        "{name}: {} Hz, {} channels (the music's stream takes {MUSIC_RATE} Hz, \
                         {MUSIC_CHANNELS})",
                        music.0, music.1
                    ))
                }
            })
            .map_err(|e| lines.push(format!("music: {e}")))
            .ok();
        if music.is_some() {
            self.decoded.push(name.clone());
        }
        host.add_track(&name, music);
    }

    /// The decodings that have finished, added to `host` (none waited for).
    fn collect(&mut self, host: &mut HostSound, lines: &mut Vec<String>) {
        let done: Vec<String> = self
            .decoding
            .iter()
            .filter(|(_, h)| h.is_finished())
            .map(|(n, _)| n.clone())
            .collect();
        for name in done {
            if let Some(handle) = self.decoding.remove(&name) {
                self.join(name, handle, host, lines);
            }
        }
    }

    /// Every decoding still running waited for and added to `host` (E24 M5 T11c: before the
    /// host's sound is lent to a battle, which adds no track of the map's: a track still being
    /// decoded then, asked at the walk's last step, held the music's thread for the whole battle,
    /// its combat music never opened).
    fn settle(&mut self, host: &mut HostSound, lines: &mut Vec<String>) {
        for (name, handle) in core::mem::take(&mut self.decoding) {
            self.join(name, handle, host, lines);
        }
    }

    /// The tracks the cues ask for, decoded now and added to `player`'s sound (the map's first,
    /// before the window opens).
    pub fn prepare(&mut self, cues: &[(u32, Cue)], player: &mut Player, lines: &mut Vec<String>) {
        let Some(host) = player.host.as_mut() else {
            return;
        };
        for (_, cue) in cues {
            if let Cue::Music(name) = cue {
                self.request(name, host);
                if let Some(handle) = self.decoding.remove(name.as_str()) {
                    self.join(name.clone(), handle, host, lines);
                }
            }
        }
    }

    /// What was loaded, for the report.
    pub fn describe(&self) -> String {
        format!(
            "sound: {} clips decoded; music decoded: {}",
            self.clips.len(),
            if self.decoded.is_empty() {
                "none".to_owned()
            } else {
                self.decoded.join(", ")
            }
        )
    }
}

/// A stream playing one clip looping: its format and clip.
#[derive(Debug)]
struct Lane {
    stream: usize,
    format: (u32, u16),
    clip: Option<String>,
    volume: u8,
    /// Held where it is while the game lacks the focus.
    held: bool,
    /// The sound played once it played last (E24 M6 T9, M7 T9: what [`Cue::EffectEnd`] cuts).
    once: Option<String>,
}

/// The music at a setting of 0 ([`Player::set_volumes`]).
#[derive(Debug, Default)]
struct Quiet {
    /// The host's music fell silent for it.
    on: bool,
    /// The track it silenced, to come back with a setting above 0.
    track: Option<String>,
    /// The volume (0 to 127) its fade-out is heard at.
    ebb: u8,
}

/// The audio output of the map, on the host's sound (none while a battle has it).
#[derive(Debug)]
pub struct Player {
    host: Option<HostSound>,
    step: Lane,
    slots: Vec<Lane>,
    /// The sounds played once (E24 M3 T5b2; since E24 M5 T9b category 3's [`EFFECTS`] handles):
    /// their streams, never queued again; the next taken in turn when none is free; the last
    /// started, its millisecond and name (one sound's starts in a millisecond play as one).
    effects: Vec<Lane>,
    turn: usize,
    started: Option<(u32, String)>,
    /// A hot seat's cover's sound (E24 M5 T5: `NewWeek.wav`, a channel of its own beside the
    /// effects'), and the music faded at the cover until a track is asked again.
    cover: Lane,
    faded: bool,
    /// The comparisons' profile or the client's ([`music_follows_focus`]).
    bugs: Bugs,
    /// The map's track asked for last (its `Cue::Music`'s or `Cue::Again`'s name), and the ambient
    /// slots' loops and volumes as a battle's hand-over found them (the manager's slots, +0x228,
    /// stand through the battle: E24 M5 T1c, design §5.24): a plain cut's return plays both
    /// again ([`Player::take_back_cut`], E24 M5 T6a).
    track: Option<String>,
    kept: Vec<Option<(String, u8)>>,
    /// The volumes' settings, and whether the music and the effects are heard.
    levels: Levels,
    /// The music silenced by its setting of 0.
    quiet: Quiet,
    /// Whether the window has the focus ([`Player::focus`]).
    focused: bool,
    /// The cues played, for the report.
    pub played: usize,
}

impl Player {
    /// Opens the host's sound (the default playback device and the music's stream, its requests
    /// filtered as `bugs` says) and the map's streams on its device: the step sound's and the
    /// ambient slots'.
    pub fn open(bugs: Bugs) -> Result<Self, String> {
        Self::over(HostSound::open(bugs)?, bugs).map_err(|back| back.0)
    }

    /// The map's streams added on a host's sound lent to the map (E24 M5 T2b: the shell's, for
    /// play): the step sound's and the ambient slots', after the host's own; [`Player::release`]
    /// removes them again. `bugs`: the comparisons' profile or the client's (a cover's fade
    /// through a focus's change, [`music_follows_focus`]).
    ///
    /// # Errors
    /// SDL's when a stream cannot be added: the streams added so far removed, the host's sound
    /// handed back with it.
    pub fn over(mut host: HostSound, bugs: Bugs) -> Result<Self, Box<(String, HostSound)>> {
        // The step's, the slots' and the first sound played once's, in that order (as `open` added
        // them before E24 M5 T2b), then the cover's (E24 M5 T5), then the other sounds played once
        // (E24 M5 T9b).
        let count = SLOTS + 2 + EFFECTS;
        let mut lanes: Vec<Lane> = Vec::with_capacity(count);
        for _ in 0..count {
            match host.audio().add_stream(22_050, 1) {
                Ok(stream) => lanes.push(Lane {
                    stream,
                    format: (22_050, 1),
                    clip: None,
                    once: None,
                    volume: FULL,
                    held: false,
                }),
                Err(e) => {
                    for lane in &lanes {
                        host.audio().remove_stream(lane.stream);
                    }
                    return Err(Box::new((e, host)));
                }
            }
        }
        let mut effects = lanes.split_off(SLOTS + 2);
        let cover = lanes.pop();
        let first = lanes.pop();
        let slots = lanes.split_off(1);
        let (Some(step), Some(first), Some(cover)) = (lanes.pop(), first, cover) else {
            return Err(Box::new(("no streams added".to_owned(), host)));
        };
        effects.insert(0, first);
        Ok(Self {
            host: Some(host),
            step,
            slots,
            effects,
            turn: 0,
            started: None,
            cover,
            faded: false,
            bugs,
            track: None,
            kept: Vec::new(),
            levels: Levels {
                music: LOUDEST,
                effects: LOUDEST,
                music_on: true,
                effects_on: true,
            },
            quiet: Quiet::default(),
            focused: true,
            played: 0,
        })
    }

    /// Plays a cue given at the view's millisecond `t` (its decoding of a track started at once);
    /// nothing while a battle has the sound.
    pub fn cue(&mut self, library: &mut Library, t: u32, cue: &Cue, lines: &mut Vec<String>) {
        let Some(host) = self.host.as_mut() else {
            return;
        };
        self.played += 1;
        let (levels, focused) = (self.levels, self.focused);
        // At a setting of 0 nothing starts; what the map asked last is known all the same.
        let silent = match cue {
            Cue::Music(name) | Cue::Again(name) if levels.music == 0 => {
                if core::mem::take(&mut self.faded) {
                    host.focus(focused);
                }
                self.track = Some(name.clone());
                true
            }
            Cue::Step(_) | Cue::Effect { .. } | Cue::Cover(_) => levels.effects == 0,
            _ => false,
        };
        if silent {
            return;
        }
        match cue {
            // The terrain's track after a battle (E24 M5 T6a, design §5.33, MCL-Q47) as any
            // request: the result's tune fading out for it, a repeat of the track playing or
            // pending dropped.
            Cue::Music(name) => {
                ask(host, (&mut self.faded, focused), library, name, lines);
                self.track = Some(name.clone());
            }
            // The walk's or the key's end's repeat of the map's track (0x408153, 0x40908D)
            // through the original's filter whatever the profile's (E24 M7 T8c, design-m7
            // §7.64, the user's check in the original): dropped while the track the thread
            // opened last is it, fading out included (0x59AD43 to 0x59ADA6). So a town screen
            // a walk opened and closed before the map's track faded out leaves the town's
            // track playing; MCL-Q12's fix stays a step's terrain change's (`Cue::Music`).
            Cue::Again(name) => {
                if repeated(host.playing(), name, self.faded) {
                    ask(host, (&mut self.faded, focused), library, name, lines);
                }
                self.track = Some(name.clone());
            }
            // A hot seat's cover (E24 M5 T5, *provisional*): the music faded out as a lost focus
            // fades it (its place kept), and the cover's sound on its own channel.
            Cue::Fade => {
                if !self.faded {
                    host.focus(false);
                    self.faded = true;
                }
            }
            Cue::Cover(name) => {
                play(host.audio(), &mut self.cover, library, name, FULL, levels);
                self.cover.clip = None;
            }
            // `wait_for_sample` 0x59A4C0's end (E24 M5 T9b): what is left of it cut.
            Cue::CoverEnd => stop(host.audio(), &mut self.cover),
            // The same end after a cast's wait (E24 M6 T9), and a dialog's sound cut (E24 M7 T9: the
            // Skeleton Transformer's): on every stream it plays, held or not.
            Cue::EffectEnd(name) => {
                let of = |lane: &&mut Lane| lane.once.as_ref() == Some(name);
                for lane in self.effects.iter_mut().filter(of) {
                    stop(host.audio(), lane);
                }
            }
            Cue::Step(name) => play(host.audio(), &mut self.step, library, name, FULL, levels),
            Cue::StepStop => stop(host.audio(), &mut self.step),
            Cue::Loop { slot, name, volume } => {
                if let Some(lane) = self.slots.get_mut(*slot) {
                    play(host.audio(), lane, library, name, *volume, levels);
                }
            }
            Cue::LoopStop { slot } => {
                if let Some(lane) = self.slots.get_mut(*slot) {
                    stop(host.audio(), lane);
                }
            }
            Cue::LoopVolume { slot, volume } => {
                if let Some(lane) = self.slots.get_mut(*slot) {
                    lane.volume = *volume;
                    (host.audio()).set_gain(lane.stream, gain(levels.effect(*volume)));
                }
            }
            Cue::Effect { name, volume } => {
                // One sound's starts in one millisecond (the date's window built twice or three
                // times, MCL-Q30): one, at its level (*provisional*: the original's in phase).
                if self
                    .started
                    .as_ref()
                    .is_some_and(|(at, n)| *at == t && n == name)
                {
                    return;
                }
                self.started = Some((t, name.clone()));
                let out = host.audio();
                let free = self
                    .effects
                    .iter()
                    .position(|lane| !lane.held && out.queued(lane.stream) == 0);
                let k = free.unwrap_or_else(|| in_turn(&mut self.turn, self.effects.len()));
                if let Some(lane) = self.effects.get_mut(k) {
                    play(out, lane, library, name, *volume, levels);
                    // Once: `service` queues only the loops again.
                    lane.clip = None;
                    lane.once = Some(name.clone());
                }
            }
            Cue::Volumes { music, effects } => {
                self.set_volumes(library, (*music, *effects), lines);
            }
        }
    }

    /// The settings `music` and `effects` (0 to 9) from now on (E24 M8, design-m8 §8.53): each bar
    /// its own; every effect playing at its volume through its setting at once, the music from the
    /// next service. At 0 the music fades out, above 0 again it comes back (the module's text).
    pub fn set_volumes(
        &mut self,
        library: &mut Library,
        (music, effects): (u8, u8),
        lines: &mut Vec<String>,
    ) {
        let before = self.levels.music();
        self.levels = Levels {
            music,
            effects,
            ..self.levels
        };
        self.regain();
        let Some(host) = self.host.as_mut() else {
            return;
        };
        if music == 0 {
            if !self.quiet.on {
                host.fall_silent();
                let track = self.quiet.track.take().or_else(|| self.track.clone());
                (self.quiet.on, self.quiet.track, self.quiet.ebb) = (true, track, before);
            }
            return;
        }
        let quiet = core::mem::take(&mut self.quiet);
        let track = quiet.track.or_else(|| self.track.clone());
        if let Some(name) = track.filter(|_| quiet.on) {
            ask(host, (&mut self.faded, self.focused), library, &name, lines);
        }
    }

    /// The music heard or not from the next service (the window's own key).
    pub fn toggle_music(&mut self) {
        self.levels.music_on = !self.levels.music_on;
    }

    /// The effects heard or not (the window's own key).
    pub fn toggle_effects(&mut self) {
        self.levels.effects_on = !self.levels.effects_on;
        self.regain();
    }

    /// Whether an effect is heard now: the window's own key, and its setting above 0.
    #[must_use]
    pub fn effects_heard(&self) -> bool {
        self.levels.effect(FULL) > 0
    }

    /// Every effect's stream at its volume as the levels stand; nothing while a battle has the
    /// sound (set again as it comes back).
    fn regain(&mut self) {
        let levels = self.levels;
        let Some(host) = self.host.as_mut() else {
            return;
        };
        for lane in [&self.step, &self.cover]
            .into_iter()
            .chain(&self.slots)
            .chain(&self.effects)
        {
            (host.audio()).set_gain(lane.stream, gain(levels.effect(lane.volume)));
        }
    }

    /// The map's streams silenced (the step's, the slots' and the sound played once).
    fn stop_effects(&mut self) {
        if let Some(host) = self.host.as_mut() {
            let out = host.audio();
            for lane in [&mut self.step, &mut self.cover]
                .into_iter()
                .chain(&mut self.slots)
                .chain(&mut self.effects)
            {
                stop(out, lane);
            }
        }
    }

    /// Every sound stopped, the music's model afresh (the window's restart).
    pub fn reset(&mut self) {
        if let Some(host) = self.host.as_mut() {
            host.reset();
        }
        self.stop_effects();
        self.track = None;
        self.kept.clear();
    }

    /// The game's focus lost or regained (`window_procedure` 0x4F7C00, WM_ACTIVATEAPP; design
    /// §4.15). Lost (`sound_focus_lost` 0x599C40): each effect playing held where it is (its
    /// sample stopped, AIL_stop_sample, whether it played kept at 0x6A3258) and the music faded
    /// out by the model (`music_thread`'s stub 0x59A830); regained: the effects held play on
    /// (0x599B90: AIL_resume_sample on each that played and stands stopped) and the music asked
    /// for again (`music_resume` 0x59AC00).
    pub fn focus(&mut self, library: &mut Library, on: bool, lines: &mut Vec<String>) {
        self.focused = on;
        let Some(host) = self.host.as_mut() else {
            return;
        };
        library.collect(host, lines);
        if music_follows_focus(on, self.faded, self.bugs) {
            host.focus(on);
        }
        let out = host.audio();
        for lane in [&mut self.step, &mut self.cover]
            .into_iter()
            .chain(&mut self.slots)
            .chain(&mut self.effects)
        {
            let hold = !on && out.queued(lane.stream) > 0;
            if hold != lane.held {
                out.hold(lane.stream, hold);
                lane.held = hold;
            }
        }
    }

    /// Holds or resumes every sound (the fades hold with it: they follow the frames heard).
    pub fn pause(&mut self, on: bool) {
        if let Some(host) = self.host.as_mut() {
            host.audio().pause(on);
        }
    }

    /// Keeps the loops and the music queued ahead (the music's runs as the model plays them).
    pub fn service(&mut self, library: &mut Library, lines: &mut Vec<String>) {
        let Some(host) = self.host.as_mut() else {
            return;
        };
        for lane in std::iter::once(&self.step).chain(&self.slots) {
            let Some(clip) = lane.clip.as_deref().and_then(|n| library.clip(n)) else {
                continue;
            };
            let out = host.audio();
            if out.queued(lane.stream) < ahead(clip.rate, clip.channels) {
                let _ = out.put(lane.stream, &clip.samples, false);
            }
        }
        library.collect(host, lines);
        // The track a setting of 0 silenced, until its fade-out ended.
        let ebbs = self.quiet.on && host.playing().is_some();
        host.service(
            self.levels
                .music()
                .max(if ebbs { self.quiet.ebb } else { 0 }),
        );
    }

    /// The host's sound lent to a battle (E24 M4 T5b1, design §5.19: the adventure manager's
    /// exit stops the effects, `adventure_manager_exit` 0x4077E0, and lets the map's track play
    /// on into the battle); none if it is lent already. The ambient slots' loops kept as they
    /// stand (E24 M5 T6a: the manager's slots, +0x228, design §5.24), for a plain cut's return.
    /// Since E24 M5 T11c every track `library` still decodes is waited for and added first
    /// (`Library::settle`): the battle can add none of the map's. After a hot seat's cover the
    /// music stays faded and is no lost focus's any more (E24 M8, the second look, design-m8
    /// §8.53): the battle's start sound over silence, then its combat track heard, which a music
    /// without the focus only held.
    pub fn lend(&mut self, library: &mut Library, lines: &mut Vec<String>) -> Option<HostSound> {
        if let Some(host) = self.host.as_mut() {
            library.settle(host, lines);
        }
        if self.host.is_some() {
            self.kept = self
                .slots
                .iter()
                .map(|lane| lane.clip.clone().map(|clip| (clip, lane.volume)))
                .collect();
        }
        self.stop_effects();
        let mut host = self.host.take()?;
        if core::mem::take(&mut self.faded) {
            host.fall_silent();
            host.focus(self.focused);
        }
        Some(host)
    }

    /// The tracks a battle the map hands over later will ask for (`names`: its combat music and
    /// its end's tunes, `h3_battle_client::window::battle_tracks`), decoded ahead on threads of
    /// their own and kept by the host's sound (E24 M5 T11c, *provisional*: the hand-over's freeze
    /// of the third hand test, the battle decoding them after the switch's fade in; the
    /// original's `battle_start` loads in the black between its fades). Those the host has
    /// already are left; nothing while a battle has the sound.
    pub fn ahead(&mut self, library: &mut Library, names: &[String]) {
        if let Some(host) = self.host.as_ref() {
            for name in names {
                library.request(name, host);
            }
        }
    }

    /// The host's sound handed back by the battle (its own streams removed, the map's streams
    /// still its first). Nothing is asked for here: after a switch's battle the map's return
    /// does it (E24 M5 T6a, design §5.33, MCL-Q47: the lift's loops at the fade in's end, the
    /// terrain's music at the walk's end after the visit's rest, `Cue::Again`; until then the
    /// result's tune plays).
    /// (A battle asks for its music at a setting of 0 too, unheard: CLT-Q73. The settings, which the
    /// window gives next, silence it again.)
    pub fn take_back(&mut self, host: HostSound) {
        self.host = Some(host);
        self.quiet.on = false;
        self.regain();
    }

    /// The host's sound handed back by a battle the map handed over by a plain cut (E24 M5 T6a,
    /// design §5.24's "not built", §5.33, *provisional*: a record's walk's or answer's battle the
    /// record player cuts to, play's with no find of it), as [`Player::take_back`], then what the
    /// original's switch and walk's end do after it, which a cut's map (the record's as it
    /// stood, the battle taking none of its time) does not: the ambient loops the hand-over
    /// stopped started again from their starts at their volumes (`hero_select`'s restart,
    /// 0x4180FF: each slot stopped, then the scan, which finds them again around the same
    /// middle) and the map's track asked for again as `Cue::Again` asks it (0x408141; MCL-Q47),
    /// at once (*provisional*: the cut's visit's rest, a box after its battle, not waited for).
    /// The cues it played (for the cues' log).
    pub fn take_back_cut(
        &mut self,
        host: HostSound,
        library: &mut Library,
        lines: &mut Vec<String>,
    ) -> Vec<Cue> {
        self.take_back(host);
        let kept = core::mem::take(&mut self.kept).into_iter().enumerate();
        let mut cues: Vec<Cue> = kept
            .filter_map(|(slot, kept)| kept.map(|(name, volume)| Cue::Loop { slot, name, volume }))
            .collect();
        cues.extend(self.track.clone().map(Cue::Again));
        for cue in &cues {
            self.cue(library, 0, cue, lines);
        }
        cues
    }

    /// The host's sound handed back to whom lent it (E24 M5 T2b, as a battle hands it back to the
    /// map, `h3_battle_client::audio::Player::close`): every effect stopped, the map's streams
    /// removed, the device running; the music the host's again (the map's track plays on until
    /// it asks for its own). None while a battle has it.
    pub fn release(mut self) -> Option<HostSound> {
        self.stop_effects();
        let mut host = self.host.take()?;
        let out = host.audio();
        for lane in [&self.step, &self.cover]
            .into_iter()
            .chain(&self.slots)
            .chain(&self.effects)
        {
            out.remove_stream(lane.stream);
        }
        out.pause(false);
        Some(host)
    }

    /// The track the music opened last as heard (fading out too), none while a battle has the
    /// sound (the cues' log, E24 M5 T6a).
    #[must_use]
    pub fn playing(&self) -> Option<&str> {
        self.host.as_ref().and_then(HostSound::playing)
    }

    /// The device, for the report.
    pub fn describe(&self) -> String {
        self.host
            .as_ref()
            .map_or_else(|| "sound lent to a battle".to_owned(), HostSound::describe)
    }
}

/// `play_music` of the map's track `name` on `host` (`Cue::Music`, `Cue::Again`): decoded first
/// if it is not yet; after a hot seat's cover (`faded`) the music comes back first
/// (`music_resume`, as a regained focus asks it), then the track asked (E24 M5 T5,
/// *provisional*): where the window is `focused` (E24 M8, design-m8 §8.53), else at its regain.
fn ask(
    host: &mut HostSound,
    (faded, focused): (&mut bool, bool),
    library: &mut Library,
    name: &str,
    lines: &mut Vec<String>,
) {
    if core::mem::take(faded) {
        host.focus(focused);
    }
    library.request(name, host);
    library.collect(host, lines);
    // A track comes back where its last fade began, `Cue::Again`'s too, as the original's
    // (MCL-Q78, E24 design §5.33).
    host.request(name, false);
}

/// Whether the walk's or the key's end's repeat of the map's track `name` (`Cue::Again`) is asked
/// of the music (E24 M7 T8c, design-m7 §7.64): through the original's filter whatever the
/// profile's (`play_music` 0x59AD43 to 0x59ADA6), so not while the track the thread opened last,
/// `playing`, is it, fading out included; after a hot seat's cover (`faded`) always, the music
/// resumed first as [`ask`] does.
fn repeated(playing: Option<&str>, name: &str, faded: bool) -> bool {
    faded || playing != Some(name)
}

/// A lane's clip started from its beginning, looping, at `volume` through the effects' setting (0
/// while they are off).
fn play(
    out: &mut Audio,
    lane: &mut Lane,
    library: &Library,
    name: &str,
    volume: u8,
    levels: Levels,
) {
    stop(out, lane);
    lane.volume = volume;
    let Some(clip) = library.clip(name) else {
        return;
    };
    if lane.format != (clip.rate, clip.channels) {
        out.set_format(lane.stream, clip.rate, clip.channels);
        lane.format = (clip.rate, clip.channels);
    }
    out.set_gain(lane.stream, gain(levels.effect(volume)));
    if out.put(lane.stream, &clip.samples, false).is_ok() {
        lane.clip = Some(name.to_owned());
    }
}

/// The sound played once's stream taken in turn when none is free (`play_sample` 0x59A210 at
/// 0x59A2DD, E24 M5 T9b): the one `turn` names, the next named after it; past the last but one
/// the first is taken and named next again, as the original steps the table's third field (so
/// the last is never taken in turn and the first twice running: harmless, built so).
fn in_turn(turn: &mut usize, count: usize) -> usize {
    let mut k = *turn;
    *turn += 1;
    if *turn >= count {
        k = 0;
        *turn = 0;
    }
    k
}

/// A lane silenced (one held plays on: empty).
fn stop(out: &mut Audio, lane: &mut Lane) {
    out.clear(lane.stream);
    lane.clip = None;
    lane.once = None;
    if lane.held {
        out.hold(lane.stream, false);
        lane.held = false;
    }
}

/// Whether the focus's change `on` reaches the music (E24 M5 T10a, design §5.48): always in the
/// original's profile; in the client's not a regain while a hot seat's cover holds the music
/// faded (`faded`), which then comes back at the turn's start, when its track is asked. The
/// original's cover (`music_fade_out` 0x59B010) waits for the music's thread (its lock +0xA8) to
/// open the track the start asked before it (`adventure_view_enter` 0x4075BB), so a regain
/// (`music_resume` 0x59AC00) asks that track again under the cover; play's fade comes at once,
/// so a regain during the fade-out before it brought back the track fading (the shell's
/// `MAINMENU` under the game's first cover, a focus's loss and regain at play's start on the
/// user's Windows). A slip of the sound, fixed as the drawing's are (MCL-Q90's answer): the
/// cover silent until its start, the original's for the comparisons only.
const fn music_follows_focus(on: bool, faded: bool, bugs: Bugs) -> bool {
    !(on && faded && matches!(bugs, Bugs::Fixed))
}

/// [`AHEAD_MS`] of samples at `rate` × `channels`.
fn ahead(rate: u32, channels: u16) -> usize {
    let samples = u64::from(rate) * u64::from(channels) * AHEAD_MS / 1000;
    usize::try_from(samples).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use h3_ui::music::{Music, Track};

    #[test]
    fn the_volumes_are_gains_and_a_second_is_queued_ahead() {
        assert_eq!(ahead(22_050, 1), 22_050);
        assert_eq!(ahead(MUSIC_RATE, MUSIC_CHANNELS), 88_200);
        assert!((gain(FULL) - 1.0).abs() < f32::EPSILON);
        assert!(gain(0).abs() < f32::EPSILON);
    }

    #[test]
    fn the_volumes_follow_the_settings() {
        // E24 M8 (design-m8 §8.53; the second hand test: 0 and 0 set, the map as loud as before).
        let levels = |music, effects| Levels {
            music,
            effects,
            music_on: true,
            effects_on: true,
        };
        assert_eq!((levels(9, 9).music(), levels(9, 9).effect(32)), (127, 32));
        assert_eq!((levels(5, 5).music(), levels(5, 5).effect(127)), (76, 76));
        // A press at half (E24 M7 T9): 64 of 127, through the setting as every effect.
        let press = h3_ui::press::VOLUME;
        assert_eq!(
            (levels(9, 9).effect(press), levels(9, 5).effect(press)),
            (64, 38)
        );
        // Each its own: the music off with the effects at their highest, and the other way.
        assert_eq!((levels(0, 9).music(), levels(0, 9).effect(127)), (0, 127));
        assert_eq!((levels(9, 0).music(), levels(9, 0).effect(127)), (127, 0));
        let off = Levels {
            music_on: false,
            effects_on: false,
            ..levels(9, 9)
        };
        assert_eq!((off.music(), off.effect(127)), (0, 0));
    }

    /// The tests' sound devices one at a time.
    static DEVICE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// The map's sound on SDL's dummy device (the devices' lock held for the test) with a loop, a
    /// step's sound and the tracks Grass and Snow; none, noted, where SDL has none.
    fn silent() -> Option<(std::sync::MutexGuard<'static, ()>, Library, Player)> {
        let lock = DEVICE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut host = match HostSound::dummy(Bugs::Fixed) {
            Ok(host) => host,
            Err(e) => {
                eprintln!("skipped: no dummy audio device ({e})");
                return None;
            }
        };
        let seconds = |n: usize| vec![0_i16; n * 44_100 * 2];
        for name in ["Grass", "Snow"] {
            assert!(host.add_track(name, Some((44_100, 2, seconds(20)))));
        }
        let clip = Pcm {
            rate: 22_050,
            channels: 1,
            samples: vec![0; 22_050 * 4],
        };
        let library = Library {
            install: PathBuf::new(),
            clips: ["LOOP", "HORSE"]
                .map(|name| (name.to_owned(), clip.clone()))
                .into(),
            decoded: Vec::new(),
            decoding: BTreeMap::new(),
        };
        let player = Player::over(host, Bugs::Fixed).map_err(|e| e.0).unwrap();
        Some((lock, library, player))
    }

    /// The gain of `lane`'s stream, on Miles' scale.
    fn heard(player: &mut Player, lane: impl Fn(&Player) -> usize) -> u8 {
        let stream = lane(player);
        let gain = player.host.as_mut().unwrap().audio().gain(stream) * f32::from(FULL);
        (0..=FULL)
            .find(|&v| (gain - f32::from(v)).abs() < 0.01)
            .unwrap()
    }

    #[test]
    fn the_music_bar_moves_the_music_alone_and_the_sound_bar_the_effects() {
        // E24 M8, the second look (design-m8 §8.53): a loop of the map's surroundings and the step
        // sound play at the Sound bar's volume whatever the Music bar says, the music at its own.
        let Some((_lock, mut library, mut player)) = silent() else {
            return;
        };
        let lines = &mut Vec::new();
        let around = Cue::Loop {
            slot: 1,
            name: "loop.wav".into(),
            volume: 32,
        };
        for cue in [
            around,
            Cue::Step("horse.wav".into()),
            Cue::Music("Grass".into()),
        ] {
            player.cue(&mut library, 1, &cue, lines);
        }
        let sounds = |player: &mut Player| {
            [
                heard(player, |p| p.slots[1].stream),
                heard(player, |p| p.step.stream),
            ]
        };
        for effects in [9, 5, 1] {
            let own = [32, 127].map(|v| sound_volume(v, effects));
            for music in (0..=9).chain((0..9).rev()) {
                player.set_volumes(&mut library, (music, effects), lines);
                player.service(&mut library, lines);
                assert_eq!(sounds(&mut player), own, "{music} and {effects}");
                let levels = player.levels;
                assert_eq!(levels.music(), sound_volume(FULL, music));
            }
        }
        // Silent at 0 without an end, and heard again as the bar rises; nothing starts meanwhile.
        player.set_volumes(&mut library, (5, 0), lines);
        assert_eq!(sounds(&mut player), [0, 0]);
        player.cue(&mut library, 2, &Cue::Step("horse.wav".into()), lines);
        player.set_volumes(&mut library, (5, 9), lines);
        assert_eq!(sounds(&mut player), [32, 127]);
        assert_eq!(player.slots[1].clip.as_deref(), Some("loop.wav"));
        assert_eq!(lines.len(), 0, "{lines:?}");
    }

    #[test]
    fn the_music_at_0_fades_out_and_comes_back_with_the_track_it_silenced() {
        // E24 M8, the second look (`music_volume_tail` 0x5994B0, `play_music` 0x59ACED;
        // `MCL-STUB-82` lifted).
        let Some((_lock, mut library, mut player)) = silent() else {
            return;
        };
        let lines = &mut Vec::new();
        let music = |player: &Player| {
            let host = player.host.as_ref().unwrap();
            host.playing().map(str::to_owned)
        };
        let until = |player: &mut Player, library: &mut Library, name: Option<&str>| {
            for _ in 0..500 {
                player.service(library, &mut Vec::new());
                if music(player).as_deref() == name {
                    return;
                }
                thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("{:?} plays, not {name:?}", music(player));
        };
        player.set_volumes(&mut library, (9, 9), lines);
        player.cue(&mut library, 1, &Cue::Music("Grass".into()), lines);
        until(&mut player, &mut library, Some("Grass"));
        // Its fade-out is heard at the volume it had.
        player.set_volumes(&mut library, (0, 9), lines);
        assert_eq!((player.quiet.on, player.quiet.ebb), (true, FULL));
        until(&mut player, &mut library, None);
        // Another terrain's asked for at 0: dropped; the one silenced comes back.
        player.cue(&mut library, 2, &Cue::Music("Snow".into()), lines);
        player.cue(&mut library, 3, &Cue::Again("Snow".into()), lines);
        player.set_volumes(&mut library, (0, 5), lines);
        until(&mut player, &mut library, None);
        player.set_volumes(&mut library, (3, 5), lines);
        until(&mut player, &mut library, Some("Grass"));
        player.cue(&mut library, 4, &Cue::Music("Snow".into()), lines);
        until(&mut player, &mut library, Some("Snow"));
        // Back up within the fade-out: the same track.
        player.set_volumes(&mut library, (0, 5), lines);
        player.set_volumes(&mut library, (1, 5), lines);
        until(&mut player, &mut library, Some("Snow"));
        assert!(!player.quiet.on);
        // A battle at 0 plays its own unheard; the setting silences it at the return, and what
        // comes back is the map's.
        player.set_volumes(&mut library, (0, 5), lines);
        let mut host = player.lend(&mut library, lines).unwrap();
        let _ = host.request("Grass", true);
        player.take_back(host);
        player.set_volumes(&mut library, (0, 5), lines);
        assert_eq!(player.quiet.ebb, 0);
        until(&mut player, &mut library, None);
        player.set_volumes(&mut library, (9, 5), lines);
        until(&mut player, &mut library, Some("Snow"));
        // Raised in the battle: its tune plays on until the map asks for its own.
        player.set_volumes(&mut library, (0, 5), lines);
        let mut host = player.lend(&mut library, lines).unwrap();
        let _ = host.request("Grass", true);
        player.take_back(host);
        player.set_volumes(&mut library, (9, 5), lines);
        until(&mut player, &mut library, Some("Grass"));
        player.cue(&mut library, 4, &Cue::Again("Snow".into()), lines);
        until(&mut player, &mut library, Some("Snow"));
        // A view begun at 0: the map's own track once raised.
        let host = player.release().unwrap();
        let mut player = Player::over(host, Bugs::Fixed).map_err(|e| e.0).unwrap();
        player.set_volumes(&mut library, (0, 5), lines);
        player.cue(&mut library, 5, &Cue::Music("Grass".into()), lines);
        until(&mut player, &mut library, None);
        player.set_volumes(&mut library, (5, 5), lines);
        until(&mut player, &mut library, Some("Grass"));
    }

    #[test]
    fn a_battle_after_a_hot_seat_s_cover_plays_its_own_music() {
        // E24 M8, the second look (design-m8 §8.53): the cover fades the map's track
        // (`covered_view_new_week` 0x4CA8CD), nothing plays under the battle's start sound, then
        // its combat track is heard, with the focus; the map's own after it.
        let Some((_lock, mut library, mut player)) = silent() else {
            return;
        };
        let lines = &mut Vec::new();
        let wait = || thread::sleep(std::time::Duration::from_millis(10));
        player.cue(&mut library, 1, &Cue::Music("Grass".into()), lines);
        player.service(&mut library, lines);
        player.cue(&mut library, 2, &Cue::Fade, lines);
        for _ in 0..500 {
            player.service(&mut library, lines);
            if player.playing().is_none() {
                break;
            }
            wait();
        }
        let mut host = player.lend(&mut library, lines).unwrap();
        for _ in 0..20 {
            host.service(FULL);
            assert_eq!((host.queued(), host.playing()), (0, None));
            wait();
        }
        let _ = host.request("Snow", false);
        host.service(FULL);
        assert_eq!(host.playing(), Some("Snow"));
        assert!(host.queued() > 0, "the combat track is not heard");
        player.take_back(host);
        player.cue(&mut library, 3, &Cue::Again("Grass".into()), lines);
        for _ in 0..500 {
            player.service(&mut library, lines);
            if player.playing() == Some("Grass") {
                break;
            }
            wait();
        }
        let host = player.host.as_ref().unwrap();
        assert!(host.playing() == Some("Grass") && host.queued() > 0);
        // Lent without the focus: held until the battle's window has it.
        player.cue(&mut library, 4, &Cue::Fade, lines);
        player.focus(&mut library, false, lines);
        let mut host = player.lend(&mut library, lines).unwrap();
        for _ in 0..500 {
            host.service(FULL);
            if host.playing().is_none() {
                break;
            }
            wait();
        }
        let _ = host.request("Snow", false);
        host.service(FULL);
        assert_eq!((host.queued(), host.playing()), (0, Some("Snow")));
        host.focus(true);
        host.service(FULL);
        assert!(host.queued() > 0 && host.playing() == Some("Snow"));
    }

    #[test]
    fn a_cover_s_fade_holds_through_a_regained_focus_in_the_client_s_profile() {
        // E24 M5 T10a (design §5.48): a regain under the cover leaves the music faded in the
        // client's profile; the original's resumes it; a loss and a regain off the cover always
        // reach the music.
        for bugs in [Bugs::Fixed, Bugs::Original] {
            assert!(music_follows_focus(false, true, bugs));
            assert!(music_follows_focus(true, false, bugs));
            assert!(music_follows_focus(false, false, bugs));
        }
        assert!(!music_follows_focus(true, true, Bugs::Fixed));
        assert!(music_follows_focus(true, true, Bugs::Original));
    }

    #[test]
    fn a_walk_s_end_repeat_during_its_track_s_fade_out_is_dropped_in_both_profiles() {
        // E24 M7 T8c (design-m7 §7.64, the hand test of kit m7b): Grass playing, a town screen's
        // track asked (Grass fading out), then the walk's end's Grass: dropped in both
        // profiles, so the town's track opens after the fade and plays on; once the town's is
        // opened, the repeat is asked (and taken). A cover's fade always asks it.
        let tracks = |name: &str| match name {
            "Grass" | "CstleTown" => Track::Frames(10_000),
            _ => Track::Missing,
        };
        let fading = |bugs| {
            let mut music = Music::new(100, bugs);
            let _ = music.request("Grass");
            let _ = music.advance(500, &tracks);
            let _ = music.request("CstleTown");
            let _ = music.advance(30, &tracks);
            music
        };
        for bugs in [Bugs::Fixed, Bugs::Original] {
            let mut music = fading(bugs);
            assert_eq!(
                (music.playing(), music.pending()),
                (Some("Grass"), Some("CstleTown"))
            );
            assert!(!repeated(music.playing(), "Grass", false));
            assert!(repeated(music.playing(), "Grass", true));
            let _ = music.advance(200, &tracks);
            assert_eq!(music.playing(), Some("CstleTown"));
            assert!(repeated(music.playing(), "Grass", false));
        }
        // As a plain request in the client's profile the fading Grass would be the one to come
        // (MCL-Q12's fix, a step's terrain change's): what the walk's end did before T8c.
        let mut music = fading(Bugs::Fixed);
        let _ = music.request("Grass");
        assert_eq!(music.pending(), Some("Grass"));
    }

    #[test]
    fn the_sounds_played_once_are_taken_in_turn_as_the_original_steps_them() {
        // E24 M5 T9b (`play_sample` 0x59A2DD): 0 to 6, then 0 twice; the last never.
        let mut turn = 0;
        let taken: Vec<usize> = (0..10).map(|_| in_turn(&mut turn, EFFECTS)).collect();
        assert_eq!(taken, [0, 1, 2, 3, 4, 5, 6, 0, 0, 1]);
    }
}
