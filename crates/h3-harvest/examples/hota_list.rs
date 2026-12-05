//! Lists HotA's archives as the hota lane's tools do (E34 M2 T2a1), so that the Rust readers
//! ([`h3_harvest::hota`]) can be compared with them line for line on the user's installation:
//!
//! ```text
//! cargo run -p h3-harvest --example hota_list -- dat <HotA.dat>  # = hota_dat.py list
//! cargo run -p h3-harvest --example hota_list -- lod <HotA.lod>  # = hota_lod.py list, columns 1-5
//! ```
//!
//! `dat` prints one line per entry: index, key, path, the record's size (`-` without one), the
//! strings' sizes and the numbers. `lod` prints the header, then one line per entry: index, hash,
//! size, compressed size and the content's kind; the names (the tool's sixth column) are T2a2's.
//! Only sizes and numbers are printed, never the files' text. The files are only read.

use std::process::ExitCode;

use h3_harvest::hota::{dat, latin1, lod};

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

fn list_lod(data: &[u8]) -> Result<String, String> {
    let archive = lod::HashedLod::parse(data).map_err(|e| e.to_string())?;
    let mut out = format!(
        "# kind {}, {} entries, key 0x{:08X}\n",
        archive.kind(),
        archive.entries().len(),
        archive.key()
    );
    for (i, e) in archive.entries().iter().enumerate() {
        let bytes = archive.read(e).map_err(|err| format!("entry {i}: {err}"))?;
        out += &format!(
            "{i}\t{:08x}\t{}\t{}\t{}\n",
            e.hash,
            e.size,
            e.compressed_size,
            lod::sniff(&bytes).extension()
        );
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let listed = match args.as_slice() {
        [what, file] if what == "dat" || what == "lod" => std::fs::read(file)
            .map_err(|e| format!("{file}: {e}"))
            .and_then(|data| {
                if what == "dat" {
                    list_dat(&data)
                } else {
                    list_lod(&data)
                }
            }),
        _ => Err("usage: hota_list dat <HotA.dat> | lod <HotA.lod>".to_owned()),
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
