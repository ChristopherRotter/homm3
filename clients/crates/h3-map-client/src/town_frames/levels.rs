//! A visit's level-ups over the town screen in the replay (E24 M7 T6d3, design-m7 §7.53): the
//! level-up's dialog M5's (`crate::town_play::levels::Shown`, since E24 M7 T6d4 play's too) laid
//! out between the visit's boxes for the hero the sequence's `visit` names, its primary skill and
//! offers the recording's (the original's draws at the sequence's seed: the kept timeline's
//! dialogs, in order, [`kept_levels`]), driven by the sequence's inputs; with `--engine` (E24 M7
//! T6d4 part b, §7.55) the engine game's.

use h3_map_view::levels::{self, Offer};
use h3_map_view::situation::hero_type;

/// The level-ups the kept `timeline` shows, in order: at each opening of the dialog (`top
/// level_up`) its primary skill (item 2004's label `[PRISKILL:<skill>] +1`) and its offers (the
/// captions 2007 and 2008, the left first: `[SKILLLEV:<level − 1>] [SSTRAITS:<skill + 2>]`).
pub(super) fn kept_levels(timeline: &str) -> Vec<(u8, Vec<Offer>)> {
    let lines: Vec<&str> = timeline.lines().collect();
    let label = |at: &str, id: u16| {
        let head = format!("{at} over-item {id} ");
        let line = lines.iter().find(|l| l.starts_with(&head))?;
        // The item's state and frame, then its label.
        line.get(head.len()..)?.splitn(3, ' ').nth(2)
    };
    let number = |text: &str, key: &str| -> Option<u8> {
        let from = text.find(key)? + key.len();
        let rest = text.get(from..)?;
        rest.get(..rest.find(']')?)?.parse().ok()
    };
    // A box without an OK is a text the right button holds over a level-up (E24 L3): at its release
    // the dialog is the topmost again, no level more.
    let held = |at: &str| {
        let ok = format!("{at} over-item {} ", h3_ui::message::OK);
        !lines.iter().any(|l| l.starts_with(&ok))
    };
    let mut kept = Vec::new();
    let mut before = None;
    for line in &lines {
        let mut parts = line.split(' ');
        let (Some(at), Some("top"), Some(top)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let last = before.replace((at, top));
        if top != "level_up" || matches!(last, Some((t, "message")) if held(t)) {
            continue;
        }
        let primary = label(at, levels::RAISED).and_then(|l| number(l, "[PRISKILL:"));
        let offers: Vec<Offer> = levels::CAPTIONS
            .iter()
            .filter_map(|&id| {
                let caption = label(at, id)?;
                Some(Offer {
                    skill: number(caption, "[SSTRAITS:")?.checked_sub(2)?,
                    level: number(caption, "[SKILLLEV:")?.checked_add(1)?,
                })
            })
            .collect();
        if let Some(primary) = primary {
            kept.push((primary, offers));
        }
    }
    kept
}

/// The class of the hero of type `ty` (the original's: eight types a class, `hero_type`'s
/// order), none past the types.
pub(super) fn class_of(ty: u8) -> Option<u8> {
    (0..18).find(|&class| (0..8).any(|nth| hero_type(class, nth) == Some(ty)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kept_timelines_level_ups() {
        let timeline = "\
710 top level_up 63fe60
710 over-item 2004 6 -1 [PRISKILL:1] +1
710 over-item 2007 6 -1 [SKILLLEV:1] [SSTRAITS:8]
710 over-item 2008 6 -1 [SKILLLEV:0] [SSTRAITS:6]
780 top message 63db40
780 over-item 1 6 -1 [SKILLLEV:1]
820 top level_up 63fe60
820 over-item 2004 6 -1 [PRISKILL:1] +1
900 over-item 2004 6 -1 [PRISKILL:2] +1
1010 top message 63db40
1010 over-item 30722 38 -1
1210 top level_up 63fe60
1210 over-item 2004 6 -1 [PRISKILL:3] +1
1300 top level_up 63fe60
";
        assert_eq!(
            kept_levels(timeline),
            [
                (
                    1,
                    vec![Offer { skill: 6, level: 2 }, Offer { skill: 4, level: 1 }]
                ),
                (3, Vec::new()),
            ]
        );
        assert_eq!(class_of(1), Some(0));
        assert_eq!(class_of(137), Some(17));
        assert_eq!(class_of(200), None);
    }
}
