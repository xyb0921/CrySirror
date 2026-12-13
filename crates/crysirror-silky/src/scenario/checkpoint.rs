//! A save contains a receipt for a real wait, never a writable MES address.
//! Re-evaluate the bounded linear prefix with the recorded branch decisions,
//! then compare the complete machine and presentation state before publishing.
use super::flow::{Command, Flow, Scripts};
use crate::{fuyukuru as spec, settings::Settings};
use anyhow::{Context, Result, bail, ensure};
use crysirror_core::{
    path::{Mount, VfsPath},
    service::ClientStorage,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const FILE: &str = "silky-fuyukuru-101-v1.json";
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    seed: u32,
    movies: bool,
    outcomes: Vec<i32>,
    pub page: u32,
    digest: [u8; 32],
}
impl Receipt {
    pub fn capture(flow: &Flow) -> Result<Self> {
        ensure!(
            !flow.text.is_empty() && flow.vm.label.is_some() && (1..=134).contains(&flow.pages),
            "not a message checkpoint"
        );
        Ok(Self {
            seed: flow.vm.random_seed.context("no session seed")?,
            movies: flow.movies,
            outcomes: flow.results.clone(),
            page: flow.pages,
            digest: Sha256::digest(serde_json::to_vec(flow)?).into(),
        })
    }

    pub fn restore(&self, scripts: &Scripts) -> Result<Flow> {
        ensure!(
            (1..=134).contains(&self.page) && self.outcomes.len() <= 2,
            "invalid checkpoint"
        );
        let mut flow = Flow::new(self.seed, self.movies);
        for _ in 0..4096 {
            let reply = match flow.drive(scripts)? {
                Command::Message if self.page == flow.pages => {
                    ensure!(
                        Self::capture(&flow)? == *self,
                        "checkpoint does not match script and input history"
                    );
                    return Ok(flow);
                }
                Command::Message => {
                    flow.turn()?;
                    continue;
                }
                Command::Movie => {
                    let answer = *self
                        .outcomes
                        .get(flow.results.len())
                        .context("incomplete movie history")?;
                    flow.movie_result(answer)?;
                    continue;
                }
                Command::Title => Some(1),
                Command::EffectBusy(_) | Command::Poll(_) => Some(0),
                Command::Cover { reveal, .. } => {
                    flow.covered = !reveal;
                    None
                }
                Command::Blend(_) => {
                    flow.previous = None;
                    None
                }
                Command::Boundary => break,
                Command::Open(_)
                | Command::Close
                | Command::Frame
                | Command::Delay(_)
                | Command::Effect(..)
                | Command::Music(_)
                | Command::Fade(..) => None,
            };
            flow.reply(reply)?;
        }
        bail!("checkpoint not reachable")
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Data {
    profile: String,
    version: u32,
    script: String,
    pub settings: Settings,
    pub slots: [Option<Receipt>; 8],
    pub last: Option<usize>,
    pub read: u32,
}
impl Default for Data {
    fn default() -> Self {
        Self {
            profile: spec::PROFILE.into(),
            version: 1,
            script: spec::PATCH.into(),
            settings: Settings::default(),
            slots: Default::default(),
            last: None,
            read: 0,
        }
    }
}
impl Data {
    fn decode(bytes: &[u8]) -> Result<Self> {
        let data: Self = serde_json::from_slice(bytes)?;
        ensure!(
            data.profile == spec::PROFILE
                && data.version == 1
                && data.script == spec::PATCH
                && data.settings.valid()
                && data.read <= 134
                && data
                    .last
                    .is_none_or(|i| data.slots.get(i).is_some_and(Option::is_some))
                && data
                    .slots
                    .iter()
                    .flatten()
                    .all(|r| (1..=134).contains(&r.page) && r.outcomes.len() <= 2),
            "wrong Silky game, script revision or save format"
        );
        Ok(data)
    }
    pub fn load(storage: &dyn ClientStorage) -> Result<Self> {
        if storage.metadata(Mount::Save, FILE)?.is_none() {
            return Ok(Self::default());
        }
        let source = storage.open_read(&VfsPath::new(Mount::Save, FILE)?)?;
        Self::decode(&crysirror_resource::read_all(source.as_ref(), 64 << 10)?)
    }
    pub fn store(&self, storage: &dyn ClientStorage) -> Result<()> {
        let bytes = serde_json::to_vec(self)?;
        Self::decode(&bytes)?;
        storage.write_atomic(&VfsPath::new(Mount::Save, FILE)?, &bytes)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolated_receipts_refuse_different_game_revision_or_unbound_slot() -> Result<()> {
        let mut v = serde_json::to_value(Data::default())?;
        Data::decode(&serde_json::to_vec(&v)?)?;
        for (key, value) in [
            ("profile", serde_json::json!("kimaten-patch-title")),
            ("version", 0.into()),
            ("script", "other".into()),
            ("last", 0.into()),
        ] {
            let old = v[key].take();
            v[key] = value;
            assert!(Data::decode(&serde_json::to_vec(&v)?).is_err());
            v[key] = old;
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires external installed script corpus"]
    fn script_boot_and_every_opening_message_restore() -> Result<()> {
        let dir = std::path::PathBuf::from(std::env::var("FUYUKURU_SCRIPTS")?);
        let s = Scripts::load(|n| Ok(std::fs::read(dir.join(n))?))?;
        for outcome in [None, Some(0), Some(1)] {
            let mut f = Flow::new(5489, outcome.is_some());
            let mut title = false;
            let mut polls = Vec::new();
            let mut labels = Vec::new();
            loop {
                let reply = match f.drive(&s)? {
                    Command::Title => {
                        assert!(!title);
                        assert_eq!(
                            (f.module.as_str(), f.vm.pc, f.bg.path.as_str()),
                            ("MAIN.MES", 0x6bf, "silky/layer/TITLE_BG_01.AKB")
                        );
                        assert_eq!(f.music.as_deref(), Some("silky/music/SACRIFICE_INST.WAV"));
                        title = true;
                        Some(1)
                    }
                    Command::Movie => {
                        f.movie_result(outcome.unwrap())?;
                        continue;
                    }
                    Command::Message => {
                        assert!(title);
                        assert_eq!(f.module, "FK001.MES");
                        labels.push(f.vm.label.unwrap());
                        if f.pages == 18 {
                            assert!(f.portrait.is_some() && f.bg.path.ends_with("/BG02.AKB"));
                        }
                        let mut rec = Receipt::capture(&f)?;
                        assert_eq!(
                            serde_json::to_vec(&rec.restore(&s)?)?,
                            serde_json::to_vec(&f)?
                        );
                        if f.pages == 18 {
                            rec.page += 1;
                            assert!(rec.restore(&s).is_err());
                        }
                        f.turn()?;
                        continue;
                    }
                    Command::EffectBusy(_) => Some(i32::from(polls.is_empty())),
                    Command::Poll(key) => {
                        polls.push(key);
                        Some(0)
                    }
                    Command::Cover { reveal, .. } => {
                        f.covered = !reveal;
                        None
                    }
                    Command::Blend(_) => {
                        f.previous = None;
                        None
                    }
                    Command::Boundary => break,
                    _ => None,
                };
                f.reply(reply)?;
            }
            assert_eq!(polls, [0x100, 0x101, 0x103, 0x102]);
            assert_eq!(f.results, outcome.map_or(vec![], |v| vec![v, v]));
            assert_eq!(
                (f.module.as_str(), f.vm.pc, f.pages),
                ("FK002.MES", 0x13c, 134)
            );
            assert_eq!(labels, (0..134).collect::<Vec<_>>());
        }
        Ok(())
    }
}
