//! Shared MES VO framing, link validation and scheduling. Payloads are profile-owned.
use anyhow::{Context, Result, bail, ensure};
pub(crate) const BYTE_LIMIT: usize = 256 << 10;

#[derive(Debug)]
pub(crate) struct Event<T> {
    pub enabled: bool,
    pub next: Option<usize>,
    pub time: u32,
    pub effect: T,
}

pub(crate) fn word(bytes: &mut &[u8]) -> Result<i32> {
    let (field, tail) = bytes.split_at_checked(4).context("short VO integer")?;
    *bytes = tail;
    Ok(i32::from_le_bytes(field.try_into()?))
}

pub(crate) fn member(bytes: &mut &[u8]) -> Result<Vec<u8>> {
    let (field, tail) = bytes
        .split_at_checked(260)
        .context("short VO resource field")?;
    let end = field
        .iter()
        .position(|&c| c == 0)
        .context("unterminated VO resource name")?;
    *bytes = tail;
    Ok(field[..end].to_vec())
}

pub(crate) fn parse<T>(
    mut bytes: &[u8],
    effect: impl Fn(i32, &mut &[u8]) -> Result<T>,
) -> Result<Vec<Event<T>>> {
    ensure!(bytes.len() <= BYTE_LIMIT, "oversized VO member");
    let count = usize::try_from(word(&mut bytes)?)?;
    // Every record has a 16-byte header before its type-specific payload.
    ensure!(count <= bytes.len() / 16, "VO count exceeds available data");
    let mut events = Vec::with_capacity(count);
    for index in 0..count {
        let kind = word(&mut bytes)?;
        let enabled = word(&mut bytes)? != 0;
        let link = word(&mut bytes)?;
        let next = if link == -1 {
            None
        } else {
            let target = usize::try_from(link).context("negative VO link")?;
            ensure!(target < count, "invalid VO link {index} -> {target}");
            Some(target)
        };
        let time = u32::try_from(word(&mut bytes)?).context("negative VO timestamp")?;
        let effect = effect(kind, &mut bytes)
            .with_context(|| format!("VO type {kind} at record {index}"))?;
        events.push(Event {
            enabled,
            next,
            time,
            effect,
        });
    }
    ensure!(bytes.is_empty(), "trailing VO bytes");
    // The native message-exit routine follows links to their terminal record.
    // Detect cycles before admitting the track, including backward links.
    let mut mark = vec![0u8; count];
    for source in 0..count {
        let mut at = Some(source);
        while let Some(i) = at {
            match mark[i] {
                2 => break,
                1 => bail!("cyclic VO link at record {i}"),
                _ => {
                    mark[i] = 1;
                    at = events[i].next;
                }
            }
        }
        at = Some(source);
        while let Some(i) = at {
            if mark[i] != 1 {
                break;
            }
            mark[i] = 2;
            at = events[i].next;
        }
    }
    Ok(events)
}
pub(crate) fn enabled<T>(events: &[Event<T>], applied: &[bool]) -> Vec<bool> {
    let mut enabled: Vec<_> = events.iter().map(|e| e.enabled).collect();
    let mut work: Vec<_> = (0..events.len()).filter(|&i| enabled[i]).collect();
    while let Some(i) = work.pop() {
        if applied[i]
            && let Some(link) = events[i].next
            && !enabled[link]
        {
            enabled[link] = true;
            work.push(link);
        }
    }
    enabled
}

/// Commit links immediately on exit. During playback a pending fade may
/// defer a link until the next tick. An earlier target waits for a new scan.
pub(crate) fn schedule<T>(
    events: &[Event<T>],
    applied: &[bool],
    elapsed: u64,
    finish: bool,
    mut apply: impl FnMut(usize, bool, bool) -> Result<bool>,
) -> Result<bool> {
    ensure!(applied.len() == events.len(), "VO cursor length mismatch");
    let mut enabled = enabled(events, applied);
    let mut changed = false;
    if finish {
        let mut visited = vec![false; events.len()];
        for root in 0..events.len() {
            if !enabled[root] {
                continue;
            }
            let mut at = Some(root);
            while let Some(i) = at {
                if visited[i] {
                    break;
                }
                visited[i] = true;
                apply(i, applied[i], true)?;
                changed |= !applied[i];
                at = events[i].next;
            }
        }
    } else {
        for (i, e) in events.iter().enumerate() {
            if enabled[i] && !applied[i] && elapsed >= u64::from(e.time) {
                if apply(i, false, false)?
                    && let Some(link) = e.next
                {
                    enabled[link] = true;
                }
                changed = true;
            }
        }
    }
    Ok(changed)
}
