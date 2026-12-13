//! Host for profiles which enter via START, not a precomputed opening.
mod checkpoint;
mod display;
mod flow;
use super::{
    buttons, fuyukuru as spec, profile, room, settings::MessageClock, sound::Sound, ui::View,
};
use anyhow::{Context, Result, bail, ensure};
use checkpoint::{Data, Receipt};
use crysirror_core::{
    Error,
    service::{
        AssetReader, ClientStorage, HostServices, InputFrame, MediaPhase, MediaRequest,
        MediaSourceOptions, SessionSeedQuery, SessionSeedSource, SessionSeedState,
    },
    state::ClientId,
    vm::{VmAdapter, VmYield},
};
use crysirror_tasks::{Task, TaskPool};
use flow::{Command, Flow, Scripts};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

struct Assets {
    scripts: Arc<Scripts>,
    buttons: Vec<profile::Button>,
    rule: Arc<crysirror_core::image_processing::RgbaImage>,
    loops: BTreeMap<String, crysirror_resource::WaveLoop>,
    data: Data,
}
impl Assets {
    fn load(s: &dyn ClientStorage, client: ClientId, exe: &str) -> Result<Self> {
        let buttons = spec::title(s, exe)?;
        let scripts =
            Scripts::load(|name| profile::read(s, &format!("silky/script/{name}"), 2 << 20))?;
        let rule = room::read_rule(
            s,
            client,
            room::RuleMask::full(18),
            "silky/layer/BLACK.AKB",
            false,
        )?;
        ensure!(
            profile::dimensions(s, "silky/layer/MESSAGE_P.AKB")? == [1480, 920],
            "message atlas"
        );
        Ok(Self {
            scripts: Arc::new(scripts),
            buttons,
            rule,
            loops: crate::sound::member_loops(s, "")?,
            data: Data::load(s)?,
        })
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Screen {
    Running,
    Title,
    Message,
    Movie,
    Boundary,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Menu {
    Save,
    Load,
    Settings,
    Exit,
    Return,
    Bonus,
}
enum Wait {
    Time(u64),
    Cover {
        reveal: bool,
        tween: room::SurfaceTween,
    },
    Blend(room::SurfaceTween),
}
enum Job {
    Open(Arc<dyn AssetReader>),
    Stored(Box<Data>),
    Loaded(Box<Flow>),
}
pub(super) struct Controller {
    client: ClientId,
    exe: String,
    pool: TaskPool,
    initial: Option<Task<Assets>>,
    seed: Option<Box<dyn SessionSeedQuery>>,
    active: Option<Session>,
}
struct Session {
    client: ClientId,
    scripts: Arc<Scripts>,
    buttons: Vec<profile::Button>,
    rule: String,
    data: Data,
    sound: Sound,
    flow: Flow,
    wait: Option<Wait>,
    job: Option<Task<Job>>,
    screen: Screen,
    menu: Option<Menu>,
    pressed: Option<usize>,
    hover: Option<usize>,
    clock: MessageClock,
    start: u64,
    shown: usize,
    auto: bool,
    skip: bool,
    read_only: bool,
    hidden: bool,
    surface: Option<String>,
    movie_frames: u64,
    last: BTreeMap<u32, Value>,
    notice: String,
    restored: bool,
}
impl Controller {
    pub fn new(client: ClientId, exe: String) -> Result<Self> {
        Ok(Self {
            client,
            exe,
            pool: TaskPool::new("silky-scenario", 1, 2)?,
            initial: None,
            seed: None,
            active: None,
        })
    }
    fn tick(&mut self, h: &mut dyn HostServices, input: InputFrame) -> Result<VmYield> {
        let c = self.client;
        let now = h.now_ms();
        if self.active.is_none() {
            if self.initial.is_none() {
                let storage = h.storage(c)?;
                let exe = self.exe.clone();
                self.initial = Some(self.pool.spawn(move |cancel| {
                    cancel.check()?;
                    Assets::load(storage.as_ref(), c, &exe)
                })?);
            }
            if self.seed.is_none() {
                self.seed = Some(h.begin_session_seed(c, SessionSeedSource::Os { words: 1 })?);
            }
            if let Some(assets) = self.initial.as_mut().unwrap().try_take()? {
                self.active = Some(Session::new(h, c, assets)?);
                self.initial = None;
            }
            return Ok(VmYield::WaitUntil(now.saturating_add(1)));
        }
        let session = self.active.as_mut().unwrap();
        if let Some(query) = &mut self.seed {
            match query.poll()? {
                SessionSeedState::Pending => return Ok(VmYield::WaitUntil(now.saturating_add(1))),
                SessionSeedState::Ready(m) => {
                    ensure!(m.client == c && m.words.len() == 1, "invalid MES seed");
                    session.flow.vm.random_seed = Some(m.words[0]);
                    self.seed = None;
                }
                SessionSeedState::Failed(msg) => bail!("MES seed: {msg}"),
                SessionSeedState::Cancelled => bail!("MES seed cancelled"),
            }
        }
        if session.tick(h, &self.pool, input)? {
            return Ok(VmYield::Halted);
        }
        session.draw(h)?;
        Ok(VmYield::WaitUntil(now.saturating_add(16)))
    }
}

impl Session {
    fn new(h: &mut dyn HostServices, client: ClientId, a: Assets) -> Result<Self> {
        let rule = h
            .publish_image_resource(client, 0x534b0001, a.rule)?
            .path
            .relative()
            .to_owned();
        let mut sound = Sound::default();
        sound.music_loops = a.loops;
        Ok(Self {
            client,
            scripts: a.scripts,
            buttons: a.buttons,
            rule,
            flow: Flow::new(0, a.data.settings.movies),
            data: a.data,
            sound,
            wait: None,
            job: None,
            screen: Screen::Running,
            menu: None,
            pressed: None,
            hover: None,
            clock: MessageClock::default(),
            start: 0,
            shown: 0,
            auto: false,
            skip: false,
            read_only: false,
            hidden: false,
            surface: None,
            movie_frames: 0,
            last: BTreeMap::new(),
            notice: String::new(),
            restored: false,
        })
    }
    fn store(
        &mut self,
        h: &mut dyn HostServices,
        pool: &TaskPool,
        slot: Option<usize>,
    ) -> Result<()> {
        let mut candidate = self.data.clone();
        if let Some(i) = slot {
            ensure!(
                self.screen == Screen::Message && i < candidate.slots.len(),
                "invalid save request"
            );
            candidate.slots[i] = Some(Receipt::capture(&self.flow)?);
            candidate.last = Some(i);
        }
        let storage = h.storage(self.client)?;
        self.job = Some(pool.spawn(move |cancel| {
            cancel.check()?;
            candidate.store(storage.as_ref())?;
            Ok(Job::Stored(Box::new(candidate)))
        })?);
        Ok(())
    }
    fn load(&mut self, pool: &TaskPool, slot: usize) -> Result<()> {
        let Some(rec) = self.data.slots.get(slot).cloned().flatten() else {
            self.notice = "Empty slot".into();
            return Ok(());
        };
        let scripts = self.scripts.clone();
        self.job = Some(pool.spawn(move |cancel| {
            cancel.check()?;
            Ok(Job::Loaded(Box::new(rec.restore(&scripts)?)))
        })?);
        Ok(())
    }
    fn silence(&mut self, h: &mut dyn HostServices) -> Result<()> {
        for lane in 0..7 {
            self.sound.fade_channel(h, self.client, lane, 0)?;
        }
        Ok(())
    }
    fn message(&mut self, h: &mut dyn HostServices, restored: bool) -> Result<()> {
        self.screen = Screen::Message;
        self.start = h.now_ms();
        self.clock = MessageClock::default();
        self.shown = if restored {
            self.flow.text.chars().count()
        } else {
            0
        };
        self.restored = restored;
        self.sound.voice(
            h,
            self.client,
            self.flow.voice.as_deref(),
            &self.data.settings,
        )
    }
    fn poll_task(&mut self, h: &mut dyn HostServices) -> Result<()> {
        let Some(task) = &mut self.job else {
            return Ok(());
        };
        let done = match task.try_take() {
            Ok(Some(done)) => done,
            Ok(None) => return Ok(()),
            Err(e) if self.screen != Screen::Running => {
                self.notice = format!("Save/load failed: {e}");
                self.job = None;
                return Ok(());
            }
            Err(e) => return Err(e),
        };
        self.job = None;
        self.menu = None;
        self.auto = false;
        self.skip = false;
        self.hidden = false;
        match done {
            Job::Open(reader) => {
                let surface = h.media_reader(
                    self.client,
                    0,
                    reader,
                    MediaSourceOptions {
                        looping: false,
                        audio: true,
                        gain: self.data.settings.gain(0, 0),
                    },
                )?;
                self.surface = Some(surface.relative().to_string());
                self.flow.reply(None)?;
            }
            Job::Stored(data) => {
                self.data = *data;
                self.notice = "Saved".into();
            }
            Job::Loaded(flow) => {
                self.silence(h)?;
                if let Some(track) = &flow.music {
                    self.sound.play_music_member(h, self.client, track)?;
                }
                self.flow = *flow;
                self.message(h, true)?;
                self.notice = "Loaded".into();
            }
        }
        Ok(())
    }
    fn tick(
        &mut self,
        h: &mut dyn HostServices,
        pool: &TaskPool,
        input: InputFrame,
    ) -> Result<bool> {
        let c = self.client;
        let now = h.now_ms();
        self.sound.poll(h, c)?;
        self.sound.update_gains(h, c, &self.data.settings)?;
        if self.job.is_some() {
            self.poll_task(h)?;
            return Ok(false);
        }
        let pressed = input.buttons_pressed;
        let advance = pressed & (buttons::MOUSE_LEFT | buttons::ENTER | buttons::WHEEL_DOWN) != 0;
        let cancel = pressed & (buttons::MOUSE_RIGHT | buttons::ESCAPE) != 0;
        if self.read_only && self.flow.pages > self.data.read {
            self.skip = false;
        }
        let fast = self.skip || input.buttons_down & buttons::CTRL != 0;
        if self.menu.is_some() {
            return self.menu_input(h, pool, input, cancel);
        }
        match self.screen {
            Screen::Title => {
                self.hover = self
                    .buttons
                    .iter()
                    .take(profile::BUTTONS)
                    .position(|b| b.contains(input.pointer_x, input.pointer_y));
                let choice = super::released(input, &mut self.pressed, self.hover)
                    .or_else(|| (pressed & buttons::ENTER != 0).then_some(0));
                match choice {
                    Some(0) => {
                        self.flow.movies = self.data.settings.movies;
                        self.flow.reply(Some(1))?;
                        self.screen = Screen::Running;
                        self.notice.clear();
                    }
                    Some(1) => {
                        if let Some(slot) = self.data.last {
                            self.load(pool, slot)?;
                        } else {
                            self.notice = "No previous save".into();
                        }
                    }
                    Some(2) => self.menu = Some(Menu::Load),
                    Some(3) => self.menu = Some(Menu::Settings),
                    Some(4) => {
                        self.menu = Some(Menu::Bonus);
                        self.hover = None;
                    }
                    Some(5) => self.menu = Some(Menu::Exit),
                    _ if cancel => self.menu = Some(Menu::Exit),
                    _ if pressed & buttons::F9 != 0 => self.load(pool, 7)?,
                    _ => {}
                }
                return Ok(false);
            }
            Screen::Boundary => {
                if advance || cancel {
                    self.restart(h)?;
                }
                return Ok(false);
            }
            Screen::Movie => {
                let info = h.media_info(c, 0)?;
                self.movie_frames = self.movie_frames.max(info.published_frames as u64);
                let answer = match info.phase {
                    MediaPhase::Failed => bail!("VSD decoder failed"),
                    MediaPhase::Ended => 0,
                    MediaPhase::Stopped => 1,
                    _ if fast || advance || cancel => {
                        h.media_request(c, MediaRequest::Stop { id: 0 })?;
                        1
                    }
                    _ => return Ok(false),
                };
                self.flow.movie_result(answer)?;
                self.screen = Screen::Running;
            }
            Screen::Message => {
                if self.message_input(h, pool, input, advance, cancel, fast)? {
                    return Ok(false);
                }
            }
            Screen::Running => {}
        }
        if let Some(wait) = &mut self.wait {
            let skip = fast || advance || cancel || self.data.settings.effects == 2;
            match wait {
                Wait::Time(until) if now < *until && !fast && !advance && !cancel => {
                    return Ok(false);
                }
                Wait::Time(_) => {}
                Wait::Cover { reveal, tween } => {
                    tween.advance(skip);
                    if !tween.done() {
                        return Ok(false);
                    }
                    self.flow.covered = !*reveal;
                }
                Wait::Blend(tween) => {
                    tween.advance(skip);
                    if !tween.done() {
                        return Ok(false);
                    }
                    self.flow.previous = None;
                }
            }
            self.wait = None;
            self.flow.reply(None)?;
        }
        for _ in 0..256 {
            use Command::*;
            let mut answer = None;
            match self.flow.drive(&self.scripts)? {
                Frame => {
                    self.flow.reply(None)?;
                    return Ok(false);
                }
                Title => {
                    self.screen = Screen::Title;
                    self.start = now;
                    return Ok(false);
                }
                Boundary => {
                    self.screen = Screen::Boundary;
                    self.skip = false;
                    self.auto = false;
                    self.store(h, pool, None)?;
                    return Ok(false);
                }
                Message => {
                    self.message(h, false)?;
                    return Ok(false);
                }
                Delay(ms) => self.wait = Some(Wait::Time(now.saturating_add(ms.into()))),
                Blend(n) => self.wait = Some(Wait::Blend(room::SurfaceTween::new(None, n))),
                Cover {
                    steps,
                    reveal,
                    rule,
                } => {
                    self.wait = Some(Wait::Cover {
                        reveal,
                        tween: room::SurfaceTween::new(rule, steps),
                    })
                }
                Music(path) => self.sound.play_music_member(h, c, &path)?,
                Fade(channel, steps) => self.sound.fade_channel(h, c, channel, steps)?,
                Effect(lane, path) => self.sound.room_effect(h, c, lane, &path)?,
                Poll(key) => {
                    let down = crate::play::room_input::polled_button_down(
                        key,
                        input.buttons_down | input.buttons_pressed,
                    )?;
                    answer = Some(i32::from(down));
                }
                EffectBusy(lane) => {
                    let busy = self.sound.room_effect_busy(h, c, lane)?;
                    answer = Some(i32::from(busy));
                    self.flow.reply(answer)?;
                    return Ok(false);
                }
                Open(path) => {
                    ensure!(self.surface.is_none(), "movie already active");
                    let storage = h.storage(c)?;
                    self.job = Some(pool.spawn(move |cancel| {
                        cancel.check()?;
                        Ok(Job::Open(crate::play::room_movie::open(
                            storage.as_ref(),
                            &path,
                        )?))
                    })?);
                    return Ok(false);
                }
                Movie => {
                    ensure!(self.surface.is_some(), "movie not open");
                    self.screen = Screen::Movie;
                    return Ok(false);
                }
                Close => {
                    if self.surface.is_some() {
                        h.media_request(c, MediaRequest::Remove { id: 0 })?;
                        self.surface = None;
                    }
                }
            }
            if self.wait.is_some() {
                return Ok(false);
            }
            self.flow.reply(answer)?;
        }
        bail!("scenario service dispatch budget")
    }

    fn restart(&mut self, h: &mut dyn HostServices) -> Result<()> {
        self.silence(h)?;
        self.flow = Flow::new(
            self.flow.vm.random_seed.context("no session seed")?,
            self.data.settings.movies,
        );
        self.menu = None;
        self.pressed = None;
        self.hover = None;
        self.skip = false;
        self.hidden = false;
        self.auto = false;
        self.restored = false;
        self.screen = Screen::Running;
        self.notice.clear();
        Ok(())
    }
}

impl VmAdapter for Controller {
    fn engine_id(&self) -> &'static str {
        "silky"
    }
    fn snapshot_schema(&self) -> u32 {
        1
    }
    fn preparation_pending(&self) -> bool {
        self.active.is_none()
            || self.seed.is_some()
            || self.active.as_ref().is_some_and(|s| s.job.is_some())
    }
    fn step(
        &mut self,
        h: &mut dyn HostServices,
        input: InputFrame,
        _budget: u32,
    ) -> crysirror_core::Result<VmYield> {
        self.tick(h, input)
            .map_err(|e| Error::Io(format!("Silky: {e:#}")))
    }
    fn snapshot(&self) -> crysirror_core::Result<Vec<u8>> {
        Err(Error::Unsupported("Silky live snapshot"))
    }
    fn restore(&mut self, _: &[u8]) -> crysirror_core::Result<()> {
        Err(Error::Unsupported("Silky live snapshot"))
    }
    fn diagnostics(&self) -> Vec<u8> {
        let mut data =
            json!({"profile":spec::PROFILE,"phase":"preparing","script_sha256":spec::PATCH});
        if let Some(s) = &self.active {
            let f = &s.flow;
            data["phase"] = json!(format!("{:?}", s.screen).to_lowercase());
            data["scenario"] = json!({"module":f.module,"pc":f.vm.pc,"label":f.vm.label,"pages":f.pages,
                "background":f.bg.path,"portrait":f.portrait,"music":f.music,"voice":f.voice,"movies":f.results,"frames":s.movie_frames,
                "hover":s.hover,"menu":s.menu.map(|m|format!("{m:?}")),"shown":s.shown,"auto":s.auto,"skip":s.skip,
                "last":s.data.last,"restored":s.restored,"notice":s.notice});
        }
        serde_json::to_vec(&data).unwrap_or_default()
    }
}
