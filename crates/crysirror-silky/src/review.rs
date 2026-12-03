//! Local acceptance checkpoint in a separate player data directory.
use crate::dynamic_cg::{Menu, Segment};
use anyhow::{Context, Result, ensure};
use crysirror_core::{
    path::{Mount, VfsPath},
    service::ClientStorage,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(untagged, deny_unknown_fields)]
pub(crate) enum Request {
    Recall { scene: u8, message: usize },
    Investigation { room_slot: usize },
}

pub(crate) enum Prepared {
    Recall {
        scene: u8,
        message: usize,
        menu: Menu,
        segment: Segment,
    },
    Investigation {
        id: usize,
        room: Box<crate::room::Room>,
    },
}

pub(crate) fn load(
    storage: &dyn ClientStorage,
    title: &crate::profile::Title,
) -> Result<Option<Prepared>> {
    const NAME: &str = "kimaten-local-review.json";
    if storage.metadata(Mount::Cache, NAME)?.is_none() {
        return Ok(None);
    }
    let path = VfsPath::new(Mount::Cache, NAME)?;
    let request: Request = serde_json::from_slice(&crysirror_resource::read_all(
        storage.open_read(&path)?.as_ref(),
        1024,
    )?)?;
    let (scene, message) = match request {
        Request::Recall { scene, message } => (scene, message),
        Request::Investigation { room_slot } => {
            ensure!(
                (1..=crate::slots::COUNT).contains(&room_slot),
                "room review slot outside catalogue"
            );
            let id = room_slot - 1;
            let room = crate::slots::load_room(storage, id)?;
            room.validate(&title.opening.script, &title.library)?;
            return Ok(Some(Prepared::Investigation {
                id,
                room: Box::new(room),
            }));
        }
    };
    let menu = Menu::load(storage, &title.recall_flag_ids)?;
    let slot = usize::from(scene.checked_sub(1).context("review scene starts at 1")?);
    let module = menu.modules.get(slot).context("unknown review scene")?;
    let segment = Segment::load(storage, module)?;
    ensure!(
        message < segment.pages.len(),
        "review message outside supported script segment"
    );
    Ok(Some(Prepared::Recall {
        scene,
        message,
        menu,
        segment,
    }))
}

#[cfg(test)]
mod tests {
    use super::Request;

    #[test]
    fn recall_and_saved_room_requests_have_unambiguous_shapes() {
        assert!(matches!(
            serde_json::from_str(r#"{"scene":3,"message":205}"#),
            Ok(Request::Recall {
                scene: 3,
                message: 205
            })
        ));
        assert!(matches!(
            serde_json::from_str(r#"{"room_slot":2}"#),
            Ok(Request::Investigation { room_slot: 2 })
        ));
        assert!(
            serde_json::from_str::<Request>(r#"{"room_slot":2,"scene":3,"message":205}"#).is_err()
        );
    }
}
