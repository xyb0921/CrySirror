//! A VSD1 entry carries a size-prefixed prologue followed by an MPEG program
//! stream. The media service owns the decoder, presentation clock and audio.
use super::*;
use crysirror_core::service::{AssetReader, ClientStorage, MediaPhase, MediaRequest};
use std::sync::Arc;

pub(super) const ID: u32 = 0;

fn stream_range(header: [u8; 8], len: u64) -> Result<(u64, u64)> {
    ensure!(&header[..4] == b"VSD1", "unsupported Silky movie header");
    let start = 8 + u64::from(u32::from_le_bytes(header[4..].try_into()?));
    ensure!(
        start + 4 <= len,
        "VSD1 prologue extends past the program stream"
    );
    Ok((start, len - start))
}

pub(super) fn open(storage: &dyn ClientStorage, path: &str) -> Result<Arc<dyn AssetReader>> {
    let source = storage.open_asset(&VfsPath::new(Mount::Asset, path)?)?;
    let mut header = [0; 8];
    crysirror_resource::read_exact_at(source.as_ref(), 0, &mut header)?;
    let (start, len) = stream_range(header, source.len()?)?;
    let mut marker = [0; 4];
    crysirror_resource::read_exact_at(source.as_ref(), start, &mut marker)?;
    ensure!(
        marker == [0, 0, 1, 0xba],
        "VSD1 payload is not an MPEG program stream"
    );
    crysirror_resource::subrange(source, start, len)
}

impl Play {
    pub(super) fn movie_result(
        &mut self,
        host: &mut dyn HostServices,
        client: ClientId,
        input: InputFrame,
    ) -> Result<Option<i32>> {
        let info = host.media_info(client, ID)?;
        if info.published_frames > 0 && !self.movie_visible {
            self.movie_visible = true;
            self.dirty = true;
        }
        match info.phase {
            MediaPhase::Failed => anyhow::bail!("Silky movie decoder failed"),
            MediaPhase::Ended => Ok(Some(0)),
            MediaPhase::Stopped => Ok(Some(1)),
            MediaPhase::Playing | MediaPhase::Loading => {
                let skip = (input.buttons_pressed | input.buttons_down)
                    & (buttons::ENTER
                        | buttons::CTRL
                        | buttons::ESCAPE
                        | buttons::DELETE
                        | buttons::MOUSE_LEFT
                        | buttons::MOUSE_RIGHT)
                    != 0;
                if skip {
                    host.media_request(client, MediaRequest::Stop { id: ID })?;
                    Ok(Some(1))
                } else {
                    Ok(None)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn movie_reader_uses_declared_prefix_and_excludes_archive_neighbors() {
        assert_eq!(stream_range(*b"VSD1\x0c\0\0\0", 61).unwrap(), (20, 41));
        assert!(stream_range(*b"VSD1\xff\xff\xff\xff", 32).is_err());
        assert!(stream_range(*b"VSD1\x0c\0\0\0", 23).is_err());
        assert!(stream_range(*b"VSD0\0\0\0\0", 10).is_err());
    }
}
