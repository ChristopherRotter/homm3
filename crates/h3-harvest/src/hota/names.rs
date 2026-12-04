//! The names of `HotA.lod`'s entries (E34 M2 T2a2; ported from the naming half of the lane's tool
//! `docs/lanes/hota/tools/hota_lod.py`: `candidates`, `bare_tokens`, `town_variants`, `expand`,
//! `resolve`, and its `decode`).
//!
//! A hashed directory keeps only each name's hash ([`lod::fnv1a`]); a name is found by hashing a
//! candidate and finding the hash in the directory. The candidates come in rounds, as the tool's:
//!
//! 1. the names of [`Candidates`]: files of names, one per line ([`Candidates::add_list`]), and
//!    the `stem.ext` names that scanned files mention ([`names_in`]);
//! 2. the scanned files' bare tokens ([`tokens_in`]), each under every extension
//!    ([`EXTENSIONS`]);
//! 3. the archive's own text entries (those that read as text or gzip, or whose found name ends
//!    in `.txt`), scanned for both kinds, again and again until a round finds nothing new;
//! 4. the found names and round 1's, expanded: each stem under every extension and, after a
//!    two-letter prefix, every town's code ([`town_variants`]), and each run of up to three
//!    digits in it through all its values (same width).
//!
//! A candidate longer than [`NAME_MAX`] (a plain directory's 16 bytes with the NUL) is not taken.
//! A hash found once keeps its name. Two different candidates of one round can match the same
//! hash; the tool then took whichever its set yielded first, we take the smaller in byte order and
//! count the case ([`Naming::ambiguous`]; none on 1.8.1). With a million candidates against
//! 5 232 hashes a false match is possible but rare: a found name is not checked against the
//! content. Found names are in lower case, as their hashes are.
//!
//! [`decode`] writes the archive as a plain LOD ([`h3_formats::lod`]) with the same data, each
//! entry under its name or, unnamed, under `#<hash>.<kind>`. Nothing it reads or writes may be
//! committed (E34 decision 1): the tool and the example write only into `original-data/hota/`.

use std::collections::btree_map::Entry as Slot;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use h3_formats::FormatError;
use h3_formats::lod::LodArchive;

use super::lod::{self, Entry, HashedLod, Kind};

/// The extensions a token or a stem is tried with, in the tool's order (`EXTS`).
pub const EXTENSIONS: [&[u8]; 12] = [
    b"def", b"msk", b"pcx", b"txt", b"h3c", b"fnt", b"pal", b"xmi", b"ifr", b"p32", b"bmp", b"msg",
];

/// The extensions a name in scanned bytes ends with (the tool's `NAME_RE`; `wav` too, which
/// [`EXTENSIONS`] has not).
const NAME_EXTENSIONS: [&[u8]; 13] = [
    b"def", b"pcx", b"msk", b"txt", b"h3c", b"fnt", b"pal", b"xmi", b"ifr", b"msg", b"p32", b"wav",
    b"bmp",
];

/// The towns' codes in the stems of the game's names (`tbcsback`, `sgrmback`): SoD's nine, then
/// HotA's Cove, Factory and Bulwark (read off `sgcvback`, `sgfaback`, `sgbuback`; E34 M1 T1d).
pub const TOWN_CODES: [&[u8; 2]; 12] = [
    b"cs", b"rm", b"tw", b"in", b"nc", b"dn", b"st", b"fr", b"el", b"cv", b"fa", b"bu",
];

/// The longest name taken: a plain directory's 16-byte field with its NUL.
pub const NAME_MAX: usize = 15;
/// The longest stem before `.ext` that [`names_in`] reads (`NAME_RE`'s `{1,24}`).
const NAME_RUN: usize = 24;
/// A bare token's length (`TOKEN_RE`'s `{3,12}`).
const TOKEN_MIN: usize = 3;
/// See [`TOKEN_MIN`].
const TOKEN_MAX: usize = 12;
/// The widest run of digits [`expand`] varies.
const DIGITS_MAX: usize = 3;

fn name_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'#' | b'-')
}

fn token_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'#')
}

/// The `stem.ext` names that bytes mention, in lower case and in order: a stem of up to 24 bytes
/// of `[A-Za-z0-9_#-]` (the last 24 of a longer run), a dot, and one of the known extensions in
/// any case (the tool's `NAME_RE.finditer`).
#[must_use]
pub fn names_in(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&c) = bytes.get(at) {
        if !name_byte(c) {
            at += 1;
            continue;
        }
        // Every start inside this run ends the stem at the run's end: only the leftmost start
        // within 24 bytes of it can match.
        let end = at + bytes[at..].iter().take_while(|&&c| name_byte(c)).count();
        let ext = bytes.get(end + 1..end + 4);
        let known = ext.is_some_and(|e| NAME_EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)));
        if bytes.get(end) == Some(&b'.') && known {
            let start = end.saturating_sub(NAME_RUN).max(at);
            out.push(bytes[start..end + 4].to_ascii_lowercase());
            at = end + 4;
        } else {
            at = end;
        }
    }
    out
}

/// The bare tokens of bytes, in lower case and in order: each run of `[A-Za-z0-9_#]` cut into
/// pieces of 12 from its start, the pieces of at least 3 kept (the tool's `TOKEN_RE.finditer`).
#[must_use]
pub fn tokens_in(bytes: &[u8]) -> Vec<Vec<u8>> {
    bytes
        .split(|&c| !token_byte(c))
        .flat_map(|run| run.chunks(TOKEN_MAX))
        .filter(|piece| piece.len() >= TOKEN_MIN)
        .map(<[u8]>::to_ascii_lowercase)
        .collect()
}

/// A file of names as the tool reads it (Latin-1 text): split into lines at Python's line breaks,
/// each line stripped of Python's white space, the empty ones dropped, the rest in lower case.
#[must_use]
pub fn names_listed(text: &[u8]) -> Vec<Vec<u8>> {
    // `str.splitlines` and `str.strip` on Latin-1 text.
    let breaks = |c: &u8| matches!(c, b'\n' | b'\r' | 0x0B | 0x0C | 0x1C..=0x1E | 0x85);
    let space = |c: &u8| {
        matches!(
            c,
            b'\t' | b'\n' | 0x0B | 0x0C | b'\r' | 0x1C..=0x1F | b' ' | 0x85 | 0xA0
        )
    };
    text.split(breaks)
        .filter_map(|line| {
            let first = line.iter().position(|c| !space(c))?;
            let last = line.iter().rposition(|c| !space(c))?;
            Some(line[first..=last].to_ascii_lowercase())
        })
        .collect()
}

/// A stem with a town's code after a two-letter prefix (`tbcsback`), under every town's code
/// (itself included); nothing for another stem.
#[must_use]
pub fn town_variants(stem: &[u8]) -> Vec<Vec<u8>> {
    match stem.get(2..4) {
        Some(code) if stem.len() >= 4 && TOWN_CODES.iter().any(|c| code == &c[..]) => TOWN_CODES
            .iter()
            .map(|c| [&stem[..2], &c[..], &stem[4..]].concat())
            .collect(),
        _ => Vec::new(),
    }
}

/// The candidates from outside the archive: whole names, and bare tokens tried under every
/// extension (the tool's `candidates`, from `--names` and `--scan`).
#[derive(Debug, Clone, Default)]
pub struct Candidates {
    names: BTreeSet<Vec<u8>>,
    tokens: BTreeSet<Vec<u8>>,
}

impl Candidates {
    /// No candidates.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A file of names, one per line ([`names_listed`]).
    pub fn add_list(&mut self, text: &[u8]) {
        self.names.extend(names_listed(text));
    }

    /// A scanned file: the names it mentions ([`names_in`]) and its bare tokens ([`tokens_in`]).
    pub fn add_scan(&mut self, bytes: &[u8]) {
        self.names.extend(names_in(bytes));
        self.tokens.extend(tokens_in(bytes));
    }

    /// The whole names.
    #[must_use]
    pub fn names(&self) -> &BTreeSet<Vec<u8>> {
        &self.names
    }

    /// The bare tokens (without an extension).
    #[must_use]
    pub fn tokens(&self) -> &BTreeSet<Vec<u8>> {
        &self.tokens
    }

    fn offer_names(&self, round: &mut Round<'_>) {
        for name in &self.names {
            round.offer(name);
        }
    }

    fn offer_tokens(&self, round: &mut Round<'_>) {
        let mut buf = Vec::with_capacity(NAME_MAX + 1);
        for token in self.tokens.iter().filter(|t| t.len() + 4 <= NAME_MAX) {
            for ext in EXTENSIONS {
                buf.clear();
                buf.extend_from_slice(token);
                buf.push(b'.');
                buf.extend_from_slice(ext);
                round.offer(&buf);
            }
        }
    }
}

/// One round of offers: each unnamed hash's smallest matching candidate.
struct Round<'a> {
    hashes: &'a [u32],
    found: &'a BTreeMap<u32, Vec<u8>>,
    best: BTreeMap<u32, Vec<u8>>,
    ambiguous: BTreeSet<u32>,
}

impl<'a> Round<'a> {
    fn new(hashes: &'a [u32], found: &'a BTreeMap<u32, Vec<u8>>) -> Self {
        Self {
            hashes,
            found,
            best: BTreeMap::new(),
            ambiguous: BTreeSet::new(),
        }
    }

    fn offer(&mut self, name: &[u8]) {
        if name.len() > NAME_MAX {
            return;
        }
        let hash = lod::fnv1a(name);
        if self.hashes.binary_search(&hash).is_err() || self.found.contains_key(&hash) {
            return;
        }
        match self.best.entry(hash) {
            Slot::Vacant(slot) => {
                slot.insert(name.to_vec());
            }
            Slot::Occupied(mut slot) => {
                if slot.get().as_slice() != name {
                    self.ambiguous.insert(hash);
                    if name < slot.get().as_slice() {
                        slot.insert(name.to_vec());
                    }
                }
            }
        }
    }
}

/// `buf` under every extension, offered.
fn offer_all(round: &mut Round<'_>, buf: &mut Vec<u8>) {
    let base = buf.len();
    for ext in EXTENSIONS {
        buf.truncate(base);
        buf.push(b'.');
        buf.extend_from_slice(ext);
        round.offer(buf);
    }
}

/// Each name and stem varied, offered (the tool's `expand`): the names themselves; each stem
/// (the name before its last dot) and its town variants under every extension; and each run of
/// up to three digits in those stems through all its values, one run at a time, under every
/// extension.
fn expand(names: &BTreeSet<Vec<u8>>, round: &mut Round<'_>) {
    let mut stems = BTreeSet::new();
    for name in names {
        round.offer(name);
        let stem = name
            .iter()
            .rposition(|&c| c == b'.')
            .map_or(name.as_slice(), |dot| &name[..dot]);
        stems.insert(stem.to_vec());
        stems.extend(town_variants(stem));
    }
    let mut buf = Vec::with_capacity(NAME_MAX + 1);
    // A variant keeps its stem's length: a stem too long for any extension yields nothing.
    for stem in stems.iter().filter(|s| s.len() + 4 <= NAME_MAX) {
        buf.clear();
        buf.extend_from_slice(stem);
        offer_all(round, &mut buf);
        let mut at = 0;
        while let Some(&c) = stem.get(at) {
            if !c.is_ascii_digit() {
                at += 1;
                continue;
            }
            let end = at + stem[at..].iter().take_while(|c| c.is_ascii_digit()).count();
            let width = end - at;
            if width <= DIGITS_MAX {
                // `width` is at most 3.
                for value in 0..10u32.pow(width as u32) {
                    buf.clear();
                    buf.extend_from_slice(&stem[..at]);
                    let mut digits = String::new();
                    let _ = write!(digits, "{value:0width$}");
                    buf.extend_from_slice(digits.as_bytes());
                    buf.extend_from_slice(&stem[end..]);
                    offer_all(round, &mut buf);
                }
            }
            at = end;
        }
    }
}

/// The names found for a hashed archive's entries ([`resolve`]), with each entry's content kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming {
    names: BTreeMap<u32, Vec<u8>>,
    kinds: Vec<Kind>,
    rounds: Vec<usize>,
    ambiguous: Vec<u32>,
}

impl Naming {
    /// The name found for a hash.
    #[must_use]
    pub fn name(&self, hash: u32) -> Option<&[u8]> {
        self.names.get(&hash).map(Vec::as_slice)
    }

    /// How many hashes were named (the tool's count).
    #[must_use]
    pub fn named(&self) -> usize {
        self.names.len()
    }

    /// Each entry's content kind ([`lod::sniff`]), in directory order.
    #[must_use]
    pub fn kinds(&self) -> &[Kind] {
        &self.kinds
    }

    /// How many hashes each round named: the names, the tokens, each scan of the archive's text
    /// (the last one found nothing), the expansion.
    #[must_use]
    pub fn rounds(&self) -> &[usize] {
        &self.rounds
    }

    /// The hashes that two different candidates of one round matched (the smaller one taken).
    #[must_use]
    pub fn ambiguous(&self) -> &[u32] {
        &self.ambiguous
    }

    /// An entry's name in a plain directory: its found name, or `#<hash>.<kind>`.
    #[must_use]
    pub fn file_name(&self, entry: &Entry, kind: Kind) -> Vec<u8> {
        self.name(entry.hash).map_or_else(
            || format!("#{:08x}.{}", entry.hash, kind.extension()).into_bytes(),
            <[u8]>::to_vec,
        )
    }
}

/// Names a hashed archive's entries from the candidates and the archive's own texts, in the
/// tool's four rounds (the module's notes).
///
/// # Errors
/// An entry that does not read ([`HashedLod::read`]).
pub fn resolve(lod: &HashedLod<'_>, candidates: &Candidates) -> Result<Naming, FormatError> {
    let entries = lod.entries();
    let kinds = entries
        .iter()
        .map(|e| lod.read(e).map(|bytes| lod::sniff(&bytes)))
        .collect::<Result<Vec<_>, _>>()?;
    let mut hashes: Vec<u32> = entries.iter().map(|e| e.hash).collect();
    hashes.sort_unstable();
    hashes.dedup();
    let mut found = BTreeMap::new();
    let mut rounds = Vec::new();
    let mut ambiguous = BTreeSet::new();
    let mut run = |found: &mut BTreeMap<u32, Vec<u8>>, offer: &mut dyn FnMut(&mut Round<'_>)| {
        let mut round = Round::new(&hashes, found);
        offer(&mut round);
        let Round {
            best, ambiguous: a, ..
        } = round;
        let new = best.len();
        ambiguous.extend(a);
        rounds.push(new);
        found.extend(best);
        new
    };
    run(&mut found, &mut |r| candidates.offer_names(r));
    run(&mut found, &mut |r| candidates.offer_tokens(r));
    // The archive's texts name further entries: scan each text entry once, until nothing new.
    let mut scanned = BTreeSet::new();
    loop {
        let mut more = Candidates::new();
        for (e, kind) in entries.iter().zip(&kinds) {
            let text = matches!(kind, Kind::Txt | Kind::H3c)
                || found.get(&e.hash).is_some_and(|n| n.ends_with(b".txt"));
            if text && scanned.insert(e.hash) {
                more.add_scan(&lod.read(e)?);
            }
        }
        let new = run(&mut found, &mut |r| {
            more.offer_names(r);
            more.offer_tokens(r);
        });
        if new == 0 {
            break;
        }
    }
    let mut seeds: BTreeSet<Vec<u8>> = found.values().cloned().collect();
    seeds.extend(candidates.names().iter().cloned());
    run(&mut found, &mut |r| expand(&seeds, r));
    Ok(Naming {
        names: found,
        kinds,
        rounds,
        ambiguous: ambiguous.into_iter().collect(),
    })
}

/// A plain directory's type tag for an extension (the tool's `TYPE_TAG`; 0 for the others).
#[must_use]
pub fn type_tag(name: &[u8]) -> u32 {
    let ext = name
        .iter()
        .rposition(|&c| c == b'.')
        .map_or(name, |dot| &name[dot + 1..]);
    match ext.to_ascii_lowercase().as_slice() {
        b"txt" => 2,
        b"h3c" => 1,
        b"pcx" => 16,
        b"def" => 64,
        b"msk" => 79,
        b"fnt" => 80,
        b"pal" => 96,
        _ => 0,
    }
}

/// The archive as a plain LOD with the same data (the tool's `decode`): the header's kind, a
/// directory of every entry under its name ([`Naming::file_name`]) sorted by it (ties in
/// directory order), the data stored as they are (a compressed entry keeps its stream).
///
/// # Errors
/// An offset or size past a plain directory's `u32`.
pub fn decode(lod: &HashedLod<'_>, naming: &Naming) -> Result<Vec<u8>, FormatError> {
    let mut items: Vec<(Vec<u8>, usize, Vec<u8>, &Entry)> = lod
        .entries()
        .iter()
        .zip(naming.kinds())
        .enumerate()
        .map(|(i, (e, &kind))| {
            let name = naming.file_name(e, kind);
            (name.to_ascii_lowercase(), i, name, e)
        })
        .collect();
    // By name in lower case; the unique tie-breaker is the directory index.
    items.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    let too_big = |value: usize| FormatError::OutOfRange {
        what: "plain LOD offset",
        value: value as u64,
    };
    let u32_of = |value: usize| u32::try_from(value).map_err(|_| too_big(value));
    let mut out = Vec::new();
    out.extend_from_slice(b"LOD\0");
    out.extend_from_slice(&lod.kind().to_le_bytes());
    out.extend_from_slice(&u32_of(items.len())?.to_le_bytes());
    out.resize(lod::TABLE_OFFSET + items.len() * lod::ENTRY_SIZE, 0);
    for (slot, (_, _, name, e)) in items.iter().enumerate() {
        let range = e.stored_range();
        // The entries were read whole by `resolve`: their ranges are in the file.
        let stored = usize::try_from(range.start)
            .ok()
            .zip(usize::try_from(range.end).ok())
            .and_then(|(start, end)| lod.data().get(start..end))
            .ok_or(FormatError::OutOfRange {
                what: "hashed LOD entry data end",
                value: range.end,
            })?;
        let at = lod::TABLE_OFFSET + slot * lod::ENTRY_SIZE;
        let mut record = [0u8; lod::ENTRY_SIZE];
        for (dst, src) in record[..16].iter_mut().zip(name) {
            *dst = *src;
        }
        record[16..20].copy_from_slice(&u32_of(out.len())?.to_le_bytes());
        record[20..24].copy_from_slice(&e.size.to_le_bytes());
        record[24..28].copy_from_slice(&type_tag(name).to_le_bytes());
        record[28..32].copy_from_slice(&e.compressed_size.to_le_bytes());
        out[at..at + lod::ENTRY_SIZE].copy_from_slice(&record);
        out.extend_from_slice(stored);
    }
    Ok(out)
}

/// Opens a decoded archive with the plain reader ([`h3_formats::lod::LodArchive`]) and checks it
/// against the hashed one: the same count, every name found or `#<hash>.<kind>`, each entry's
/// stored bytes and sizes the hashed entry's of its hash, and each entry read whole by the plain
/// reader. Returns the count of named entries.
///
/// # Errors
/// The first difference, described.
pub fn check_decoded(lod: &HashedLod<'_>, plain: &[u8]) -> Result<usize, String> {
    let archive = LodArchive::parse(plain).map_err(|e| format!("the plain LOD: {e}"))?;
    if archive.entries().len() != lod.entries().len() {
        return Err(format!(
            "the plain LOD has {} entries, the hashed one {}",
            archive.entries().len(),
            lod.entries().len()
        ));
    }
    let mut named = 0;
    for p in archive.entries() {
        let hash = match p.name.strip_prefix('#') {
            Some(rest) => rest
                .split('.')
                .next()
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .ok_or_else(|| format!("{}: not a hash", p.name))?,
            None => {
                named += 1;
                lod::fnv1a(p.name.as_bytes())
            }
        };
        let e = lod
            .entries()
            .iter()
            .find(|e| e.hash == hash)
            .ok_or_else(|| format!("{}: no entry of hash {hash:08x}", p.name))?;
        // The same stored bytes and sizes read the same: compare those, and read the plain
        // entry (its stream inflated to its size) once.
        let stored = |data: &[u8], range: std::ops::Range<u64>| {
            usize::try_from(range.start)
                .ok()
                .zip(usize::try_from(range.end).ok())
                .and_then(|(start, end)| data.get(start..end).map(<[u8]>::to_vec))
        };
        let same = (p.size, p.compressed_size) == (e.size, e.compressed_size)
            && stored(plain, p.stored_range()) == stored(lod.data(), e.stored_range());
        if !same {
            return Err(format!("{}: the data differ", p.name));
        }
        archive
            .read(p)
            .map_err(|err| format!("{}: {err}", p.name))?;
    }
    Ok(named)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hota::lod::tests::hashed;

    fn words(v: [u32; 4]) -> Vec<u8> {
        v.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    fn texts(v: Vec<Vec<u8>>) -> Vec<String> {
        v.into_iter()
            .map(|n| String::from_utf8(n).unwrap())
            .collect()
    }

    #[test]
    fn finds_names_as_the_tool_s_pattern_does() {
        let bytes = b"x FOO.DEF y-1.Txt\0a.defgh.pcx foo.bar.msk .def b.de c.wav d.doc \
                      abcdefghijklmnopqrstuvwxyz0123.p32";
        assert_eq!(
            texts(names_in(bytes)),
            [
                "foo.def",
                "y-1.txt",
                "a.def",
                "gh.pcx",
                "bar.msk",
                "c.wav",
                // The last 24 bytes of a longer run.
                "ghijklmnopqrstuvwxyz0123.p32",
            ]
        );
        assert!(names_in(b"").is_empty());
        assert!(names_in(b"name.").is_empty());
    }

    #[test]
    fn cuts_tokens_as_the_tool_s_pattern_does() {
        assert_eq!(
            texts(tokens_in(b"ab ABC abcdefghijklMN x_y#z-q12")),
            ["abc", "abcdefghijkl", "x_y#z", "q12"]
        );
        assert_eq!(
            texts(tokens_in(b"abcdefghijklmnop")),
            ["abcdefghijkl", "mnop"]
        );
    }

    #[test]
    fn reads_a_list_of_names_as_python_does() {
        let text = b"\r\nA.DEF \r\n\n  b.pcx\x85c.msk\xA0\x0Bd e.txt\x1C\t\x1F";
        assert_eq!(
            texts(names_listed(text)),
            ["a.def", "b.pcx", "c.msk", "d e.txt"]
        );
        let mut candidates = Candidates::new();
        candidates.add_list(text);
        candidates.add_scan(b"\0TOKN\0x.def");
        assert_eq!(candidates.names().len(), 5);
        assert_eq!(
            candidates.tokens().iter().cloned().collect::<Vec<_>>(),
            [b"def".to_vec(), b"tokn".to_vec()]
        );
    }

    #[test]
    fn varies_a_town_s_code() {
        let all = texts(town_variants(b"tbcsback"));
        assert_eq!(all.len(), TOWN_CODES.len());
        assert!(all.contains(&"tbcsback".to_owned()));
        assert!(all.contains(&"tbbuback".to_owned()));
        assert!(town_variants(b"tbxxback").is_empty());
        assert!(town_variants(b"tbc").is_empty());
        assert_eq!(town_variants(b"sgcv").len(), TOWN_CODES.len());
    }

    /// Our own archive: each round of the naming finds something, one entry stays unnamed and one
    /// name is too long for a plain directory.
    fn sample() -> Vec<u8> {
        let def = words([0x42, 32, 32, 0]);
        let pcx = words([32 * 32, 32, 32, 0]);
        let items: &[(&str, &[u8], bool)] = &[
            ("known.def", &def, true),
            ("tokn.pcx", &pcx, false),
            ("list.txt", b"see Inner.DEF and second.txt; deep\r\n", true),
            ("inner.def", &def, false),
            ("deep.msk", &[0; 14], false),
            // Not text by its bytes: scanned once its name is found.
            ("second.txt", b"\x01\x02 third.def", false),
            ("third.def", &def, true),
            ("tbcsback.pcx", &pcx, false),
            ("tbcvback.pcx", &pcx, false),
            ("frame07.def", &def, false),
            ("frame12.def", &def, false),
            ("stem.msk", &[1; 14], false),
            ("secret.bin", b"\0\x01\x02", false),
            ("averyverylongname.def", &def, false),
        ];
        hashed(5, items)
    }

    fn sample_candidates() -> Candidates {
        let mut candidates = Candidates::new();
        candidates.add_list(
            b"Known.def\r\nlist.txt\nTBCSBACK.pcx\n frame07.def \nstem.def\naveryverylongname.def\n",
        );
        candidates.add_scan(b"\0TOKN\0");
        candidates
    }

    #[test]
    fn names_in_the_tool_s_rounds() {
        let data = sample();
        let archive = HashedLod::parse(&data).unwrap();
        let naming = resolve(&archive, &sample_candidates()).unwrap();
        // The names, the tokens, three scans of the texts, the expansion.
        assert_eq!(naming.rounds(), [4, 1, 3, 1, 0, 3]);
        assert_eq!(naming.named(), 12);
        assert!(naming.ambiguous().is_empty());
        let names: Vec<String> = archive
            .entries()
            .iter()
            .zip(naming.kinds())
            .map(|(e, &kind)| String::from_utf8(naming.file_name(e, kind)).unwrap())
            .collect();
        let secret = fnv1a_hex("secret.bin");
        let long = fnv1a_hex("averyverylongname.def");
        assert_eq!(
            names,
            [
                "known.def",
                "tokn.pcx",
                "list.txt",
                "inner.def",
                "deep.msk",
                "second.txt",
                "third.def",
                "tbcsback.pcx",
                "tbcvback.pcx",
                "frame07.def",
                "frame12.def",
                "stem.msk",
                &format!("#{secret}.bin"),
                &format!("#{long}.def"),
            ]
        );
        assert_eq!(naming.name(archive.entries()[12].hash), None);
        assert_eq!(naming.kinds()[5], Kind::Bin);
    }

    fn fnv1a_hex(name: &str) -> String {
        format!("{:08x}", lod::fnv1a(name.as_bytes()))
    }

    #[test]
    fn takes_the_smaller_of_two_candidates_for_one_hash() {
        // Two names of one FNV-1a hash (0xB65CC829), found by search.
        assert_eq!(lod::fnv1a(b"c693596.def"), lod::fnv1a(b"c1170850.def"));
        let data = hashed(5, &[("c693596.def", b"x", false)]);
        let archive = HashedLod::parse(&data).unwrap();
        let mut candidates = Candidates::new();
        candidates.add_list(b"c693596.def\nc1170850.def\n");
        let naming = resolve(&archive, &candidates).unwrap();
        assert_eq!(naming.name(0xB65C_C829), Some(&b"c1170850.def"[..]));
        assert_eq!(naming.ambiguous(), [0xB65C_C829]);
        // A hash named in an earlier round keeps its name.
        let mut first = Candidates::new();
        first.add_list(b"c693596.def\n");
        first.add_scan(b"c1170850");
        let naming = resolve(&archive, &first).unwrap();
        assert_eq!(naming.name(0xB65C_C829), Some(&b"c693596.def"[..]));
        assert!(naming.ambiguous().is_empty());
    }

    #[test]
    fn decodes_into_a_plain_archive_that_reads_the_same() {
        let data = sample();
        let archive = HashedLod::parse(&data).unwrap();
        let naming = resolve(&archive, &sample_candidates()).unwrap();
        let plain = decode(&archive, &naming).unwrap();
        let opened = LodArchive::parse(&plain).unwrap();
        assert_eq!(opened.kind(), 200);
        let listed: Vec<(&str, u32)> = opened
            .entries()
            .iter()
            .map(|e| (e.name.as_str(), e.type_tag))
            .collect();
        let secret = format!("#{}.bin", fnv1a_hex("secret.bin"));
        let long = format!("#{}.def", fnv1a_hex("averyverylongname.def"));
        let mut hashes = [(secret.as_str(), 0), (long.as_str(), 64)];
        hashes.sort_unstable();
        assert_eq!(&listed[..2], hashes);
        assert_eq!(
            &listed[2..],
            [
                ("deep.msk", 79),
                ("frame07.def", 64),
                ("frame12.def", 64),
                ("inner.def", 64),
                ("known.def", 64),
                ("list.txt", 2),
                ("second.txt", 2),
                ("stem.msk", 79),
                ("tbcsback.pcx", 16),
                ("tbcvback.pcx", 16),
                ("third.def", 64),
                ("tokn.pcx", 16),
            ]
        );
        let known = opened.find("known.def").unwrap();
        assert!(known.compressed_size > 0);
        assert_eq!(opened.read(known).unwrap(), words([0x42, 32, 32, 0]));
        assert_eq!(check_decoded(&archive, &plain), Ok(12));
    }

    #[test]
    fn the_check_of_a_decoded_archive_finds_differences() {
        let data = hashed(
            5,
            &[("a.txt", b"text", false), ("b.txt", b"packed packed", true)],
        );
        let archive = HashedLod::parse(&data).unwrap();
        assert!(
            check_decoded(&archive, b"nope")
                .unwrap_err()
                .starts_with("the plain LOD: ")
        );
        let one = h3_formats::lod::build(200, &[("a.txt", b"text", false)]);
        assert_eq!(
            check_decoded(&archive, &one),
            Err("the plain LOD has 1 entries, the hashed one 2".to_owned())
        );
        let single = hashed(5, &[("a.txt", b"text", false)]);
        let single = HashedLod::parse(&single).unwrap();
        let other = h3_formats::lod::build(200, &[("other.txt", b"text", false)]);
        assert_eq!(
            check_decoded(&single, &other),
            Err(format!(
                "other.txt: no entry of hash {}",
                fnv1a_hex("other.txt")
            ))
        );
        let bad = h3_formats::lod::build(200, &[("#zz.bin", b"text", false)]);
        assert_eq!(
            check_decoded(&single, &bad),
            Err("#zz.bin: not a hash".to_owned())
        );
        let changed = h3_formats::lod::build(200, &[("a.txt", b"tExt", false)]);
        assert_eq!(
            check_decoded(&single, &changed),
            Err("a.txt: the data differ".to_owned())
        );
        // The same corrupt stream in both: the plain reader refuses it.
        let mut corrupt = data.clone();
        let at = archive.entries()[1].offset as usize;
        corrupt[at] ^= 0xFF;
        let corrupt_lod = HashedLod::parse(&corrupt).unwrap();
        let naming = Naming {
            names: BTreeMap::new(),
            kinds: vec![Kind::Txt, Kind::Txt],
            rounds: Vec::new(),
            ambiguous: Vec::new(),
        };
        let plain = decode(&corrupt_lod, &naming).unwrap();
        let err = check_decoded(&corrupt_lod, &plain).unwrap_err();
        assert!(err.contains("cannot inflate"), "{err}");
        // And the naming reads every entry first.
        assert!(resolve(&corrupt_lod, &Candidates::new()).is_err());
    }

    #[test]
    fn tags_by_extension() {
        let tags = [
            "a.TXT", "b.h3c", "c.pcx", "d.Def", "e.msk", "f.fnt", "g.pal", "h.wav", "noext",
        ]
        .map(|n| type_tag(n.as_bytes()));
        assert_eq!(tags, [2, 1, 16, 64, 79, 80, 96, 0, 0]);
    }
}
