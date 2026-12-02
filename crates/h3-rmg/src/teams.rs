//! The teams' draw (`rmg_write_header` 0x549CB0's player block and teams, `rmg_teams_draw`
//! 0x54AB40; survey `docs/rules/surveys/E14-generator.md` §1.6, §2.5 "The file" 2, §3.2.13,
//! RMG-WRT-004; E14 T6d2): the writer's only draws, after every draw of the generation. The
//! header's colours first ([`colours`]): a colour whose start zone holds a town plays human (a
//! human start) or computer only (a computer start), the human starts beyond the players turned
//! computer; the players and computers recounted from them; then the teams clamped and each
//! flagged colour drawn a team among those with room left ([`teams`]).

use crate::generate::{GenerateError, Stream, Trace};
use crate::layout::ZoneGenerator;
use crate::part::{Zone, ZoneKind};
use crate::settings::{COLOURS, Settings};

/// The call site of a colour's team (`rmg_teams_draw`, `rmg_team_draw`): `rand() %` the teams
/// with room left, per flagged colour 0 to 7, the players' group then the computers'.
pub const SITE_TEAM: u32 = 0x0054_ABA6;

/// The colours as the header's player block takes them (`rmg_write_header` 0x54A0A5 to
/// 0x54A1BE): what the teams and the writer read. A colour may have both flags (a human start
/// and a computer start with towns at its position).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Colours {
    /// Per colour, red first: it plays human or computer (the header's first bool): a human
    /// start's zone with a town is at its position.
    pub human: [bool; COLOURS],
    /// Per colour: it plays computer only (the second bool): a computer start's zone with a town,
    /// or a human start beyond the players that the setup did not mark human.
    pub computer: [bool; COLOURS],
}

/// The map's teams as the header writes them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Teams {
    /// The team count, the players' teams and the computers' (the byte written); 0 for none, when
    /// no colour's team is written.
    pub count: u8,
    /// Each colour's team, red first; 0 for a colour drawn none.
    pub of: [u8; COLOURS],
}

/// What the teams' draw reads besides the stream.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TeamsInput<'a> {
    /// The zone generators (+0x10E4), step 2's water zones among them.
    pub generators: &'a [ZoneGenerator],
    /// Their template zones.
    pub zones: &'a [Zone],
    /// Each start position's colour (+0xEE4).
    pub positions: &'a [Option<u8>; COLOURS],
    /// The settings as run: the setup's human flags (+0xED8), the players (+0xF48), their teams
    /// (+0xF4C) and the computer teams (+0xF54).
    pub settings: &'a Settings,
}

/// The header's colours (`rmg_write_header` 0x54A0A5 to 0x54A1BE): per zone generator with a
/// town (+0x3C) whose zone's position (Ownership less 1) has a colour, that colour plays human
/// for a human start and computer only for a computer start (other zones flag nothing; their
/// allowed towns and main towns are the writer's, increment 7); then, by the human-flagged
/// colours less the run's players, the human ones the setup did not mark human, colour 7 down,
/// turned computer only.
// rule: RMG-WRT-004
pub(crate) fn colours(input: &TeamsInput<'_>) -> Colours {
    let mut out = Colours::default();
    for generator in input.generators.iter().filter(|g| g.town.is_some()) {
        let zone = &input.zones[generator.zone];
        let human = match zone.kind {
            ZoneKind::HumanStart => true,
            ZoneKind::ComputerStart => false,
            ZoneKind::Treasure | ZoneKind::Junction => continue,
        };
        let colour = usize::try_from(zone.ownership.wrapping_sub(1))
            .ok()
            .and_then(|p| input.positions.get(p).copied().flatten());
        // The positions hold colours 0 to 7 (`positions`).
        if let Some(c) = colour.map(usize::from) {
            if human {
                out.human[c] = true;
            } else {
                out.computer[c] = true;
            }
        }
    }
    let humans = out.human.iter().filter(|&&h| h).count();
    let mut beyond = humans.saturating_sub(usize::from(input.settings.players));
    for c in (0..COLOURS).rev() {
        if beyond > 0 && out.human[c] && !input.settings.humans[c] {
            out.human[c] = false;
            out.computer[c] = true;
            beyond -= 1;
        }
    }
    out
}

/// The teams (`rmg_write_header` 0x54A3C3 to 0x54A526, `rmg_teams_draw` 0x54AB40): the players
/// recounted as the colours playing human, the computers as the others playing computer only; a
/// computer team count of 0 becomes the computers, a team count of 0 the players, and with no
/// computers the teams are at least 2; teams at least the players and computer teams at least
/// the computers: no teams (no draw). Else both clamped to 1 .. their group's count, the players'
/// group drawn from team 0, the computers' from the players' team count on: the group's members
/// spread over its teams as evenly as possible (the first `members % teams` one more), then per
/// flagged colour in colour order `rand() %` the teams with room left (0x54ABA6), the colour
/// taking the r-th of them.
///
/// # Errors
///
/// [`GenerateError::Teams`], the colour whose draw finds no team with room (RMG-QUIRK-3: the
/// original divides by zero): a colour playing both human and computer only draws in both groups,
/// one draw past the computers' room.
// rule: RMG-WRT-004
pub(crate) fn teams<T: Trace>(
    stream: &mut Stream<'_, T>,
    settings: &Settings,
    colours: &Colours,
) -> Result<Teams, GenerateError> {
    let count = |flags: &[bool; COLOURS], not: &[bool; COLOURS]| {
        (0..COLOURS).filter(|&c| flags[c] && !not[c]).count()
    };
    let players = count(&colours.human, &[false; COLOURS]);
    let computers = count(&colours.computer, &colours.human);
    let mut team_count = usize::from(settings.teams);
    let mut computer_teams = usize::from(settings.computer_teams);
    if computer_teams == 0 {
        computer_teams = computers;
    }
    if team_count == 0 {
        team_count = players;
    }
    if computers == 0 {
        team_count = team_count.max(2);
    }
    if team_count >= players && computer_teams >= computers {
        return Ok(Teams::default());
    }
    let team_count = team_count.max(1).min(players);
    let computer_teams = computer_teams.max(1).min(computers);
    let mut of = [0u8; COLOURS];
    // The players' group never runs out of room (its members are its flagged colours).
    spread(stream, team_count, players, 0, &colours.human, &mut of)
        .and_then(|()| {
            spread(
                stream,
                computer_teams,
                computers,
                team_count,
                &colours.computer,
                &mut of,
            )
        })
        .map(|()| Teams {
            // At most 8 + 8: the byte the header writes.
            count: (team_count + computer_teams) as u8,
            of,
        })
}

/// `rmg_teams_draw` 0x54AB40 for one group: `members` spread over `teams`, then each colour of
/// `flags` given `base` + the team it draws among those with room left.
fn spread<T: Trace>(
    stream: &mut Stream<'_, T>,
    teams: usize,
    members: usize,
    base: usize,
    flags: &[bool; COLOURS],
    of: &mut [u8; COLOURS],
) -> Result<(), GenerateError> {
    let mut room = [0usize; COLOURS];
    for (k, r) in room.iter_mut().enumerate().take(teams) {
        *r = members / teams + usize::from(k < members % teams);
    }
    for (colour, slot) in (0u8..).zip(of.iter_mut()) {
        if !flags[usize::from(colour)] {
            continue;
        }
        let open = room.iter().filter(|&&r| r > 0).count();
        // `rand()` is at most 0x7FFF.
        let drawn = stream.draw(SITE_TEAM) as usize;
        let r = drawn
            .checked_rem(open)
            .ok_or(GenerateError::Teams { colour })?;
        // The r-th team with room: r is below their count.
        let team = (room.iter().enumerate())
            .filter(|(_, n)| **n > 0)
            .nth(r)
            .map_or(0, |(k, _)| k);
        room[team] = room[team].saturating_sub(1);
        // At most 7 + 7.
        *slot = (base + team) as u8;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
