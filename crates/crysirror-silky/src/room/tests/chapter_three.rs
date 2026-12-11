use super::*;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};

fn path(key: &str) -> Result<PathBuf> {
    std::env::var_os(key)
        .map(PathBuf::from)
        .with_context(|| format!("set {key}"))
}

// Inputs are ordinary action, hotspot, topic and door IDs. 100 closes the hotspot list.
fn apartment_inputs(main: bool) -> Vec<i32> {
    let room_102 = [2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1];
    let room_103 = [
        2, 1, 2, 2, 1, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 100, 2, 1, 2, 2, 1, 1, 1, 2, 100,
        3,
    ];
    let room_201 = [2, 1, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1];
    let room_202 = [2, 1, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 3];
    let mut inputs = vec![3, if main { 2 } else { 5 }];
    let order = if main { [2, 3, 4, 5] } else { [5, 4, 3, 2] };
    for door in order {
        inputs.push(door);
        inputs.extend_from_slice(match door {
            2 => &room_102,
            3 if main => &room_103,
            3 => &[3][..],
            4 => &room_201,
            5 => &room_202,
            _ => unreachable!(),
        });
    }
    inputs.push(if main { 1 } else { 2 });
    inputs
}

#[test]
#[ignore = "requires the installed chapter scripts, voice cues and an earned chapter checkpoint"]
fn installed_third_chapter_routes() -> Result<()> {
    if std::env::var_os("KIMATEN_R30_INPUT").is_some() {
        let inputs = serde_json::from_slice(&fs::read(path("KIMATEN_R30_INPUT")?)?)?;
        return replay(&path("KIMATEN_R30_START")?, inputs, Chapter::Third(None));
    }
    for (key, count) in [("KIMATEN_R30_MAIN", 0), ("KIMATEN_R30_ALT", 3)] {
        replay(
            &path(key)?,
            apartment_inputs(count == 0),
            Chapter::Third(Some(count)),
        )?;
    }
    Ok(())
}

pub(super) enum Chapter {
    Third(Option<u8>),
    Fourth { history: [u8; 4] },
    FourthEffect,
    FourthMap { label: i32, enabled: [bool; 6] },
    FourthPage { module: &'static str, label: i32, pc: usize },
}

pub(super) fn replay(start: &Path, decisions: Vec<i32>, chapter: Chapter) -> Result<()> {
    let fourth = !matches!(chapter, Chapter::Third(_));
    let scripts = path("KIMATEN_SCENE_SCRIPTS")?;
    let cues = path("KIMATEN_ROOM_CUES")?;
    let load = |name: &str| crate::profile::scenarios::installed(name, &scripts);
    let opening = load("01.MES")?;
    let lib = Library::load(Module::parse(
        "LIBLARY.LIB",
        fs::read(scripts.join("LIBLARY.LIB"))?,
    )?)?;
    let voice = |member: &str| {
        let filename = member.strip_prefix("silky/data/").context("bad VO mount")?;
        VoiceTrack::from_bytes(member.to_owned(), &fs::read(cues.join(filename))?)
    };
    let bind = |r: &mut Room| -> Result<()> {
        r.loaded_module = Some(Arc::new(load(&r.scenario)?));
        r.vm.rebind_callers(load)?;
        if let Some(v) = &mut r.voice_track {
            v.bind_source(voice(v.member())?)?;
        }
        r.validate(&opening, &lib)
    };
    let mut room = Room::decode_checkpoint(&fs::read(start)?)?;
    bind(&mut room)?;
    let _trace = crate::mes::machine::trace::capture_from_env()?;
    if let Chapter::Third(Some(count)) = chapter {
        assert_eq!(
            (room.scenario.as_str(), room.label(), room.wait_pc()),
            ("03.MES", Some(1), 0x26d)
        );
        assert_eq!(room.vm.vars.byte(101), count);
    }
    let history = |r: &Room| [101, 3102, 3103, 3104].map(|id| r.vm.vars.byte(id));
    if let Chapter::FourthEffect = chapter {
        assert_eq!((room.scenario.as_str(), room.label(), room.wait_pc()), ("04_02.MES", Some(177), 0x13d8f));
        assert!(room.canvas_effect.is_none());
    }
    if let Chapter::Fourth { history: expected } = chapter {
        assert_eq!(history(&room), expected);
        assert_eq!(
            (room.scenario.as_str(), room.label(), room.wait_pc()),
            ("04.MES", Some(1), 0x233)
        );
    }
    let mut nested = false;
    let mut presented_evidence = false;
    let mut busy_effect_once = true;
    let mut polled_cancel = false;
    let mut inputs = decisions.into_iter();
    let out = if let Chapter::FourthMap { label, .. } | Chapter::FourthPage { label, .. } = chapter {
        assert_eq!((room.scenario.as_str(), room.label(), room.wait_pc()), ("04_02.MES", Some(250), 0x167fe));
        std::env::var_os("KIMATEN_R33_SLOTS").map(|root| PathBuf::from(root)
            .join(format!("{}-map-{label}",start.file_stem().unwrap().to_string_lossy())))
    } else if matches!(chapter, Chapter::FourthEffect) {
        std::env::var_os("KIMATEN_R32_SLOTS")
            .map(|root| PathBuf::from(root).join(start.file_stem().unwrap()))
    } else if fourth {
        std::env::var_os("KIMATEN_R31_SLOTS")
            .map(|root| PathBuf::from(root).join(start.file_stem().unwrap()))
    } else {
        std::env::var_os("KIMATEN_R30_SLOTS").map(PathBuf::from)
    };
    let mut log = None;
    if let Some(dir) = &out {
        fs::create_dir_all(dir)?;
        log = Some(fs::File::create(dir.join("waits.jsonl"))?);
    }
    let mut gained = std::collections::BTreeSet::new();
    let mut pages = 0;
    let mut text_presented = false;
    for tick in 0..85000 {
        for resource in room.gallery_requests.drain(..) {
            gained.insert(resource);
        }
        let menu = matches!(
            room.wait,
            Wait::Navigation { .. } | Wait::Action(_) | Wait::Choice { .. } | Wait::Hotspot { .. }
        );
        if menu || matches!(room.wait, Wait::Message) {
            let label = room.label().context("stable wait without a label")?;
            let inner = !fourth && room.scenario == "03_03_103.MES";
            if inner {
                let ctx = room.vm.context();
                let callers = ctx["scenarios"]
                    .as_array()
                    .context("missing scenario stack")?;
                assert_eq!(callers.len(), 2);
                assert_eq!(callers[0][0], "03_03.MES");
                assert_eq!(callers[1][0], "03_03_B-3.MES");
                nested = true;
            }
            if fourth || menu || inner || out.is_some() || room.scenario == "04.MES" {
                let bytes = room.checkpoint()?;
                if let Some(dir) = &out {
                    let diag = room.diagnostics(&opening, &lib);
                    let wait = diag["wait"].as_str().context("unnamed wait")?;
                    fs::write(
                        dir.join(format!("{tick:05}-{}-{label}-{wait}.cursor", room.scenario)),
                        &bytes,
                    )?;
                    writeln!(
                        log.as_mut().unwrap(),
                        "{}",
                        serde_json::json!({"tick":tick,"room":diag,"gallery":gained})
                    )?;
                }
                let mut restored = Room::decode_checkpoint(&bytes)?;
                bind(&mut restored)?;
                assert_eq!(bytes, restored.checkpoint()?);
                room = restored;
            }
            if let Chapter::FourthEffect = chapter {
                assert_eq!(room.scenario, "04_02.MES");
                if room.wait == Wait::Message {
                    let waves = room.canvas_effect.as_ref().map(|effect| effect.waves);
                    match label {
                        177 | 246..=249 => assert_eq!(waves, None),
                        178..=185 => assert_eq!(waves, Some(false)),
                        186..=245 => assert_eq!(waves, Some(true)),
                        250 => {
                            assert_eq!(waves, None);
                            assert!(room.scene.music.is_none());
                            return Ok(());
                        }
                        _ => bail!("unexpected waiting page {label}"),
                    }
                }
            }
            if let Chapter::FourthPage { module, label: end, pc } = chapter
                && room.scenario == module && room.wait == Wait::Message && label == end
            {
                assert_eq!(room.wait_pc(), pc);
                assert!(inputs.next().is_none());
                assert_eq!(room.vm.context()["scenarios"], serde_json::json!([]));
                if module == "05_BAD1.MES" { assert_eq!(room.vm.vars.byte(3105), 1); }
                return Ok(());
            }
            if let Chapter::FourthMap { label: end, enabled: expected } = chapter
                && label == end && room.scenario == "04_03.MES" && inputs.len() == 0
                && let Wait::Navigation { enabled, .. } = &room.wait {
                assert_eq!(*enabled, expected);
                assert_eq!(room.vm.context()["scenarios"], serde_json::json!([]));
                assert!(text_presented);
                return Ok(());
            }
            if let Chapter::Fourth { history: expected } = chapter {
                if room.scenario == "04_02.MES" && label == 177 && room.wait == Wait::Message {
                    assert_eq!(room.wait_pc(), 0x13d8f);
                    assert_eq!(inputs.len(), 0);
                    assert_eq!(history(&room), expected);
                    assert_eq!(room.vm.context()["scenarios"], serde_json::json!([]));
                    let background = if room.vm.vars.byte(807) == 3 {
                        "silky/layer/BG002_02E.AKB"
                    } else {
                        "silky/layer/BG002_02.AKB"
                    };
                    assert_eq!(room.scene.background, background);
                    assert!(gained.contains(background));
                    return Ok(());
                }
            }
            if !fourth && room.scenario == "04.MES" && room.wait == Wait::Message {
                assert!(inputs.next().is_none() && pages > 0);
                assert_eq!((label, room.wait_pc()), (1, 0x233));
                assert_eq!(room.vm.context()["scenarios"], serde_json::json!([]));
                if let Chapter::Third(Some(count)) = chapter {
                    assert_eq!(room.vm.vars.byte(101), count);
                    assert_eq!(room.vm.vars.byte(3103), u8::from(count == 0));
                    assert_eq!(room.vm.vars.byte(3104), u8::from(count == 3));
                    assert_eq!(presented_evidence, count == 0);
                    assert_eq!(nested, count == 0);
                    assert!(polled_cancel);
                }
                eprintln!("END {} {label} {:#x}", room.scenario, room.wait_pc());
                return Ok(());
            }
            pages += 1;
        }
        let answer = match &mut room.wait {
            Wait::Action(_)
            | Wait::Navigation { .. }
            | Wait::Hotspot { .. }
            | Wait::Choice { .. } => {
                let answer = inputs.next();
                eprintln!(
                    "INPUT {} {} {:#x} {} -> {answer:?}",
                    room.scenario,
                    room.label().unwrap_or(-1),
                    room.wait_pc(),
                    serde_json::to_string(&room.wait)?
                );
                Some(answer.context("missing recorded player input")?)
            }
            Wait::LoadModule(path) => {
                let name = path
                    .strip_prefix("silky/script/")
                    .context("bad story mount")?;
                eprintln!("TRANSFER {} {:#x} {name}", room.scenario, room.vm.pc);
                let module = load(name)?;
                room.module_loaded(&opening, &lib, module)?;
                continue;
            }
            Wait::LoadVoice(path) => {
                let track = voice(path)?;
                room.voice_loaded(&opening, &lib, track)?;
                continue;
            }
            Wait::AutoRead | Wait::CgAnimation | Wait::MovieSetting => {
                Some(i32::from(room.wait != Wait::AutoRead))
            }
            Wait::MovieWait
            | Wait::NoticesActive
            | Wait::VoicePlaying
            | Wait::PollInput(_) => {
                polled_cancel |= matches!(room.wait, Wait::PollInput(0x101));
                Some(0)
            }
            Wait::EffectPlaying(_) => Some(i32::from(std::mem::take(&mut busy_effect_once))),
            Wait::ConfirmDelay { .. } => None,
            Wait::ZoomFlash { step } => {
                *step = 8;
                None
            }
            Wait::Cover { step, steps, .. } => {
                *step = *steps;
                None
            }
            Wait::RevealStrip { step, frames, .. } => {
                *step = *frames;
                None
            }
            Wait::MessageFaceFade { step, steps, .. } => {
                *step = *steps;
                None
            }
            Wait::EvidenceCards(cards) => {
                presented_evidence = true;
                cards.advance(true);
                None
            }
            Wait::TextEffect => {
                assert_eq!(room.scene.music, Some(15));
                assert!(!text_presented && room.checkpoint().is_err());
                room.text_effect.start(42, 0);
                for tick in 1..=255u64 {
                    assert!(room.text_effect.advance((tick * 1000).div_ceil(60)));
                }
                text_presented = true;
                None
            }
            Wait::RuleFlash { step } => {
                *step = 11;
                None
            }
            Wait::CutIn { step, .. } => {
                *step = 8;
                None
            }
            Wait::CgTransition => {
                room.cg
                    .ramp
                    .as_mut()
                    .context("CG transition without ramp")?
                    .advance(true);
                None
            }
            Wait::Surface => {
                if room.surface_tween().is_some() {
                    room.advance_surface(true)?;
                }
                None
            }
            _ => None,
        };
        room.reply(&opening, &lib, answer).with_context(|| {
            format!(
                "{}:{:#x} {:?} {:?}",
                room.scenario,
                room.vm.pc,
                room.label(),
                room.wait
            )
        })?;
    }
    bail!("story did not reach the expected checkpoint within its replay budget")
}
