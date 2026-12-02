//! Local acceptance checkpoint in a separate player data directory.
use crate::dynamic_cg::{Menu, Segment};
use anyhow::{Context, Result, ensure};
use crysirror_core::{
    path::{Mount, VfsPath},
    service::ClientStorage,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    pub scene: u8,
    pub message: usize,
}

pub(crate) struct Prepared {
    pub request: Request,
    pub menu: Menu,
    pub segment: Segment,
}

pub(crate) fn load(storage: &dyn ClientStorage, flags: &[u32; 8]) -> Result<Option<Prepared>> {
    const NAME: &str = "kimaten-local-review.json";
    if storage.metadata(Mount::Cache, NAME)?.is_none() {
        return Ok(None);
    }
    let path = VfsPath::new(Mount::Cache, NAME)?;
    let request: Request = serde_json::from_slice(&crysirror_resource::read_all(
        storage.open_read(&path)?.as_ref(),
        1024,
    )?)?;
    let menu = Menu::load(storage, flags)?;
    let slot = usize::from(
        request
            .scene
            .checked_sub(1)
            .context("review scene starts at 1")?,
    );
    let module = menu.modules.get(slot).context("unknown review scene")?;
    let segment = Segment::load(storage, module)?;
    ensure!(
        request.message < segment.pages.len(),
        "review message outside supported script segment"
    );
    Ok(Some(Prepared {
        request,
        menu,
        segment,
    }))
}
