//! Little-endian dialogue event records for the reviewed Silky profile.
use crate::profile::resource_name;
use anyhow::{Result, ensure};

pub(super) use crate::voice_events::BYTE_LIMIT;
use crate::voice_events::{self, member, word};
pub(super) type Event = voice_events::Event<Effect>;
#[derive(Debug)]
pub(super) enum Effect {
    Background { member: Vec<u8>, asset: String },
    Portrait(PortraitCue),
}

#[derive(Debug)]
pub(super) struct PortraitCue {
    pub message_window: bool,
    pub plane: i32,
    pub scale: u8,
    pub face: i32,
    pub arm: i32,
    pub blush: i32,
    pub pose: i32,
    pub idle: i32,
    pub banks: [Vec<u8>; 2],
}

fn effect(kind: i32, bytes: &mut &[u8]) -> Result<Effect> {
    if kind == 2 {
        let parameter = word(bytes)?;
        let children = word(bytes)?;
        ensure!(
            parameter == 100 && children == 0,
            "unsupported VO background parameters {parameter}, {children} child layers"
        );
        let member = member(bytes)?;
        let asset = resource_name(&member, "layer", ".AKB")?;
        return Ok(Effect::Background { member, asset });
    }
    ensure!(matches!(kind, 3 | 4), "unsupported VO event type {kind}");
    let count = word(bytes)?;
    let plane = word(bytes)?;
    let scale = u8::try_from(word(bytes)?)?;
    let face = word(bytes)?;
    let arm = word(bytes)?;
    let blush = word(bytes)?;
    let pose = word(bytes)?;
    let idle = word(bytes)?;
    let transition = word(bytes)?;
    ensure!(
        count == 2 && transition == -1,
        "unsupported VO portrait bank count {count}, transition {transition}"
    );
    ensure!(
        (0..4).contains(&plane)
            && (-1..14).contains(&face)
            && (-1..3).contains(&arm)
            && (-1..=1).contains(&blush)
            && (-1..180).contains(&pose)
            && (-1..180).contains(&idle),
        "invalid VO portrait fields"
    );
    let banks = [member(bytes)?, member(bytes)?];
    for name in &banks {
        resource_name(name, "data", ".PSB")?;
    }
    Ok(Effect::Portrait(PortraitCue {
        message_window: kind == 4,
        plane,
        scale,
        face,
        arm,
        blush,
        pose,
        idle,
        banks,
    }))
}

pub(super) fn parse(bytes: &[u8]) -> Result<Vec<Event>> {
    voice_events::parse(bytes, effect)
}
