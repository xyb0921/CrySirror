use super::chapter_three::{Chapter, replay};
use anyhow::{Context, Result};
use std::path::PathBuf;

// Checkpoints are earned with normal chapter-three choices. Inputs below are
// action and region IDs. 100 returns from the hotspot map.
fn investigation(route: &str, flags: [u8; 4], decisions: &[i32]) -> Result<()> {
    let root =
        std::env::var_os("KIMATEN_R31_CHECKPOINTS").context("set KIMATEN_R31_CHECKPOINTS")?;
    let start = PathBuf::from(root).join(format!("{route}.cursor"));
    replay(
        &start,
        decisions.to_vec(),
        Chapter::Fourth { history: flags },
    )
}

#[test]
#[ignore = "requires the installed Kimaten scripts, voice cues and earned SK02 checkpoint"]
fn installed_fourth_chapter_full_0() -> Result<()> {
    investigation("full-0", [0, 1, 1, 0], &[1, 3, 1, 2, 4, 100, 2, 3])
}

#[test]
#[ignore = "requires the installed Kimaten scripts, voice cues and earned SK02 checkpoint"]
fn installed_fourth_chapter_cross_0() -> Result<()> {
    investigation(
        "cross-0",
        [0, 0, 0, 0],
        &[2, 1, 4, 4, 3, 3, 2, 2, 1, 1, 100, 2, 3],
    )
}

#[test]
#[ignore = "requires the installed Kimaten scripts, voice cues and earned SK02 checkpoint"]
fn installed_fourth_chapter_full_3() -> Result<()> {
    investigation("full-3", [3, 0, 0, 1], &[1, 4, 2, 3, 1, 100, 2, 2, 2, 2, 3])
}

#[test]
#[ignore = "requires the installed Kimaten scripts, voice cues and earned SK02 checkpoint"]
fn installed_fourth_chapter_cross_3() -> Result<()> {
    investigation(
        "cross-3",
        [3, 1, 1, 0],
        &[2, 2, 1, 4, 4, 4, 2, 2, 2, 3, 3, 3, 1, 1, 1, 100, 2, 2, 3],
    )
}

#[test]
#[ignore = "requires the installed scripts, cues and both earned label-177 backgrounds"]
fn installed_fourth_chapter_pulse_upgrade_and_release_on_both_routes() -> Result<()> {
    let root = std::env::var_os("KIMATEN_R32_CHECKPOINTS").context("set KIMATEN_R32_CHECKPOINTS")?;
    for route in ["full-0", "full-3"] {
        let start = PathBuf::from(&root).join(format!("{route}.cursor"));
        replay(&start, vec![], Chapter::FourthEffect)?;
    }
    Ok(())
}
