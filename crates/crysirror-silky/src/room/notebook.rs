//! Kimaten investigation notebook. The scenario owns acquisition and read flags.
use super::Room;
use anyhow::{Result, ensure};

// Display order in the native notebook at 0x535eb0. The last fourteen flag
// numbers do not follow the order of the article images.
const FLAGS: [usize; 36] = [
    900, 901, 902, 903, 904, 905, 906, 907, 908, 909, 910, 911, 912, 913, 914, 915, 916, 917, 918,
    919, 920, 921, 922, 924, 925, 929, 926, 936, 930, 927, 935, 934, 931, 933, 932, 928,
];
// Native AKB height and initially visible body height at the first acquisition.
const INITIAL_ARTICLES: [(u32, u32); 6] = [
    (991, 276),
    (705, 640),
    (549, 549),
    (705, 482),
    (548, 220),
    (911, 221),
];
pub(crate) const VISIBLE_ROWS: usize = 14;
pub(crate) const BODY_WINDOW: u32 = 523;

pub(crate) struct Notice {
    pub(crate) text: String,
    pub(crate) columns: u32,
    pub(crate) until: u64,
}

pub(crate) fn present_notices(lines: &[String], now: u64) -> Vec<Notice> {
    // The native presenter measures the longest CP932 string in a batch.
    let columns = lines
        .iter()
        .map(|line| encoding_rs::SHIFT_JIS.encode(line).0.len() / 2)
        .max()
        .unwrap_or(0)
        .min(60) as u32;
    lines
        .iter()
        .map(|text| Notice {
            text: text.clone(),
            columns,
            until: now.saturating_add(4000),
        })
        .collect()
}

#[derive(Default)]
pub(crate) struct Notebook {
    pub(crate) first: usize,
    pub(crate) selected: Option<usize>,
    pub(crate) scroll: u32,
    pub(crate) hover: Option<u32>,
}

impl Room {
    pub(crate) fn notebook_acquired(&self) -> bool {
        self.vm.vars.byte(899) != 0
    }

    pub(crate) fn entry_status(&self, row: usize) -> u8 {
        FLAGS.get(row).map_or(0, |&flag| self.vm.vars.byte(flag))
    }
}

impl Notebook {
    pub(crate) fn select(&mut self, room: &mut Room, visible_row: usize) -> Result<()> {
        if !room.notebook_acquired() || visible_row >= VISIBLE_ROWS {
            return Ok(());
        }
        let row = self.first + visible_row;
        if room.entry_status(row) == 0 {
            return Ok(());
        }
        ensure!(
            row < INITIAL_ARTICLES.len(),
            "unreviewed unlocked notebook article {}",
            row + 1
        );
        // Later chapters can splice additional paragraphs into these six articles.
        ensure!(
            room.vm.vars.byte(940 + row) == 0 && (row != 5 || room.vm.vars.byte(985) == 0),
            "unreviewed expanded notebook article {}",
            row + 1
        );
        if self.selected != Some(row) {
            self.scroll = 0;
        }
        self.selected = Some(row);
        room.vm.vars.set_byte(FLAGS[row], 1);
        Ok(())
    }

    pub(crate) fn body(&self) -> Option<(u32, u32)> {
        INITIAL_ARTICLES.get(self.selected?).copied()
    }

    pub(crate) fn list_scroll(&mut self, down: bool) {
        self.first = if down {
            (self.first + 1).min(FLAGS.len() - VISIBLE_ROWS)
        } else {
            self.first.saturating_sub(1)
        };
    }

    pub(crate) fn body_scroll(&mut self, offset: u32) {
        let limit = self
            .body()
            .map_or(0, |(_, height)| height.saturating_sub(BODY_WINDOW));
        self.scroll = offset.min(limit);
    }
}
