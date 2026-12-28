//! `wait_for_sample` 0x59A4C0 as the map's loop ([`crate::timeline`]) and the town screen
//! ([`crate::town::sequence`]) share it (E24 M6 T9, `docs/epics/E24-design-m6.md` §6.58, §6.62): it
//! waits while the sample's status is 4 (playing), at most the time given, then ends the sample
//! (AIL_end_sample). The window's focus lost stops the sample (`sound_focus_lost` 0x599C40,
//! AIL_stop_sample: its status 8) and so the wait; regained, a stopped one plays on from there.

/// The sound that plays from `from` to `until` as the window's `focus`'s changes (each the
/// millisecond and whether it was regained) leave it at `t`: its end as much later as it was held
/// without the focus since it began, and whether it plays.
pub(crate) fn heard(focus: &[(u32, bool)], (from, mut until): (u32, u32), t: u32) -> (u32, bool) {
    let mut lost = None;
    for &(at, on) in focus.iter().filter(|&&(at, _)| from <= at && at <= t) {
        if on {
            let since = lost.take().unwrap_or(at);
            until = until.saturating_add(at.saturating_sub(since));
        } else {
            lost = lost.or(Some(at));
        }
    }
    (until, lost.is_none())
}

/// The end of a wait begun at `t` for the `sound` that plays from and to these milliseconds: the
/// sound's, at most `most` from now; now without a sound or the focus.
pub(crate) fn end(focus: &[(u32, bool)], sound: Option<(u32, u32)>, t: u32, most: u32) -> u32 {
    let left = match sound.map(|sound| heard(focus, sound, t)) {
        Some((until, true)) => until.saturating_sub(t).min(most),
        _ => 0,
    };
    t.saturating_add(left)
}

/// Whether a wait from `from` is over at `t`: its end `until` come, or the sound stopped by the
/// focus's loss since.
pub(crate) fn over(focus: &[(u32, bool)], (from, until): (u32, u32), t: u32) -> bool {
    t >= until || (focus.iter()).any(|&(at, on)| !on && from <= at && at <= t)
}
