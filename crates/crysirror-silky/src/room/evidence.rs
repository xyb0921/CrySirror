//! Group 47 presents one or two evidence items from the game's investigation atlas.
use serde::{Deserialize, Serialize};

const FADE: u8 = 12;
const HOLD: u8 = 128;
const END: u8 = 2 * FADE + HOLD;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EvidenceCards {
    first: u8,
    second: Option<u8>,
    step: u8,
}

impl EvidenceCards {
    pub(super) fn new(first: u8, second: Option<u8>) -> Self {
        Self {
            first,
            second,
            step: 0,
        }
    }

    pub(crate) fn advance(&mut self, skip: bool) {
        self.step = if skip {
            END
        } else {
            self.step.saturating_add(1).min(END)
        };
    }

    pub(crate) fn finished(self) -> bool {
        self.step == END
    }

    pub(crate) fn opacity(self) -> u8 {
        let ticks = self.step.min(END.saturating_sub(self.step)).min(FADE);
        (u16::from(ticks) * 255 / u16::from(FADE)) as u8
    }

    pub(crate) fn tiles(self) -> impl Iterator<Item = (u32, [u32; 2])> {
        let left = if self.second.is_some() { 210 } else { 435 };
        std::iter::once((left, self.first))
            .chain(self.second.map(|index| (640, index)))
            .map(|(x, index)| {
                let i = u32::from(index);
                (x, [410 * (i % 3), 624 + 410 * (i / 3)])
            })
    }
}
