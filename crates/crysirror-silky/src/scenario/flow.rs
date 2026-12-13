//! MES controls startup, title dispatch and module transfers. The host only
//! resumes a suspended service after publishing its result.
use crate::{
    mes::{
        Module,
        machine::{Event, Library, Machine, Value},
    },
    profile::{self, fuyukuru as spec},
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(super) struct Scripts {
    modules: BTreeMap<String, Module>,
    empty: Library,
    library: Library,
}

impl Scripts {
    pub fn load(mut read: impl FnMut(&str) -> Result<Vec<u8>>) -> Result<Self> {
        let mut modules = BTreeMap::new();
        for (name, _) in spec::MODULES {
            modules.insert(name.to_string(), spec::module(name, read(name)?)?);
        }
        let library = Library::load(modules.remove("LIBLARY.LIB").context("missing library")?)?;
        Ok(Self {
            modules,
            library,
            empty: Library::unregistered(),
        })
    }
    fn get(&self, name: &str) -> Result<&Module> {
        self.modules
            .get(name)
            .with_context(|| format!("unreviewed scenario {name}"))
    }
}

#[derive(Default, Serialize, Deserialize, Debug, PartialEq, Eq, Clone)]
pub(super) struct Picture {
    pub path: String,
    pub offset: [i32; 2],
    pub zoom: u32,
}

#[derive(Debug, PartialEq)]
pub(super) enum Command {
    Frame,
    Delay(u32),
    Music(String),
    Fade(usize, u32),
    Effect(u8, String),
    EffectBusy(u8),
    Poll(u16),
    Open(String),
    Movie,
    Close,
    Cover {
        steps: u32,
        reveal: bool,
        rule: Option<u16>,
    },
    Blend(u32),
    Title,
    Message,
    Boundary,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Flow {
    pub vm: Machine,
    pub module: String,
    registered: bool,
    channels: [u8; 4],
    surfaces: u8,
    pub bg: Picture,
    pub previous: Option<Picture>,
    staged: Option<Picture>,
    pub title_alt: Option<String>,
    pub covered: bool,
    pub music: Option<String>,
    pub speaker: String,
    pub text: String,
    pub voice: Option<String>,
    body: Option<String>,
    face: Option<String>,
    pub portrait: Option<[String; 2]>,
    acknowledged: bool,
    pub movies: bool,
    pub results: Vec<i32>,
    pub pages: u32,
}

impl Flow {
    pub fn new(seed: u32, movies: bool) -> Self {
        Self {
            vm: Machine::bootstrap(seed),
            module: "START.MES".into(),
            registered: false,
            channels: [0; 4],
            surfaces: 0,
            bg: Picture::default(),
            previous: None,
            staged: None,
            title_alt: None,
            covered: false,
            music: None,
            speaker: String::new(),
            text: String::new(),
            voice: None,
            body: None,
            face: None,
            portrait: None,
            acknowledged: false,
            movies,
            results: vec![],
            pages: 0,
        }
    }
    pub fn reply(&mut self, result: Option<i32>) -> Result<()> {
        self.vm
            .complete(self.vm.arguments().len(), result.map(Value::Int))
    }
    pub fn turn(&mut self) -> Result<()> {
        self.acknowledged = true;
        self.clear();
        self.reply(None)
    }
    fn clear(&mut self) {
        self.text.clear();
        self.voice = None;
        self.speaker.clear();
    }
    pub fn movie_result(&mut self, outcome: i32) -> Result<()> {
        ensure!(
            matches!(outcome, 0 | 1) && self.results.len() < 8,
            "invalid movie result"
        );
        self.results.push(outcome);
        self.reply(Some(outcome))
    }
    pub fn drive(&mut self, scripts: &Scripts) -> Result<Command> {
        use Command::*;
        use Value::{Bytes, Int};
        let mut budget = 50_000;
        loop {
            let m = scripts.get(&self.module)?;
            let library = if self.registered {
                &scripts.library
            } else {
                &scripts.empty
            };
            let id = match self.vm.run(m, library, &mut budget)? {
                Event::Text { bytes, compact } => {
                    self.text.push_str(&crate::story::decode(bytes, compact)?);
                    ensure!(self.text.len() <= 4096, "message too long");
                    continue;
                }
                Event::Newline(0) => {
                    self.text.push('\n');
                    continue;
                }
                e @ (Event::End | Event::Newline(_)) => {
                    bail!("{}:{:#x}: unexpected {e:?}", self.module, self.vm.pc)
                }
                Event::System(id) => id,
            };
            let mut result = None;
            let a = self.vm.arguments();
            match (id, a) {
                (21, [Bytes(lib), Int(2)])
                    if !self.registered && lib.eq_ignore_ascii_case(b"LIBLARY.LIB") =>
                {
                    ensure!(
                        self.surfaces == 255 && self.channels == [1, 5, 4, 3],
                        "incomplete host setup"
                    );
                    self.registered = true;
                }
                (21, [Bytes(name), Int(0)]) if self.registered => {
                    let next = scripts.get(&std::str::from_utf8(name)?.to_ascii_uppercase())?;
                    self.vm.transfer(next)?;
                    self.module = next.name().to_owned();
                    continue;
                }
                (14, [Int(100), Int(25000), Int(300), Int(4096), Int(0)]) if !self.registered => {
                    self.vm.vars = Default::default();
                }
                (14, [Int(n), Int(start), Int(0), Int(3)]) if *n >= 0 && *start >= 0 => {
                    self.vm.vars.clear_bytes(*start as usize, *n as usize)?;
                }
                (14, [Int(1), Int(slot @ (53 | 56 | 57)), Int(0), Int(6)]) => {
                    self.vm.vars.set_global_int(*slot as usize, 0);
                }
                (14, [Int(0), Int(1000), Int(0), Int(14)]) => self.vm.vars.clear_secondary(),
                (14, [Int(0), Int(11)]) => self.clear(),
                (15..=18, [Int(n @ 1..=5), Int(0)]) if !self.registered => {
                    self.channels[(id - 15) as usize] = *n as u8
                }
                (
                    19,
                    [
                        Int(0 | 1),
                        Int(-1 | 0 | 12),
                        Int(720 | 1440 | 4048),
                        Int(1280 | 2048),
                        Int(slot @ 0..=7),
                        Int(0),
                    ],
                ) if !self.registered => {
                    self.surfaces |= 1 << slot;
                }
                // Fixed canvas, font metrics and presenter capacity are profile
                // constants. Reject other allocations instead of ignoring them.
                (10, [Int(28), Int(28), Int(0)] | [Int(12), Int(12), Int(1)])
                | (19, [Int(0), Int(2)])
                | (22, [Int(497), Int(0)] | [Int(1)])
                | (24, [Int(60000), Int(0)] | [Int(2)])
                | (26, [Int(2 | 3)] | [Int(0), Int(4)]) => {}
                (2, [Int(1)] | [Int(0 | 1), Int(2)]) => return Ok(Frame),
                (2, [Int(_), Int(0), Int(3)]) if self.acknowledged => {
                    self.acknowledged = false;
                    result = Some(0);
                }
                (25, [Int(0), Bytes(key), Int(1)])
                    if matches!(
                        &key[..],
                        b"/Config/OneMes" | b"/Config/AutoRead" | b"/Config/SceneSkip"
                    ) => {}
                (25, [Int(_), Bytes(key), Int(0)]) => {
                    result = Some(match &key[..] {
                        b"/Config/Movie/Play" => i32::from(self.movies),
                        b"/Language" | b"/Config/SceneSkip" | b"/Config/AutoRead"
                        | b"/Config/OneMes" => 0,
                        _ => bail!("unknown configuration at {:#x}", self.vm.pc),
                    })
                }
                (26, [Int(ms @ 0..=60000), Int(0)]) => return Ok(Delay(*ms as u32)),
                (26, [Int(key @ 0x100..=0x103), Int(1)]) => return Ok(Poll(*key as u16)),
                (15, [Int(0), Bytes(file), Int(1)]) => {
                    let path = profile::resource_name(file, "music", ".WAV")?;
                    self.music = Some(path.clone());
                    return Ok(Music(path));
                }
                (15, [Int(0), Int(steps @ 0..=255), Int(3)]) => {
                    self.music = None;
                    return Ok(Fade(0, *steps as u32));
                }
                (16, [Int(lane @ 0..=4), Bytes(file), Int(1)]) => {
                    return Ok(Effect(
                        *lane as u8,
                        profile::resource_name(file, "effect", ".WAV")?,
                    ));
                }
                (16, [Int(lane @ 0..=4), Int(7)]) => return Ok(EffectBusy(*lane as u8)),
                (16, [Int(lane @ 0..=4), Int(steps @ 0..=255), Int(3)]) => {
                    return Ok(Fade(2 + *lane as usize, *steps as u32));
                }
                (18, [Int(0), Bytes(file), Int(5)]) => {
                    self.voice = Some(profile::resource_name(file, "voice", ".OGG")?)
                }
                (18, [Int(0), Int(2)]) => {
                    self.voice = None;
                    return Ok(Fade(1, 0));
                }
                (18, [Int(0), Int(steps @ 0..=255), Int(3)]) => {
                    self.voice = None;
                    return Ok(Fade(1, *steps as u32));
                }
                (18, [Int(1 | 2), Int(32), Int(3)]) if self.vm.label.is_none() => {} // idle auxiliary lanes
                (23, [Bytes(file), Int(0)]) => {
                    return Ok(Open(profile::resource_name(file, "movie", ".VSD")?));
                }
                (23, [Int(3)]) => return Ok(Movie),
                (23, [Int(2)]) => return Ok(Close),
                (20, [Int(4)]) => result = Some(i32::from(self.covered)),
                (20, [Int(n @ 1..=255), Int(0), Int(0)]) => {
                    return Ok(Cover {
                        steps: *n as u32,
                        reveal: false,
                        rule: None,
                    });
                }
                (20, [Int(n @ 1..=255), Int(1)]) => {
                    return Ok(Cover {
                        steps: *n as u32,
                        reveal: true,
                        rule: None,
                    });
                }
                (20, [Int(n @ 2..=255), Int(18), Int(0), Int(2)]) => {
                    return Ok(Cover {
                        steps: *n as u32,
                        reveal: false,
                        rule: Some(18),
                    });
                }
                (20, [Int(n @ 2..=255), Int(18), Int(3)]) => {
                    return Ok(Cover {
                        steps: *n as u32,
                        reveal: true,
                        rule: Some(18),
                    });
                }
                (19, [Int(3), Bytes(file), Int(1)]) => {
                    self.title_alt = Some(profile::resource_name(file, "layer", ".AKB")?)
                }
                (
                    19,
                    [
                        Int(1),
                        Int(2),
                        Int(0),
                        Int(0),
                        Int(0 | 6),
                        Int(720),
                        Int(1280),
                        Int(0),
                        Int(0),
                        Int(3),
                    ],
                ) => {
                    self.previous =
                        (!self.bg.path.is_empty() && !self.covered).then(|| self.bg.clone());
                    if self.covered
                        && let Some(staged) = self.staged.take()
                    {
                        self.bg = staged;
                    }
                }
                (29, [Bytes(file), Int(0), Int(12)]) => {
                    self.staged = Some(Picture {
                        path: profile::resource_name(file, "layer", ".AKB")?,
                        offset: [0; 2],
                        zoom: 100,
                    });
                }
                (29, [Int(y @ -720..=720), Int(x @ -1280..=1280), Int(4), Int(12)]) => {
                    self.staged.get_or_insert_with(|| self.bg.clone()).offset = [*x, *y];
                }
                (29, [Int(z @ 100..=200), Int(5), Int(12)]) => {
                    self.staged.get_or_insert_with(|| self.bg.clone()).zoom = *z as u32;
                }
                (29, [Int(11), Int(12)]) if self.staged.is_some() || !self.bg.path.is_empty() => {}
                (29, [Int(2), Int(12)]) => {
                    if let Some(picture) = self.staged.take() {
                        self.bg = picture;
                    }
                    ensure!(!self.bg.path.is_empty(), "empty background publish");
                }
                (29, [Int(n @ 1..=255), Int(3), Int(12)]) => {
                    if let Some(staged) = self.staged.take() {
                        self.bg = staged;
                    }
                    if self.previous.is_some() && !self.covered {
                        return Ok(Blend(*n as u32));
                    }
                    self.previous = None;
                }
                (29, [Bytes(file), Int(6), Int(10)]) => {
                    self.body = Some(profile::resource_name(file, "layer", ".AKB")?)
                }
                (29, [Bytes(file), Int(7), Int(10)]) => {
                    self.face = Some(profile::resource_name(file, "layer", ".AKB")?)
                }
                (29, [Int(9), Int(10)]) => {
                    self.portrait = Some([
                        self.body.clone().context("missing body")?,
                        self.face.clone().context("missing face")?,
                    ])
                }
                (29, [Int(11 | 14), Int(10)]) => {
                    self.body = None;
                    self.face = None;
                    self.portrait = None;
                }
                (29, [Bytes(name), Int(11)]) => self.speaker = crate::story::decode(name, false)?,
                (22, [Int(2)]) | (29, [Int(4), Int(10)] | [Int(14)]) => self.clear(),
                (22, [Int(3)]) if !self.text.is_empty() => {
                    ensure!(self.vm.label.is_some(), "unlabelled story wait");
                    self.pages += 1;
                    return Ok(Message);
                }
                (22, [Int(3)]) if self.vm.label.is_none() => {} // MAIN toggles the empty presenter
                (29, [Int(0), Int(110)])
                    if self.title_alt.is_some() && !self.bg.path.is_empty() =>
                {
                    return Ok(Title);
                }
                // Empty layer stacks during initialization and LIB's clear operation.
                (29, [Int(16), Int(4), Int(13)] | [Int(2), Int(13)] | [Int(11), Int(1006)]) => {}
                (3, [Int(0), Int(0), Int(1)] | [Int(2)])
                | (
                    19,
                    [
                        Int(1),
                        Int(0),
                        Int(6),
                        Int(720),
                        Int(1280),
                        Int(0),
                        Int(0),
                        Int(6),
                    ]
                    | [Int(6), Int(11)]
                    | [Int(12), Int(6), Int(13)],
                )
                | (
                    29,
                    [Int(0 | 1), Int(1), Int(961)]
                    | [Int(1), Int(116 | 1003 | 993 | 115)]
                    | [Int(128), Int(4), Int(1003)]
                    | [Int(5), Int(10)]
                    | [Int(7 | 6), Int(12)],
                ) if self.vm.label.is_none() && self.covered => {
                    self.previous = None;
                }
                (29, [Int(64), Int(0), Int(112)]) => return Ok(Boundary),
                _ => bail!(
                    "{}:{:#x} label {:?}: unsupported service {id} {:?}",
                    self.vm.module_name(m, library),
                    self.vm.pc,
                    self.vm.label,
                    a
                ),
            }
            self.reply(result)?;
        }
    }
}
