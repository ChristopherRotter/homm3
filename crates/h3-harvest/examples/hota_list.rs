//! Lists HotA's archives as the hota lane's tools do (E34 M2 T2a), so that the Rust readers
//! ([`h3_harvest::hota`]) can be compared with them line for line on the user's installation:
//!
//! ```text
//! cargo run -p h3-harvest --example hota_list -- dat <HotA.dat>   # = hota_dat.py list
//! cargo run -p h3-harvest --example hota_list -- lod <HotA.lod> [--names F…] [--scan F…]
//!                                                                 # = hota_lod.py list
//! cargo run -p h3-harvest --example hota_list -- decode <HotA.lod> <OUT.lod> [--names F…] [--scan F…]
//!                                                                 # = hota_lod.py decode
//! ```
//!
//! `dat` prints one line per entry: index, key, path, the record's size (`-` without one), the
//! strings' sizes and the numbers. `lod` prints the header with the count named, then one line per
//! entry: index, hash, size, compressed size, the content's kind and the name found (`?` for
//! none); `--names` takes files of names, `--scan` files scanned for names (T1a's recipe:
//! `E34-installation.md` §7). `decode` writes the archive as a plain LOD and checks that it reads
//! as the hashed one. Only sizes, numbers and names are printed, never the files' text; the
//! installation is only read, and the plain LOD goes into the gitignored `original-data/hota/`.

use std::process::ExitCode;

use h3_harvest::hota::{dat, latin1, lod, names};

fn list_dat(data: &[u8]) -> Result<String, String> {
    let mut out = String::new();
    for (i, e) in dat::read(data)
        .map_err(|e| e.to_string())?
        .iter()
        .enumerate()
    {
        let record = e
            .record
            .map_or_else(|| "-".to_owned(), |r| r.len().to_string());
        let sizes: Vec<String> = e.strings.iter().map(|s| s.len().to_string()).collect();
        let ints: Vec<String> = e.ints.iter().map(i32::to_string).collect();
        out += &format!(
            "{i}\t{}\t{}\t{record}\t{}\t[{}]\n",
            latin1(e.key),
            latin1(e.path),
            sizes.join(","),
            ints.join(", ")
        );
    }
    Ok(out)
}

/// The candidates from `--names` and `--scan` (each followed by its files).
fn candidates(options: &[String]) -> Result<names::Candidates, String> {
    let mut candidates = names::Candidates::new();
    let mut list = None;
    for arg in options {
        match arg.as_str() {
            "--names" => list = Some(true),
            "--scan" => list = Some(false),
            file => {
                let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
                match list {
                    Some(true) => candidates.add_list(&bytes),
                    Some(false) => candidates.add_scan(&bytes),
                    None => return Err(format!("{file}: --names or --scan first")),
                }
            }
        }
    }
    Ok(candidates)
}

fn list_lod(data: &[u8], options: &[String]) -> Result<String, String> {
    let archive = lod::HashedLod::parse(data).map_err(|e| e.to_string())?;
    let naming = names::resolve(&archive, &candidates(options)?).map_err(|e| e.to_string())?;
    let mut out = format!(
        "# kind {}, {} entries, key 0x{:08X}, {} named\n",
        archive.kind(),
        archive.entries().len(),
        archive.key(),
        naming.named()
    );
    for (i, (e, kind)) in archive.entries().iter().zip(naming.kinds()).enumerate() {
        let name = naming.name(e.hash).map_or_else(|| "?".to_owned(), latin1);
        out += &format!(
            "{i}\t{:08x}\t{}\t{}\t{}\t{name}\n",
            e.hash,
            e.size,
            e.compressed_size,
            kind.extension()
        );
    }
    Ok(out)
}

fn decode(data: &[u8], out: &str, options: &[String]) -> Result<String, String> {
    let archive = lod::HashedLod::parse(data).map_err(|e| e.to_string())?;
    let naming = names::resolve(&archive, &candidates(options)?).map_err(|e| e.to_string())?;
    let plain = names::decode(&archive, &naming).map_err(|e| e.to_string())?;
    std::fs::write(out, &plain).map_err(|e| format!("{out}: {e}"))?;
    // The written archive read back with the plain reader, entry for entry.
    let named = names::check_decoded(&archive, &plain)?;
    let count = archive.entries().len();
    Ok(format!(
        "{out}: {count} entries, {named} named, {} by hash ({} ambiguous); reads as the hashed \
         one\n",
        count - named,
        naming.ambiguous().len()
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let read = |file: &str| std::fs::read(file).map_err(|e| format!("{file}: {e}"));
    let listed = match args.as_slice() {
        [what, file] if what == "dat" => read(file).and_then(|data| list_dat(&data)),
        [what, file, options @ ..] if what == "lod" => {
            read(file).and_then(|data| list_lod(&data, options))
        }
        [what, file, out, options @ ..] if what == "decode" => {
            read(file).and_then(|data| decode(&data, out, options))
        }
        _ => Err(
            "usage: hota_list dat <HotA.dat> | lod <HotA.lod> [--names F…] [--scan F…] \
                  | decode <HotA.lod> <OUT.lod> [--names F…] [--scan F…]"
                .to_owned(),
        ),
    };
    match listed {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("hota_list: {e}");
            ExitCode::FAILURE
        }
    }
}
