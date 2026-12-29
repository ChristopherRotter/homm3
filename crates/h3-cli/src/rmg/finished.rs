//! What `h3 rmg generate` prints of a finished map (E30 T4c): the attempts it took and why others
//! were thrown away (RMG-AIM-029), what the redraws and the recounts won (RMG-AIM-030, -031), its
//! balance and what each start gets of it (RMG-AIM-020 to -028), what its obstacles were asked
//! (RMG-AIM-060, -061).
//!
//! A score is how much less the poorest start (or team) has than the richest: 0 % is fair. `close` and
//! `shut` say how much too near each other enemies are, and how many players nobody can reach or fight.
//! Per start: its share of all the treasure, mines and towns that any start gets to first, each worth
//! the more the sooner it is had; how soon it has wood and ore, 100 % at once and 0 % after the days the
//! judge gives; and when the first enemy can stand at its town.

use std::fmt::Write as _;

use h3_rmg::{
    BalanceObjective, BalanceReport, Fairness, FinishedReport, Objectives, Refusal, StartMeasure,
    Thicket,
};

const COLOURS: [&str; 8] = [
    "red", "blue", "tan", "green", "orange", "purple", "teal", "pink",
];

/// Ten-thousandths in per cent.
fn percent(score: u64) -> String {
    format!("{}.{:02} %", score / 100, score % 100)
}

/// The finished map's lines of an objective map: the attempts, the redraws and the recounts asked for,
/// then the balance.
pub(super) fn report_text(
    o: &Objectives,
    report: &FinishedReport,
    thicket: Option<&Thicket>,
) -> String {
    let made = report.thrown.len() + 1;
    let mut out = format!("attempts:   {made} of {}", o.attempts);
    if !report.refusals.is_empty() {
        // The run ends before its last attempt for this alone.
        let early = if made < usize::from(o.attempts) {
            ", as many starts shut in twice running"
        } else {
            ""
        };
        let _ = write!(
            out,
            ", none passed{early}: the least bad, attempt {}, is kept",
            report.attempt + 1
        );
    } else if made > 1 {
        let _ = write!(out, ", {} thrown away", made - 1);
    }
    out.push('\n');
    let kept = (!report.refusals.is_empty()).then_some((report.attempt, &report.refusals));
    let thrown = report.thrown.iter().map(|t| (t.number, &t.refusals));
    let mut all: Vec<_> = thrown.chain(kept).collect();
    all.sort_by_key(|a| a.0);
    for (number, refusals) in all {
        let _ = writeln!(out, "  attempt {}: {}", number + 1, listed(refusals));
    }
    // The recounts' balance is the one before the obstacles moved.
    let sought = thicket.and_then(|t| t.sought).map(|did| did.before);
    let after = sought.or(report.balance.as_ref().map(|b| b.total));
    out.push_str(&tries_text(o, report, after));
    if let Some(balance) = &report.balance {
        out.push_str(&balance_text(&o.fairness, balance));
    }
    out
}

/// What was asked of the obstacles besides the original's rules; nothing where nothing was.
pub(super) fn thicket_text(o: &Objectives, thicket: Option<&Thicket>) -> String {
    let mut out = String::new();
    let Some(thicket) = thicket else {
        return out;
    };
    if o.passages_hold {
        let _ = writeln!(
            out,
            "passages:   they hold: {} cells left to chance closed, {} kept free",
            thicket.walled, thicket.kept
        );
    }
    match thicket.sought {
        Some(did) => {
            let _ = writeln!(
                out,
                "obstacles:  {} of {} moves kept: {} cells opened, {} closed; the balance was {}",
                did.taken,
                did.moves,
                did.opened,
                did.closed,
                percent(did.before.into())
            );
        }
        None if o.moves > 0 => {
            out.push_str("obstacles:  not moved: the map would have been past the look's limit\n");
        }
        None => {}
    }
    out
}

fn listed(refusals: &[Refusal]) -> String {
    let each: Vec<String> = refusals.iter().map(refusal).collect();
    each.join("; ")
}

/// What was tried on the kept map's layout and the balance before and after: each redraw's, then the
/// recounts', which left it at `after`. Nothing where none was asked for.
fn tries_text(o: &Objectives, report: &FinishedReport, after: Option<u32>) -> String {
    let mut out = String::new();
    if o.redraws > 0 {
        let made = report.redraws.len().saturating_sub(1);
        let _ = writeln!(
            out,
            "redraws:    {} asked for, {made} made, the fairest map kept",
            o.redraws
        );
        for (number, map) in report.redraws.iter().enumerate() {
            let name = match number {
                0 => "as first drawn".to_owned(),
                _ => format!("redraw {number}"),
            };
            let balance = map.balance.map(|b| percent(b.into()));
            let refused = Some(listed(&map.refusals)).filter(|r| !r.is_empty());
            let said: Vec<String> = balance.into_iter().chain(refused).collect();
            let kept = if number == usize::from(report.redraw) {
                ", kept"
            } else {
                ""
            };
            let _ = writeln!(out, "  {name:<14} {}{kept}", said.join("; "));
        }
    }
    let before = report.redraws.get(usize::from(report.redraw));
    let before = before.and_then(|map| map.balance);
    if let Some((before, after)) = before.zip(after)
        && o.recounts > 0
    {
        let _ = writeln!(
            out,
            "recounts:   {} of {} kept, balance {} to {}",
            report.recounts,
            o.recounts,
            percent(before.into()),
            percent(after.into())
        );
    }
    out
}

fn refusal(refusal: &Refusal) -> String {
    match refusal {
        Refusal::Failed(error) => format!("{error}"),
        Refusal::NoStart { players: 1 } => "no start for a player".to_owned(),
        Refusal::NoStart { players } => format!("no start for {players} players"),
        Refusal::Unfair {
            objective,
            bound,
            score,
        } => format!(
            "{} {}, its bound {}",
            objective.name(),
            percent((*score).into()),
            percent((*bound).into())
        ),
        Refusal::Look { limit, look } => format!("look {}, its limit {limit}", look.score),
    }
}

/// The balance `fairness` judged: the total, each score with its weight and bound, what each start
/// gets.
pub(super) fn balance_text(fairness: &Fairness, balance: &BalanceReport) -> String {
    let measure = &balance.measure;
    let mut out = format!(
        "balance:    {} (0 % is fair)\n",
        percent(balance.total.into())
    );
    for (k, objective) in BalanceObjective::ALL.into_iter().enumerate() {
        let score = u64::from(measure.scores[k]);
        let _ = write!(out, "  {:<10} {:>9}", objective.name(), percent(score));
        if fairness.weights[k] > 0 {
            let _ = write!(out, "  weight {}", fairness.weights[k]);
        }
        if let Some(bound) = fairness.bounds[k].map(u64::from) {
            let _ = write!(out, "  bound {}", percent(bound));
            if score > bound {
                let _ = write!(out, "  MISSED by {}", percent(score - bound));
            }
        }
        out.push('\n');
    }
    let starts = &measure.starts;
    let all = |of: fn(&StartMeasure) -> u64| starts.iter().map(of).sum::<u64>();
    let sums = [all(|s| s.treasure), all(|s| s.mines), all(|s| s.towns)];
    // Allies are named where there are any.
    let ally = |s: &StartMeasure| {
        let same = starts.iter().filter(|o| o.start.side == s.start.side);
        same.count() > 1
    };
    let _ = writeln!(
        out,
        "  {:<14} {:>9} {:>9} {:>9} {:>12}  first enemy",
        "start", "treasure", "mines", "towns", "wood and ore"
    );
    for s in starts {
        let mut name = COLOURS[s.start.colour % 8].to_owned();
        if ally(s) {
            let _ = write!(name, ", side {}", s.start.side + 1);
        }
        let _ = write!(out, "  {name:<14}");
        for (of, sum) in [s.treasure, s.mines, s.towns].into_iter().zip(sums) {
            let share = (of as u128 * 10_000).checked_div(sum.into()).unwrap_or(0);
            let _ = write!(out, " {:>9}", percent(share as u64));
        }
        let _ = write!(out, " {:>12}  ", percent(s.basics));
        if s.enemy < fairness.pace.days(fairness.horizon).into() {
            let tenths = s.enemy * 10 / u64::from(fairness.pace.day.max(1));
            let _ = writeln!(out, "after {}.{} days", tenths / 10, tenths % 10);
        } else {
            let _ = writeln!(out, "none in {} days", fairness.horizon);
        }
    }
    out
}
