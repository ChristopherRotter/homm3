//! The measured maps on disk: a line per map, so that the score and its validation are worked out
//! again without generating anything.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{self, BufRead as _, Write as _};

use crate::cases::Case;
use crate::stats::{Features, HISTOGRAMS};

/// A map measured.
#[derive(Clone)]
pub struct Record {
    /// How it was made (`Treatment::name`).
    pub way: String,
    pub case: Case,
    /// Its levels' features.
    pub levels: Vec<Features>,
}

impl Record {
    /// The maps its own are compared with: the size, the levels and the water.
    pub fn group(&self) -> [usize; 3] {
        [self.case.size, self.case.levels, self.case.water]
    }

    pub fn line(&self) -> String {
        let c = &self.case;
        let mut out = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.way, c.template, c.size, c.levels, c.water, c.players.0, c.players.1, c.seed
        );
        for f in &self.levels {
            out.push('\t');
            for (name, v) in &f.stats {
                let _ = write!(out, "{name}={v:.5} ");
            }
            for h in &f.histograms {
                out.push('|');
                for (key, n) in h {
                    let _ = write!(out, "{key}:{n} ");
                }
            }
        }
        out
    }

    fn read(line: &str) -> Option<Self> {
        let mut parts = line.split('\t');
        let way = parts.next()?.to_owned();
        let mut number = || parts.next()?.parse::<usize>().ok();
        let case = Case {
            template: number()?,
            size: number()?,
            levels: number()?,
            water: number()?,
            players: (number()? as u8, number()? as u8),
            seed: number()? as u32,
        };
        let levels = parts.map(|text| {
            let mut parts = text.split('|');
            let stats = (parts.next()?.split_whitespace())
                .filter_map(|pair| {
                    let (name, value) = pair.split_once('=')?;
                    Some((name.to_owned(), value.parse().ok()?))
                })
                .collect();
            let histograms: Vec<BTreeMap<u32, u32>> = parts
                .map(|h| {
                    (h.split_whitespace())
                        .filter_map(|pair| {
                            let (key, n) = pair.split_once(':')?;
                            Some((key.parse().ok()?, n.parse().ok()?))
                        })
                        .collect()
                })
                .collect();
            (histograms.len() == HISTOGRAMS.len()).then_some(Features { stats, histograms })
        });
        let levels = levels.collect::<Option<Vec<_>>>()?;
        Some(Self { way, case, levels })
    }
}

pub fn save(path: &str, records: &[Record]) -> io::Result<()> {
    let mut file = io::BufWriter::new(std::fs::File::create(path)?);
    for r in records {
        writeln!(file, "{}", r.line())?;
    }
    file.flush()
}

pub fn load(path: &str) -> io::Result<Vec<Record>> {
    let file = io::BufReader::new(std::fs::File::open(path)?);
    let mut out = Vec::new();
    for line in file.lines() {
        let line = line?;
        out.push(Record::read(&line).ok_or_else(|| io::Error::other(format!("{path}: a line")))?);
    }
    Ok(out)
}
