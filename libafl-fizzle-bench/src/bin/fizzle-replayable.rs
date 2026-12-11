//! fizzle-replayable --protocol P QUEUE OUT
//!
//! Writes each queue entry of a libafl-fizzle-bench run as AFLNet's
//! replayable format (a native-endian u32 length before each message), so
//! ProFuzzBench's coverage replay (`cov_script` mode 1, `aflnet-replay`) sends
//! the messages one by one, as Fizzle delivered them. Mode 0 sends a whole
//! entry in one send(), one datagram on UDP.
//!
//! An entry is split with the delimiter `--protocol` selects in the fuzzer
//! (the shared `with_protocol_delimiter!` table), the way the fuzzer reads
//! the entry back from disk; bytes the delimiter does not consume are dropped,
//! as they are when the fuzzer loads the entry. Each output keeps its entry's
//! name and modification time: `cov_script` dates coverage rows by mtime.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use clap::Parser;
use netfuzzbench_common::*;

#[derive(Parser)]
struct Opt {
    #[arg(short = 'P', long = "protocol", required = true)]
    protocol: String,
    /// The run's queue directory.
    queue: PathBuf,
    /// The replayable directory to write (created if missing).
    out: PathBuf,
}

fn convert<D: Delimited>(queue: &Path, out: &Path) -> Result<(), String> {
    fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let mut entries: Vec<PathBuf> = fs::read_dir(queue)
        .map_err(|e| format!("cannot read {}: {e}", queue.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && !p.file_name().unwrap().to_string_lossy().starts_with('.'))
        .collect();
    entries.sort();
    let (mut messages, mut bytes, mut dropped, mut empty) = (0usize, 0usize, 0usize, 0usize);
    for entry in &entries {
        let data = fs::read(entry).map_err(|e| format!("cannot read {}: {e}", entry.display()))?;
        let packets = OpaquePacket::<D>::from_stream(&data).unwrap_or_default();
        let mut replayable = Vec::new();
        let mut used = 0;
        for packet in &packets {
            let message = packet.to_bytes();
            used += message.len();
            replayable.extend((message.len() as u32).to_ne_bytes());
            replayable.extend(&message);
        }
        messages += packets.len();
        bytes += data.len();
        dropped += data.len().saturating_sub(used);
        empty += packets.is_empty() as usize;
        let target = out.join(entry.file_name().unwrap());
        fs::write(&target, &replayable).map_err(|e| format!("cannot write {}: {e}", target.display()))?;
        let mtime = fs::metadata(entry)
            .and_then(|m| m.modified())
            .map_err(|e| format!("cannot stat {}: {e}", entry.display()))?;
        fs::File::options()
            .write(true)
            .open(&target)
            .and_then(|f| f.set_modified(mtime))
            .map_err(|e| format!("cannot set the mtime of {}: {e}", target.display()))?;
    }
    if entries.is_empty() {
        return Err(format!("no queue entries in {}", queue.display()));
    }
    eprintln!(
        "fizzle-replayable: {} entries, {} messages, {} of {} bytes not split, {} entries without a message",
        entries.len(), messages, dropped, bytes, empty
    );
    Ok(())
}

fn main() {
    let opt = Opt::parse();
    let result = with_protocol_delimiter!(
        opt.protocol.as_str(),
        convert(&opt.queue, &opt.out),
        Err(format!("unrecognized protocol {}", opt.protocol))
    );
    if let Err(e) = result {
        eprintln!("fizzle-replayable: {e}");
        exit(1);
    }
}
