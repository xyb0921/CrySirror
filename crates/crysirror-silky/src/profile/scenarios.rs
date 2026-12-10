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
    Scenario { name: "02_A-2.MES", sha256: "a02f7ad68e5454e7a43e53d0af55f5c6c7fa58e33e10e2e06c37eb1f1b1032ea" },
    Scenario { name: "02_B-2.MES", sha256: "0cb0108225b169e503b51bfdcb190c5439d01dcd0c9b121b4981492818e758c2" },
    Scenario { name: "02_03.MES", sha256: "c64b93b7c990b3ec13c3412ec655984c57e7f7bf10cfb38abaf5cf8010c94bb7" },
    Scenario { name: "02_04.MES", sha256: "43f250d30951cee67ea4b3128b663fd35bed73f287e7a4537ebdbbf28290a2e7" },
    Scenario { name: "02_05.MES", sha256: "53d94a3963cee4d897701743f392d0660d42e37be96d59187db11bff4cefdceb" },
    Scenario { name: "02_06.MES", sha256: "74ec69acb493084c7d241af96f2754412a7a0ac7e19a9f899bbcdfd8c14dca51" },
    Scenario { name: "02_07.MES", sha256: "57569f80e942a873ba938872a1b49cf48409f4335a45a5b00b1c8eacc1b582b1" },
    Scenario { name: "02_07_Q2.MES", sha256: "3e7be6708c570965b94953ea7591b1ee7c5330062c31134784a536532b807479" },
    Scenario { name: "02_08.MES", sha256: "2a27ba9b6284ad5b5b326346bd88ab83479d3484317f8c3e787b92f754be13e2" },
    Scenario { name: "03.MES", sha256: "b564352d2601993fef65b0045eff9316d59fbd6af09e9a76223bacd5e0705414" },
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
pub(crate) fn installed(name: &str, directory: &std::path::Path) -> Result<Module> {
    lookup(&format!("silky/script/{name}"))?.parse(std::fs::read(directory.join(name))?)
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
