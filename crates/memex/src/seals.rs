//! The dates the sealer gives entries (docs/design.md § Seals and keys):
//! the memex reads them, and writes none. A text's "now", weekday, month
//! or clock time with no day is read on the day its words were written,
//! the date of the seal of the entry that wrote them (§ Granules of time).

use format::record::{SEALS, Seal};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// The seals' dates read so far, by the sequence number of the entry each
/// seals, and how far the seals file has been read.
#[derive(Default)]
pub struct SealDates {
    dates: HashMap<u64, String>,
    read: u64,
}

impl SealDates {
    /// The date of an entry's seal, ISO 8601 in UTC, if it is sealed: the
    /// seals written since the last call are read first. A line without
    /// its newline is still being written, so it waits; a line that is no
    /// seal is passed over, as the checker, not the memex, judges seals.
    pub fn date(&mut self, dir: &Path, seq: u64) -> Option<&str> {
        if !self.dates.contains_key(&seq) {
            self.read_new(dir);
        }
        self.dates.get(&seq).map(String::as_str)
    }

    fn read_new(&mut self, dir: &Path) {
        let Ok(mut file) = File::open(dir.join(SEALS)) else {
            return;
        };
        let mut text = String::new();
        if file.seek(SeekFrom::Start(self.read)).is_err() || file.read_to_string(&mut text).is_err()
        {
            return;
        }
        let complete = text.rfind('\n').map_or(0, |end| end + 1);
        for line in text[..complete].lines() {
            if let Ok(seal) = Seal::parse(line) {
                self.dates.insert(seal.entry.seq, seal.stamp.date);
            }
        }
        self.read += complete as u64;
    }
}
