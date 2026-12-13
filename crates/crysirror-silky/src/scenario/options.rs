//! Fuyukuru 1.01 SYSTEM / SOUND. Retain the shared text clock, volume law and
//! settings bank. The extra speaker strips belong to this title's save only.
#[cfg(test)]
mod tests;
use super::*;
use crate::{settings::Settings, sound::Mixer};
use serde::{Deserialize, Serialize};

pub(super) fn defaults() -> Settings {
    let mut s = Settings::default();
    s.volume[..4].copy_from_slice(&[100, 70, 90, 100]);
    s.auto_voice_wait = false;
    s
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Speakers {
    pub volume: [u8; 10],
    enabled: [bool; 10],
}
impl Speakers {
    pub(super) fn is_default(&self) -> bool {
        *self == Self::default()
    }
}
impl Default for Speakers {
    fn default() -> Self {
        Self {
            volume: [100, 95, 90, 100, 100, 90, 90, 90, 90, 100],
            enabled: [true; 10],
        }
    }
}

impl Mixer for Data {
    fn actor(&self, path: &str) -> usize {
        // The sound page puts I before H. Select by recording, since aliases
        // and undisclosed speakers can have the same displayed name.
        let file = path.rsplit('/').next().unwrap_or_default().as_bytes();
        match file {
            [b'V', key, b'0'..=b'9', ..] => b"ABCDEFGIH".iter().position(|c| c == key).unwrap_or(9),
            _ => 9,
        }
    }
    fn gain(&self, channel: usize, actor: usize) -> f32 {
        if channel == 1 {
            self.settings.bus_gain(
                3,
                Some((self.speakers.volume[actor], self.speakers.enabled[actor])),
            )
        } else {
            self.settings.gain(channel, 0)
        }
    }
}

const WHITE: [u8; 4] = [255; 4];
const INK: [u8; 4] = [28, 60, 110, 255];
const BLUE: [u8; 4] = [18, 113, 174, 255];
const SELECT: [u8; 4] = [207, 239, 253, 255];
const FULL: [u32; 4] = [0, 0, 1280, 720];
const YES: [u32; 4] = [400, 370, 220, 66];
const NO: [u32; 4] = [660, 370, 220, 66];
const SIDE: [[u32; 4]; 4] = [
    [1036, 144, 216, 72],
    [1036, 236, 216, 72],
    [1036, 435, 216, 72],
    [1036, 606, 216, 78],
];
const SYSTEM: [&str; 10] = [
    "文字表示速度",
    "オート速度",
    "ＢＧＭ",
    "音声全体",
    "効果音",
    "ムービー（次の新規開始から）",
    "文字を徐々に表示",
    "句読点で待つ",
    "既読のみ早送り（Ctrl）",
    "音声後も読了時間を待つ",
];
const SOUND: [&str; 15] = [
    "マスター",
    "ＢＧＭ",
    "効果音",
    "音声全体",
    "クリック時に音声停止",
    "夕陽",
    "しほん",
    "水名",
    "宇賀島",
    "ベルリン",
    "星都",
    "菊間",
    "月角島",
    "熾火",
    "その他",
];

#[derive(Default)]
pub(super) struct Panel {
    sound: bool,
    row: usize,
    drag: Option<usize>,
    reset: bool,
    yes: bool,
    pointer: Option<[i32; 2]>,
}

#[derive(Clone, Copy)]
enum Control {
    Speed,
    Auto,
    Bus(usize),
    Speaker(usize),
    Movie,
    Text,
    Pause,
    Read,
    Wait,
    Stop,
}
use Control::*;
impl Control {
    fn value(self, d: &Data) -> (Option<u8>, bool) {
        let s = &d.settings;
        match self {
            Speed => (Some(s.speed), s.progressive),
            Auto => (Some(s.auto_speed), true),
            Bus(i) => (Some(s.volume[i]), s.audible[i]),
            Speaker(i) => (Some(d.speakers.volume[i]), d.speakers.enabled[i]),
            Movie => (None, s.movies),
            Text => (None, s.progressive),
            Pause => (None, s.punctuation),
            Read => (None, s.read_only_skip),
            Wait => (None, s.auto_voice_wait),
            Stop => (None, s.stop_voice),
        }
    }
    fn set(self, d: &mut Data, pct: Option<u8>) {
        let s = &mut d.settings;
        if let Some(p) = pct {
            match self {
                Speed => {
                    s.speed = p;
                    s.progressive = true;
                }
                Auto => s.auto_speed = p,
                Bus(i) => s.volume[i] = p,
                Speaker(i) => d.speakers.volume[i] = p,
                _ => {}
            }
        } else {
            let flag = match self {
                Speed | Text => &mut s.progressive,
                Auto => return,
                Bus(i) => &mut s.audible[i],
                Speaker(i) => &mut d.speakers.enabled[i],
                Movie => &mut s.movies,
                Pause => &mut s.punctuation,
                Read => &mut s.read_only_skip,
                Wait => &mut s.auto_voice_wait,
                Stop => &mut s.stop_voice,
            };
            *flag = !*flag;
        }
    }
}

impl Panel {
    fn labels(&self) -> &'static [&'static str] {
        if self.sound { &SOUND } else { &SYSTEM }
    }
    fn control(&self, i: usize) -> Control {
        if self.sound {
            match i {
                0..=3 => Bus(i),
                4 => Stop,
                _ => Speaker(i - 5),
            }
        } else {
            [
                Speed,
                Auto,
                Bus(1),
                Bus(3),
                Bus(2),
                Movie,
                Text,
                Pause,
                Read,
                Wait,
            ][i]
        }
    }
    fn rect(&self, i: usize) -> [u32; 4] {
        if self.sound {
            [18, 68 + 42 * i as u32, 992, 39]
        } else if i < 7 {
            [18, 77 + 82 * i as u32, 992, 72]
        } else {
            [18 + 332 * (i as u32 - 7), 652, 327, 56]
        }
    }
    fn point(&mut self, i: InputFrame) -> bool {
        let p = Some([i.pointer_x, i.pointer_y]);
        let moved = self.pointer != p;
        self.pointer = p;
        moved || i.buttons_pressed & buttons::MOUSE_LEFT != 0
    }
    fn confirm(&mut self, i: InputFrame, cancel: bool) -> Option<bool> {
        let p = i.buttons_pressed;
        if cancel {
            return Some(false);
        }
        if self.point(i) {
            self.yes = display::inside(i, YES);
            if p & buttons::MOUSE_LEFT != 0 && (self.yes || display::inside(i, NO)) {
                return Some(self.yes);
            }
        }
        if p & buttons::LEFT != 0 {
            self.yes = true
        }
        if p & buttons::RIGHT != 0 {
            self.yes = false
        }
        (p & (buttons::ENTER | buttons::SPACE) != 0).then_some(self.yes)
    }
    // True closes the page. Pointer motion never activates a control.
    fn edit(&mut self, d: &mut Data, i: InputFrame, cancel: bool) -> bool {
        if self.reset {
            if let Some(yes) = self.confirm(i, cancel) {
                if yes {
                    d.settings = defaults();
                    d.speakers = Speakers::default();
                }
                self.reset = false;
                self.yes = false;
            }
            return false;
        }
        if cancel {
            return true;
        }
        let p = i.buttons_pressed;
        let click = p & buttons::MOUSE_LEFT != 0;
        let count = self.labels().len();
        let hit = (0..count)
            .find(|&k| display::inside(i, self.rect(k)))
            .or_else(|| {
                SIDE.iter()
                    .position(|&r| display::inside(i, r))
                    .map(|k| count + k)
            });
        if self.point(i)
            && let Some(k) = hit
        {
            self.row = k
        }
        if i.buttons_down & buttons::MOUSE_LEFT == 0 || click {
            self.drag = None
        }
        if p & (buttons::UP | buttons::WHEEL_UP) != 0 {
            self.row = (self.row + count + 3) % (count + 4)
        }
        if p & (buttons::DOWN | buttons::WHEEL_DOWN) != 0 {
            self.row = (self.row + 1) % (count + 4)
        }
        let select = p & (buttons::ENTER | buttons::SPACE) != 0 || click && hit.is_some();
        let k = self.drag.unwrap_or(self.row);
        if k >= count {
            if select {
                match k - count {
                    0 | 1 => {
                        self.sound = k != count;
                        self.row = 0;
                    }
                    2 => {
                        self.reset = true;
                        self.yes = false;
                    }
                    _ => return true,
                }
            }
            return false;
        }
        let c = self.control(k);
        if let (Some(level), _) = c.value(d) {
            if self.drag.is_some() || click && hit == Some(k) && (409..=917).contains(&i.pointer_x)
            {
                self.drag = Some(k);
                self.row = k;
                c.set(
                    d,
                    Some(((i.pointer_x.clamp(420, 910) - 420) * 100 / 490) as u8),
                );
            } else if p & buttons::LEFT != 0 {
                c.set(d, Some(level.saturating_sub(5)))
            } else if p & buttons::RIGHT != 0 {
                c.set(d, Some((level + 5).min(100)))
            } else if select && (!click || i.pointer_x >= 921) {
                c.set(d, None)
            }
        } else if select || p & (buttons::LEFT | buttons::RIGHT) != 0 {
            c.set(d, None)
        }
        false
    }

    fn draw(&self, v: &mut View, d: &Data) {
        v.panel(100, FULL, [229, 249, 255, 255]);
        v.panel(101, [0, 0, 1280, 59], BLUE);
        v.text(
            102,
            [32, 10, 500, 44],
            30,
            WHITE,
            if self.sound {
                "SOUND   サウンド"
            } else {
                "SYSTEM   環境設定"
            },
        );
        v.text(
            103,
            [575, 18, 684, 35],
            19,
            WHITE,
            "↑↓ 選択    ←→ 調整    Enter 決定    Esc 保存して戻る",
        );
        for (i, label) in self.labels().iter().enumerate() {
            let id = 110 + 5 * i as u32;
            let r = self.rect(i);
            let [x, y, w, h] = r;
            let c = self.control(i);
            let (level, on) = c.value(d);
            let color = if self.row == i { SELECT } else { WHITE };
            v.panel(id, r, color);
            let short = w < 500;
            let top = y + h / 2 - 14;
            v.text(
                id + 1,
                [x + 10, top + 2, w - 90, 32],
                if short { 18 } else { 22 },
                INK,
                label,
            );
            if let Some(p) = level {
                v.text(id + 2, [326, top + 2, 84, 32], 21, INK, &format!("{p}%"));
                v.panel(id + 3, [420, y + h / 2 - 5, 490, 10], [196, 213, 230, 255]);
                v.panel(
                    id + 4,
                    [420, y + h / 2 - 7, (490 * p as u32 / 100).max(2), 14],
                    if on { BLUE } else { INK },
                );
            }
            if !matches!(c, Auto) {
                v.text(
                    300 + i as u32,
                    [x + w - 75, top + 2, 72, 33],
                    21,
                    if on { BLUE } else { [156, 80, 116, 255] },
                    if on { "ON" } else { "OFF" },
                );
            }
        }
        for (k, (r, title)) in SIDE
            .into_iter()
            .zip(["SYSTEM", "SOUND", "初期設定", "戻る"])
            .enumerate()
        {
            let id = 190 + 2 * k as u32;
            let active = self.row == self.labels().len() + k;
            v.panel(
                id,
                r,
                if active {
                    INK
                } else if k == usize::from(self.sound) {
                    BLUE
                } else {
                    [146, 195, 224, 255]
                },
            );
            v.text(
                id + 1,
                [r[0] + 44, r[1] + 21, 165, 40],
                25,
                if active || k == usize::from(self.sound) {
                    WHITE
                } else {
                    INK
                },
                title,
            );
        }
    }
}
impl Session {
    pub(super) fn preferences_input(
        &mut self,
        h: &mut dyn HostServices,
        pool: &TaskPool,
        i: InputFrame,
        cancel: bool,
        m: Menu,
    ) -> Result<()> {
        if m == Menu::Settings {
            if self.preferences.edit(&mut self.data, i, cancel) {
                self.preferences = Panel::default();
                self.menu = None;
                self.store(h, pool, None)?;
            }
        } else if let Some(yes) = self.preferences.confirm(i, cancel) {
            self.preferences = Panel::default();
            if !yes {
                self.menu = None;
            } else if m == Menu::Return && self.gallery.recall.is_some() {
                self.finish_recall(h, false)?;
            } else if m == Menu::Exit {
                self.write(h, pool, self.data.clone(), Write::Exit)?;
            } else {
                self.store(h, pool, None)?;
                self.restart(h)?;
            }
        }
        Ok(())
    }
    pub(super) fn preferences_view(&self, v: &mut View, m: Menu) {
        if m == Menu::Settings {
            self.preferences.draw(v, &self.data);
            if !self.preferences.reset {
                return;
            }
        }
        let prompt = match m {
            Menu::Settings => "設定を初期状態に戻しますか？",
            Menu::Return if self.gallery.recall.is_some() => "回想選択に戻りますか？",
            Menu::Return => "タイトルに戻りますか？",
            _ => "ゲームを終了しますか？",
        };
        v.panel(320, FULL, [6, 18, 47, 137]);
        v.panel(321, [305, 246, 670, 230], WHITE);
        v.panel(322, [305, 246, 670, 90], BLUE);
        v.text(323, [398, 272, 530, 52], 28, WHITE, prompt);
        for (id, r, label, yes) in [(324, YES, "YES", true), (326, NO, "NO", false)] {
            v.panel(
                id,
                r,
                if self.preferences.yes == yes {
                    BLUE
                } else {
                    [149, 188, 222, 255]
                },
            );
            v.text(id + 1, [r[0] + 85, 389, 104, 41], 26, WHITE, label);
        }
    }
}
