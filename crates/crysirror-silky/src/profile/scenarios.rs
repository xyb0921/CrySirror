//! Story modules reviewed for the installed Kimaten profile. A name seen in
//! another script is not sufficient to bind executable scenario data.
use super::{read, verify_bytes};
use crate::mes::Module;
use anyhow::{Context, Result};
use crysirror_core::service::ClientStorage;

pub(crate) const OPENING: &str = "01.MES";

struct Scenario {
    name: &'static str,
    sha256: &'static str,
}

const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: OPENING,
        sha256: "e86a6c1cbc081bf19ccf8092970409b545402b9e17ee0607546fc74906cd6696",
    },
    Scenario {
        name: "01_02.MES",
        sha256: "f59a46dfb45072fca36d5acd0804080c7e42790817307fcde437e232e5a21175",
    },
    Scenario {
        name: "02.MES",
        sha256: "5b0d4607ab44f9f4b67fd55f27304d55e0a813c9bee357dc65936dcc1358a232",
    },
    Scenario {
        name: "02_02.MES",
        sha256: "3b10da4fcfed0dac06d1f070d673d748ebcfb118e967d2c8e702a2d87a21ef36",
    },
];

pub(crate) fn admitted(name: &str) -> bool {
    SCENARIOS.iter().any(|entry| entry.name == name)
}

fn lookup(path: &str) -> Result<&'static Scenario> {
    let name = path
        .strip_prefix("silky/script/")
        .context("invalid Silky scenario mount")?;
    SCENARIOS
        .iter()
        .find(|m| m.name == name)
        .with_context(|| format!("unreviewed Kimaten transfer target {path}"))
}

impl Scenario {
    fn parse(&self, bytes: Vec<u8>) -> Result<Module> {
        verify_bytes(&bytes, self.sha256, self.name)?;
        Module::parse(self.name, bytes)
    }
}

pub(crate) fn load(storage: &dyn ClientStorage, path: &str) -> Result<Module> {
    let module = lookup(path)?;
    module.parse(read(storage, path, 2 << 20)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenario_admission_requires_the_reviewed_mount_name_and_bytes() {
        let next = lookup("silky/script/02_02.MES").unwrap();
        assert_eq!(next.name, "02_02.MES");
        assert!(next.parse(vec![0; 9]).is_err());
        for path in [
            "02_02.MES",
            "silky/data/02.MES",
            "silky/script/../script/02.MES",
            "silky/script/02.MES/extra",
            "silky/script/_SAMPLE.MES",
        ] {
            assert!(lookup(path).is_err(), "{path}");
        }
    }
}
