//! A template unfair by design made even (feature `lab`; E30 increment 6's research): what its
//! start zones promise averaged over the starts that play, before the towns are placed. It shows
//! what fairness would cost such a template of its character; nothing of the kind is proposed.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use super::made::LabMap;
use crate::generate::GenerateError;
use crate::part::Zone;

/// What a start zone promises its player.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LabPromise {
    /// The treasure's value per density: its bands' middles by their densities.
    pub treasure: i32,
    /// The least mines, and those of gold.
    pub mines: [i32; 2],
    /// The least towns and castles, its own and the neutral ones.
    pub towns: i32,
    /// The least guard's value on a way out of it, and the ways.
    pub ways: [i32; 2],
}

impl LabMap<'_> {
    /// The template zones of the starts that play.
    fn start_zones(&self) -> Result<Vec<usize>, GenerateError> {
        let mut towns = self.clone();
        towns.to(5)?;
        let m = &towns.map;
        let zone = |&[x, y, z]: &[i32; 3]| {
            let cell = m.cells.get(x, y, z)?;
            Some(m.zones.get(usize::from(cell.zone_byte()))?.zone)
        };
        let zones: BTreeSet<usize> = (m.colours.main_towns.iter().flatten())
            .filter_map(zone)
            .collect();
        Ok(zones.into_iter().collect())
    }

    /// What the zones of the starts that play promise, in the template's order.
    ///
    /// # Errors
    ///
    /// Step 4's or 5's own.
    pub fn promises(&self) -> Result<Vec<LabPromise>, GenerateError> {
        let template = &self.map.template;
        let promise = |z: usize| {
            let zone = &template.zones[z];
            let ways = (template.connections.iter()).filter(|c| c.zones.contains(&z));
            LabPromise {
                treasure: (zone.treasure.iter())
                    .map(|[low, high, density]| (low + high) / 2 * density)
                    .sum(),
                mines: [zone.mines.iter().sum(), zone.mines[6]],
                towns: [zone.player_towns, zone.neutral_towns]
                    .map(|t| t[0] + t[1])
                    .iter()
                    .sum(),
                ways: [
                    ways.clone().map(|c| c.row.value).min().unwrap_or(0),
                    ways.count() as i32,
                ],
            }
        };
        Ok(self.start_zones()?.into_iter().map(promise).collect())
    }

    /// The start zones' mines, towns, treasure and monsters' strength averaged, and the guards on
    /// their ways out: each start's easiest way by the mean of the easiest ones, then the second,
    /// a start with fewer ways counting its last again.
    ///
    /// # Errors
    ///
    /// Step 4's or 5's own.
    pub fn evened(&mut self) -> Result<(), GenerateError> {
        let starts = self.start_zones()?;
        let template = &mut self.map.template;
        let Some(count) = i32::try_from(starts.len()).ok().filter(|&n| n > 1) else {
            return Ok(());
        };
        let zones: Vec<Zone> = starts.iter().map(|&z| template.zones[z].clone()).collect();
        let mean = |of: &dyn Fn(&Zone) -> i32| -> i32 {
            (zones.iter().map(of).sum::<i32>() + count / 2) / count
        };
        for &z in &starts {
            let zone = &mut template.zones[z];
            for k in 0..zone.mines.len() {
                zone.mines[k] = mean(&|z| z.mines[k]);
                zone.mine_density[k] = mean(&|z| z.mine_density[k]);
            }
            for k in 0..zone.player_towns.len() {
                zone.player_towns[k] = mean(&|z| z.player_towns[k]);
                zone.neutral_towns[k] = mean(&|z| z.neutral_towns[k]);
            }
            for (b, band) in zone.treasure.iter_mut().enumerate() {
                for (k, v) in band.iter_mut().enumerate() {
                    *v = mean(&|z| z.treasure[b][k]);
                }
            }
            let strengths = zones.iter().map(|z| z.strength).zip(0usize..);
            let mut strengths = strengths.collect::<BTreeSet<_>>().into_iter();
            if let Some((middle, _)) = strengths.nth(zones.len() / 2) {
                zone.strength = middle;
            }
        }
        let ways: Vec<Vec<usize>> = (starts.iter())
            .map(|z| {
                let all = template.connections.iter().enumerate();
                let ways: BTreeSet<(i32, usize)> = all
                    .filter(|(_, c)| c.zones.contains(z))
                    .map(|(k, c)| (c.row.value, k))
                    .collect();
                ways.into_iter().map(|(_, k)| k).collect()
            })
            .collect();
        let most = ways.iter().map(Vec::len).max().unwrap_or(0);
        let value = |w: &Vec<usize>, k: usize| {
            let way = w.get(k).or_else(|| w.last());
            way.map_or(0, |&c| template.connections[c].row.value)
        };
        let means: Vec<i32> = (0..most)
            .map(|k| ways.iter().map(|w| value(w, k)).sum::<i32>() / count)
            .collect();
        for w in &ways {
            for (&c, &mean) in w.iter().zip(&means) {
                template.connections[c].row.value = mean;
            }
        }
        Ok(())
    }
}
