//! The creature of the creature dialog a hosted window of play shows over itself (E24 M6 T8, R2-6,
//! `docs/epics/E24-design-m6.md` §6.54): stepped on the host's clock as the dialog's idle tick
//! steps it (`creature_dialog_proc`, `dialog_creature_step` 0x4EB060, design §6.1), one step each
//! time the clock reaches the frame deadline, which then moves to the later of now and itself plus
//! 100 ms (the recruit dialog's cards' rule, `crate::recruit_play`). The first deadline is 100 ms
//! after the host's first pass with the dialog; none is stepped while the dialog's Dismiss asks its
//! question (its box's loop runs no procedure of the dialog's) or a description is held over it
//! (E24 M6 T9), and one held by the right button stands (`popup_run_held` 0x602A40 runs none
//! either).
//!
//! The hero screen ([`crate::hero_play`]), the army dialog ([`crate::army_play`]), the meeting
//! ([`crate::meeting_play`]) and, with a creature type's dialog, the Hill Fort
//! ([`crate::hill_fort_play`]) and the Altar ([`crate::altar_play`]) keep one [`Clock`] each and give
//! it the dialog that shows at every pass; the town screen steps its own on its frames' shared
//! deadline ([`crate::town_play`], design-m7 §7.54) with the same [`show`].

use std::collections::BTreeMap;

use h3_map_view::batch::Batch;
use h3_map_view::creature::Open;
use h3_ui::stats::{self, Modal, STEP_MS, Steps};
use h3_ui::ui::Item;

/// The clock of the creature dialog over a window: its creature's DEF, its steps and the host's
/// millisecond of the next; none while no such dialog shows.
#[derive(Debug, Default)]
pub(crate) struct Clock(Option<(String, Steps, u64)>);

impl Clock {
    /// The host's pass at `now` with the creature dialog `dialog` over the window (none: another
    /// window or none), its DEF's groups in `batch`: its clock started, or its creature stepped at
    /// the deadline. Whether it stepped (the window is drawn again).
    pub(crate) fn tick(&mut self, dialog: Option<&mut Open>, batch: &Batch, now: u64) -> bool {
        let shown = dialog.map(|open| {
            let stands = open.asked.is_some() || open.describes();
            (&mut open.modal, stands)
        });
        self.pass(shown, batch, now)
    }

    /// [`Clock::tick`] of a creature type's dialog run modally (E24 M6 T8: the Hill Fort's and the
    /// Altar's, `creature_type_dialog_create` 0x5F4210; no question over it).
    pub(crate) fn tick_type(
        &mut self,
        dialog: Option<&mut Modal>,
        batch: &Batch,
        now: u64,
    ) -> bool {
        let shown = dialog.map(|modal| {
            let stands = modal.describes();
            (modal, stands)
        });
        self.pass(shown, batch, now)
    }

    /// The pass at `now` with the dialog shown and whether its creature stands (a question or a
    /// held description over it).
    fn pass(&mut self, shown: Option<(&mut Modal, bool)>, batch: &Batch, now: u64) -> bool {
        let shown = shown.and_then(|(modal, stands)| def_of(modal).map(|def| (modal, stands, def)));
        let Some((modal, stands, def)) = shown else {
            self.0 = None;
            return false;
        };
        match &mut self.0 {
            Some((stepped, steps, deadline)) if *stepped == def => {
                if stands || now < *deadline {
                    return false;
                }
                steps.step();
                *deadline = now.max(deadline.saturating_add(u64::from(STEP_MS)));
                show(modal, steps);
                true
            }
            clock => {
                // The clock's low bits, never 0: the viewer's own generator.
                let seed = u32::try_from(now & 0x7FFF_FFFF).unwrap_or(0) | 1;
                let steps = Steps::new(groups(batch, &def), false, seed);
                *clock = Some((def, steps, now.saturating_add(u64::from(STEP_MS))));
                false
            }
        }
    }

    /// The host's millisecond it steps `dialog`'s creature next (`Dialog::due`); none while none
    /// shows, or its question or a held description does.
    pub(crate) fn due(&self, dialog: Option<&Open>) -> Option<u64> {
        dialog.filter(|open| open.asked.is_none() && !open.describes())?;
        self.next()
    }

    /// [`Clock::due`] of a creature type's dialog run modally.
    pub(crate) fn due_type(&self, dialog: Option<&Modal>) -> Option<u64> {
        dialog.filter(|modal| !modal.describes())?;
        self.next()
    }

    /// The host's millisecond of the next step; none while no dialog shows.
    fn next(&self) -> Option<u64> {
        self.0.as_ref().map(|&(_, _, deadline)| deadline)
    }
}

/// The DEF of the creature the dialog `modal` shows.
pub(crate) fn def_of(modal: &Modal) -> Option<String> {
    let items = &modal.open.message.dialog.items;
    items.iter().find_map(|item| match item {
        Item::Def(d) if d.id == stats::CREATURE => d.def.clone(),
        _ => None,
    })
}

/// The creature of the dialog `modal` shown at `steps`' group and frame.
pub(crate) fn show(modal: &mut Modal, steps: &Steps) {
    show_at(modal, [steps.group, steps.frame]);
}

/// The creature of the dialog `modal` shown at `group` and `frame`.
pub(crate) fn show_at(modal: &mut Modal, [group, frame]: [u32; 2]) {
    for item in &mut modal.open.message.dialog.items {
        if let Item::Def(d) = item
            && d.id == stats::CREATURE
        {
            (d.group, d.frame) = (group, frame);
        }
    }
}

/// The frames of each group of the DEF `def` decoded in `batch`; none for one that is not.
fn groups(batch: &Batch, def: &str) -> BTreeMap<u32, u32> {
    let sprite = batch.sprite(&def.to_ascii_uppercase());
    let groups = sprite.iter().flat_map(|s| &s.def.groups);
    groups
        .map(|g| (g.id, u32::try_from(g.frames.len()).unwrap_or(0)))
        .collect()
}
