use crate::heap_watch::ranges::after_skip_ask_text;
use crate::heap_watch::watched_name;

/// The first change of one watched range since the snapshot window began.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotChange {
    pub slot: usize,
    pub address: u64,
    pub ms_after_skip_ask: Option<u64>,
    pub old: Option<Vec<u8>>,
    pub new: Option<Vec<u8>>,
}

/// The bytes each watched range held when the window began, and the first change of each; an
/// unreadable range reads as `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SnapshotWatch {
    baselines: Vec<(usize, u64, Option<Vec<u8>>)>,
    changes: Vec<SnapshotChange>,
}

impl SnapshotWatch {
    pub const fn new() -> Self {
        Self {
            baselines: Vec::new(),
            changes: Vec::new(),
        }
    }

    pub fn restart(&mut self) {
        self.baselines.clear();
        self.changes.clear();
    }

    /// Notes what range `slot` at `address` holds now; returns its first change in this window.
    pub fn observe(
        &mut self,
        slot: usize,
        address: u64,
        bytes: Option<&[u8]>,
        ms_after_skip_ask: Option<u64>,
    ) -> Option<SnapshotChange> {
        let now = bytes.map(<[u8]>::to_vec);
        let Some((_, baseline_address, baseline)) =
            self.baselines.iter().find(|(known, _, _)| *known == slot)
        else {
            self.baselines.push((slot, address, now));
            return None;
        };
        let changed_already = self.changes.iter().any(|change| change.slot == slot);
        if changed_already || *baseline_address != address || *baseline == now {
            return None;
        }
        let change = SnapshotChange {
            slot,
            address,
            ms_after_skip_ask,
            old: baseline.clone(),
            new: now,
        };
        self.changes.push(change.clone());
        Some(change)
    }

    pub fn history_lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self
            .baselines
            .iter()
            .map(|(slot, address, bytes)| {
                format!(
                    "snapshot: {} 0x{address:X} held {} at the skip ask",
                    watched_name(*slot),
                    bytes_text(bytes.as_deref())
                )
            })
            .collect();
        lines.extend(self.changes.iter().map(snapshot_change_line));
        if self.changes.is_empty() && !self.baselines.is_empty() {
            lines.push(String::from("snapshot: no watched range changed"));
        }
        lines
    }
}

pub fn snapshot_change_line(change: &SnapshotChange) -> String {
    format!(
        "snapshot: {} 0x{:X} first changed {}: old {} new {}",
        watched_name(change.slot),
        change.address,
        after_skip_ask_text(change.ms_after_skip_ask),
        bytes_text(change.old.as_deref()),
        bytes_text(change.new.as_deref())
    )
}

fn bytes_text(bytes: Option<&[u8]>) -> String {
    let Some(bytes) = bytes else {
        return String::from("unreadable");
    };
    let words: Vec<String> = bytes
        .chunks(8)
        .map(|chunk| {
            let mut word = [0_u8; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            format!("{:016X}", u64::from_le_bytes(word))
        })
        .collect();
    format!("[{}]", words.join(" "))
}
