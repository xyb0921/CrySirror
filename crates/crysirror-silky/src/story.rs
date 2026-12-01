//! Straight-line MES execution profile up to the first room-action dispatch.
use super::profile::{code, dimensions, member, read, verify_bytes};
use anyhow::{Context, Result, ensure};
use crysirror_core::service::ClientStorage;
use encoding_rs::SHIFT_JIS;

/// Label 142 starts the investigation controller and contains no dialogue.
pub const MESSAGES: usize = 142;
pub const APARTMENT_MESSAGES: usize = 28;
const MODULE: &str = "e86a6c1cbc081bf19ccf8092970409b545402b9e17ee0607546fc74906cd6696";

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub background: String,
    pub music: Option<u8>,
    pub portrait: Option<String>,
    pub pose: Option<usize>,
    pub idle: Option<usize>,
    pub face: Option<usize>,
    pub scale: u8,
}
pub struct Page {
    pub scene: Scene,
    pub voice: Option<String>,
    lip_curve: Option<String>,
    pub mouth: Vec<f32>,
    pub effect: Option<String>,
    pub stop_effect: bool,
    pub pc: usize,
    pub text: String,
    pub speaker: Option<String>,
}

pub struct Opening {
    pub cards: Vec<String>,
    pub pages: Vec<Page>,
}

fn string_at<'a>(bytes: &mut &'a [u8]) -> Result<&'a [u8]> {
    let end = bytes
        .iter()
        .take(1024)
        .position(|&c| c == 0)
        .context("unterminated MES text")?;
    let (field, rest) = bytes.split_at(end);
    *bytes = &rest[1..];
    Ok(field)
}

fn decode(bytes: &[u8], compact: bool) -> Result<String> {
    let mut sjis = Vec::with_capacity(bytes.len() * 2);
    let mut iter = bytes.iter().copied();
    while let Some(c) = iter.next() {
        match c {
            0x01..=0x53 if compact => sjis.extend([0x82, 0x9e + c]),
            0x81..=0x9f | 0xe0..=0xfc => {
                let tail = iter.next().context("truncated Shift-JIS pair")?;
                sjis.extend([c, tail]);
            }
            _ => sjis.push(c),
        }
    }
    SHIFT_JIS
        .decode_without_bom_handling_and_without_replacement(&sjis)
        .map(|s| s.into_owned())
        .context("invalid Silky Shift-JIS")
}

#[derive(Clone, Copy, Default)]
struct Instruction<'a> {
    pc: usize,
    op: u8,
    integer: i32,
    string: &'a [u8],
}

fn instruction<'a>(code: &'a [u8], pc: usize, cursor: &mut &'a [u8]) -> Result<Instruction<'a>> {
    let (&op, rest) = cursor.split_first().context("truncated MES instruction")?;
    *cursor = rest;
    let mut ins = Instruction {
        pc,
        op,
        ..Default::default()
    };
    match op {
        10 | 11 | 51 => ins.string = string_at(cursor)?,
        1 | 20 | 21 | 22 | 25 | 26 | 27 | 50 => {
            let (argument, rest) = cursor.split_at_checked(4).context("short MES operand")?;
            ins.integer = i32::from_be_bytes(argument.try_into()?);
            *cursor = rest;
        }
        16 | 28 | 54 => {
            let (&argument, rest) = cursor.split_first().context("short MES byte")?;
            ins.integer = i32::from(argument);
            *cursor = rest;
        }
        _ => {}
    }
    ensure!(pc < code.len(), "MES instruction outside module");
    Ok(ins)
}

fn label_pc(module: &[u8], id: usize) -> Result<usize> {
    let at = 8 + 4 * id;
    Ok(u32::from_le_bytes(
        module
            .get(at..at + 4)
            .context("missing MES label")?
            .try_into()?,
    ) as usize)
}

fn opening_pages(module: &[u8], code: &[u8], start: usize) -> Result<Vec<Page>> {
    let boundary = label_pc(module, MESSAGES)?;
    let mut cursor = code
        .get(start..boundary)
        .context("invalid opening instruction range")?;
    let mut pages = Vec::with_capacity(MESSAGES);
    let mut scene = Scene::default();
    let mut prev = [Instruction::default(); 7];
    let mut next_label = None;
    let mut speaker = None;
    let mut voice = None;
    let mut lip_curve = None;
    let mut effect = None;
    let mut stop_effect = false;
    let mut text = String::new();
    while !cursor.is_empty() {
        let pc = boundary - cursor.len();
        let ins = instruction(code, pc, &mut cursor)?;
        let [value, plane, kind, family, selector, expression, call] = prev;
        let [b, c, d] = [selector, expression, call];
        match ins.op {
            0x19 => {
                ensure!(
                    next_label.is_none()
                        && ins.integer == pages.len() as i32
                        && pc == label_pc(module, pages.len())?,
                    "unexpected opening branch at {pc:#x}"
                );
                next_label = Some(pc);
            }
            0x0a | 0x0b => text.push_str(&decode(ins.string, ins.op == 10)?),
            0x1c if ins.integer == 0 && !text.is_empty() => text.push('\n'),
            0x33 if ins.string.to_ascii_lowercase().ends_with(b".akb") => {
                scene.background = member(code, pc, "layer", ".AKB")?;
            }
            0x33 if ins.string.to_ascii_lowercase().ends_with(b".csv") => {
                lip_curve = Some(member(code, pc, "data", ".CSV")?);
            }
            0x33 if ins.string.first().is_some_and(|c| *c >= 0x80) && next_label.is_some() => {
                speaker = Some(decode(ins.string, false)?);
            }
            0x17 if d.op == 50 && d.integer == 13 && c.op == 50 => {
                scene.music = Some(u8::try_from(c.integer)?);
            }
            0x17 if d.op == 50 && d.integer == 35 && c.op == 51 => {
                scene.portrait = Some(member(code, c.pc, "data", ".PSB")?);
                // ... scale, plane, afternoon model, morning model, library 35.
                ensure!(
                    kind.op == 50 && family.op == 50 && family.integer == 0,
                    "invalid portrait arguments"
                );
                scene.scale = u8::try_from(kind.integer)?;
                scene.pose = None;
                scene.idle = None;
                scene.face = None;
            }
            0x17 if d.op == 50 && matches!(d.integer, 38 | 39) => scene.portrait = None,
            0x18 if call.op == 50
                && call.integer == 29
                && expression.op == 0x34
                && selector.op == 50
                && selector.integer == 30
                && family.op == 50
                && family.integer == 10
                && kind.op == 50
                && plane.op == 50
                && plane.integer == 0
                && value.op == 50 =>
            {
                match kind.integer {
                    13 => scene.idle = usize::try_from(value.integer).ok(),
                    14 => scene.face = usize::try_from(value.integer).ok(),
                    15 => {
                        scene.pose = usize::try_from(value.integer).ok();
                        scene.idle = None;
                    }
                    _ => {}
                }
            }
            0x18 if d.op == 50 && c.op == 50 => match (d.integer, c.integer) {
                (15, 3) => scene.music = None,
                (16, 1) if b.op == 51 => effect = Some(member(code, b.pc, "effect", ".WAV")?),
                (16, 3) => stop_effect = true,
                (18, 5) if b.op == 51 => voice = Some(member(code, b.pc, "voice", ".OGG")?),
                (22, 3) if !text.is_empty() => {
                    ensure!(!scene.background.is_empty(), "opening without a background");
                    pages.push(Page {
                        pc: next_label.take().context("text without label")?,
                        text: std::mem::take(&mut text),
                        speaker: speaker.take(),
                        scene: scene.clone(),
                        voice: voice.take(),
                        lip_curve: lip_curve.take(),
                        mouth: Vec::new(),
                        effect: effect.take(),
                        stop_effect: std::mem::take(&mut stop_effect),
                    });
                }
                _ => {}
            },
            _ => {}
        }
        prev.rotate_left(1);
        prev[6] = ins;
    }
    ensure!(
        pages.len() == MESSAGES && next_label.is_none(),
        "incomplete pre-investigation narration"
    );
    Ok(pages)
}

fn parse_mouth_curve(bytes: &[u8]) -> Result<Vec<f32>> {
    let mut values = Vec::new();
    for token in std::str::from_utf8(bytes)?.trim().split(',') {
        let sample: f32 = token.trim().parse()?;
        ensure!(
            sample.is_finite() && values.len() < 7200,
            "invalid voice curve"
        );
        values.push(sample);
    }
    Ok(values)
}

impl Opening {
    pub fn load(storage: &dyn ClientStorage, main: &[u8]) -> Result<Self> {
        let script = read(storage, &member(main, 0xdb0, "script", ".MES")?, 2 << 20)?;
        verify_bytes(&script, MODULE, "opening MES")?;
        let code = code(&script)?;
        let cards = [0x21d, 0x426, 0x564, 0x7a1]
            .into_iter()
            .map(|pc| member(code, pc, "layer", ".AKB"))
            .collect::<Result<Vec<_>>>()?;
        let background = member(code, 0x91e, "layer", ".AKB")?;
        for asset in cards.iter().chain(std::iter::once(&background)) {
            ensure!(
                dimensions(storage, asset)? == [1280, 720],
                "opening canvas mismatch"
            );
        }
        let mut pages = opening_pages(&script, code, 0x91e)?;
        for page in &mut pages {
            if let Some(path) = page.lip_curve.take() {
                let bytes = read(storage, &path, 128 << 10)?;
                page.mouth = parse_mouth_curve(&bytes)?;
            }
        }
        Ok(Self { cards, pages })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn voice_curve_preserves_signed_samples_and_rejects_invalid_values() {
        assert_eq!(
            parse_mouth_curve(b"+0.0, -1.0, 4.5\r\n").unwrap(),
            [0., -1., 4.5]
        );
        assert!(parse_mouth_curve(b"0,NaN").is_err());
        assert!(parse_mouth_curve(b"0,,3").is_err());
    }

    #[test]
    fn post_message_cues_belong_to_the_following_line() {
        let mut code = Vec::new();
        let mut labels = vec![0; 8];
        let offset =
            |table: &mut Vec<u8>, code: &[u8]| table.extend((code.len() as u32).to_le_bytes());
        let integer = |code: &mut Vec<u8>, n: i32| {
            code.push(50);
            code.extend(n.to_be_bytes());
        };
        code.extend(b"\x33bg.akb\0");
        for i in 0..MESSAGES {
            offset(&mut labels, &code);
            code.push(25);
            code.extend((i as u32).to_be_bytes());
            code.extend(b"\x0bTest\0");
            integer(&mut code, 3);
            integer(&mut code, 22);
            code.push(24);
            if i == 0 {
                code.extend(b"\x33next.akb\0\x33chime.wav\0");
                integer(&mut code, 1);
                integer(&mut code, 16);
                code.push(24);
                integer(&mut code, 7);
                integer(&mut code, 13);
                code.push(23);
                for (kind, index) in [(15, 31), (13, 168)] {
                    for arg in [index, 0, kind, 10, 30] {
                        integer(&mut code, arg);
                    }
                    code.push(0x34);
                    integer(&mut code, 29);
                    code.push(24);
                }
            } else if i == 1 {
                for arg in [2, 0, 15, 10, 30] {
                    integer(&mut code, arg);
                }
                code.push(0x34);
                integer(&mut code, 29);
                code.push(24);
            }
        }
        offset(&mut labels, &code);
        let pages = opening_pages(&labels, &code, 0).unwrap();
        assert_eq!(pages[0].scene.background, "silky/layer/BG.AKB");
        assert!(pages[0].effect.is_none());
        assert_eq!(pages[1].effect.as_deref(), Some("silky/effect/CHIME.WAV"));
        assert_eq!(pages[1].scene.background, "silky/layer/NEXT.AKB");
        assert_eq!(pages[1].scene.music, Some(7));
        assert_eq!(
            (pages[1].scene.pose, pages[1].scene.idle),
            (Some(31), Some(168))
        );
        assert_eq!((pages[2].scene.pose, pages[2].scene.idle), (Some(2), None));
        assert!(pages[2].effect.is_none());
        assert_eq!(pages[2].scene.music, Some(7));
    }
    #[test]
    fn compact_kana_does_not_expand_a_double_byte_trail() {
        assert_eq!(
            decode(&[0x28, 2, 0x4b, 0x81, 0x41], true).unwrap(),
            "とある、"
        );
        assert_eq!(decode(b"ABC", false).unwrap(), "ABC");
        assert!(decode(&[0x82], true).is_err());
    }
}
