//! The first room sequence uses one centred E-mote plane. Keep its two
//! character views client-owned and prepare models away from the VM thread.
use anyhow::{Context, Result};
use crysirror_core::{service::HostServices, state::ClientId};
use crysirror_puppet::PuppetSource;
use crysirror_puppet_eluna::{ElunaPuppet, emote_key_from_header};
use crysirror_tasks::{Task, TaskPool};
use serde_json::json;
use std::collections::BTreeMap;

const LAYER: u32 = 90;

// Bound the native 1.1-tick procedural substeps in a single VM visit. A
// continuing model retains its playback cursor and consumes the rest later.
const MAX_PLAYBACK_STEP_MS: u64 = 10_000;

fn playback_sample(last_ms: u64, sampled_ms: u64, continuing: bool) -> (u64, u64) {
    if !continuing || sampled_ms < last_ms {
        return (sampled_ms, 0);
    }
    let elapsed = (sampled_ms - last_ms).min(MAX_PLAYBACK_STEP_MS);
    (last_ms + elapsed, elapsed)
}
struct Model {
    puppet: ElunaPuppet,
    textures: Vec<String>,
}
struct Prepared {
    puppet: ElunaPuppet,
    textures: Vec<(u32, u32, Vec<u8>)>,
}
#[derive(Default)]
pub struct Portrait {
    cache: BTreeMap<String, Model>,
    pending: Option<(String, Task<Prepared>)>,
    shown: Option<String>,
    last_mouth: f32,
    applied: (Option<usize>, Option<usize>),
    idle: Option<usize>,
    pose_end: Option<u64>,
    action_label: Option<String>,
    face_label: Option<String>,
    last_ms: u64,
    last_view: Option<(u64, [usize; 2], f32)>,
    overlays: Vec<String>,
    animation: bool,
    texture_slot: u32,
}
impl Portrait {
    pub fn active(&self) -> Option<&str> {
        self.shown.as_deref()
    }
    pub fn sync(
        &mut self,
        host: &mut dyn HostServices,
        client: ClientId,
        pool: &TaskPool,
        scene: Option<&super::story::Scene>,
        page: Option<&super::story::Page>,
        viewer: Option<&super::viewer::Viewer>,
        animate: bool,
        prefetch: Option<&str>,
        continuing_speech: bool,
    ) -> Result<()> {
        let wanted = scene.and_then(|scene| scene.portrait.as_deref());
        if self.shown.as_deref() != wanted && self.shown.is_some() {
            host.submit_engine(
                client,
                1,
                &serde_json::to_vec(&json!({"layers":[{"op":"remove","id":LAYER}]}))?,
            )?;
            self.shown = None;
        }
        if let Some((_, job)) = &mut self.pending
            && let Some(prepared) = job.try_take()?
        {
            let (path, _) = self.pending.take().unwrap();
            let mut textures = Vec::new();
            for (w, h, pixels) in prepared.textures {
                let slot = 0x5200_0000 + self.texture_slot;
                match host.upload_rgba(client, slot, w, h, &pixels) {
                    Ok(id) => textures.push(id.relative().to_owned()),
                    Err(e) => {
                        for path in &textures {
                            host.release_image_resource(client, path)?;
                        }
                        return Err(e.into());
                    }
                }
                self.texture_slot += 1;
            }
            self.cache.insert(
                path,
                Model {
                    puppet: prepared.puppet,
                    textures,
                },
            );
        }
        let next = wanted
            .filter(|p| !self.cache.contains_key(*p))
            .or_else(|| prefetch.filter(|p| !self.cache.contains_key(*p)));
        if let Some(path) = next
            && self.pending.is_none()
        {
            if self.cache.len() >= 2 {
                let victim = self
                    .cache
                    .keys()
                    .find(|key| Some(key.as_str()) != self.shown.as_deref())
                    .cloned()
                    .context("Silky portrait cache has no idle model")?;
                for tex in self.cache.remove(&victim).unwrap().textures {
                    host.release_image_resource(client, &tex)?;
                }
            }
            let storage = host.storage(client)?;
            let source = path.to_owned();
            let job = pool.spawn(move |cancel| {
                cancel.check()?;
                let bytes = super::profile::read(storage.as_ref(), &source, 32 << 20)?;
                let puppet = ElunaPuppet::from_psb(&[&bytes], emote_key_from_header(&bytes))
                    .with_context(|| format!("Silky portrait {source}"))?;
                cancel.check()?;
                let textures = (0..puppet.texture_names().len())
                    .map(|i| {
                        puppet
                            .texture_rgba(i as u32)
                            .context("Silky puppet texture unavailable")
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(Prepared { puppet, textures })
            })?;
            self.pending = Some((path.to_owned(), job));
        }
        let Some(path) = wanted else { return Ok(()) };
        let Some(model) = self.cache.get_mut(path) else {
            return Ok(());
        };
        let scene = scene.context("portrait scene missing")?;
        let changed = self.shown.is_none();
        let (now, elapsed) = playback_sample(
            self.last_ms,
            host.presentation_time_ms(),
            !changed && animate && self.animation,
        );
        let expression = (scene.pose, scene.face);
        let mouth = if continuing_speech
            && let Some(page) = page.filter(|p| !p.mouth.is_empty())
            && let Some(info) = host.audio_info(client, 1)?
            && info.source_playing
            && info.source_rate > 0
        {
            let tick = info.position_frames.saturating_mul(60) / u64::from(info.source_rate);
            usize::try_from(tick)
                .ok()
                .and_then(|i| page.mouth.get(i))
                .copied()
                .unwrap_or(0.)
        } else {
            0.
        };
        let view = viewer.map(|v| (v.revision, v.layers(), v.zoom));
        let [width, height] = super::profile::CANVAS;
        let scale = f32::from(scene.scale) / 100.;
        let origin_y = viewer.map_or(540., |v| v.model_origin_y());
        let moved = model.puppet.set_placement([0., origin_y - height as f32 * 0.5], scale)?;
        let view_changed = view != self.last_view;
        let replay = viewer.is_some() && view.map(|v| v.0) != self.last_view.map(|v| v.0);
        let updated = changed || moved
            || self.applied != expression
            || self.idle != scene.idle
            || view_changed
            || animate != self.animation;
        let mouth_changed = self.last_mouth != mouth;
        if changed {
            model.puppet.stop_sdk_timeline("")?;
            self.action_label = None;
            self.face_label = None;
            self.overlays.clear();
        }
        if changed || self.applied.0 != scene.pose || replay {
            self.pose_end = Some(now);
            if viewer.is_some()
                && (scene.pose.is_none()
                    || self.applied.0.is_some_and(super::viewer::Viewer::stops_before_switch))
                && let Some(previous) = self.action_label.take()
            {
                model.puppet.stop_sdk_timeline(&previous)?;
            }
            if let Some(index) = scene.pose {
                let label = model.puppet.crossfade_indexed_action(self.action_label.as_deref(), index, 24., 1.)?;
                let duration = model
                    .puppet
                    .motions()
                    .into_iter()
                    .find(|m| m.id == label)
                    .and_then(|m| m.duration_ms)
                    .unwrap_or(0.);
                self.pose_end = Some(now.saturating_add(duration.ceil() as u64));
                self.action_label = Some(label);
            }
        }
        let start_idle = scene.idle.is_some()
            && (self.pose_end.is_some_and(|end| now >= end)
                || self.pose_end.is_none() && self.idle != scene.idle);
        if start_idle {
            self.action_label = Some(model.puppet.crossfade_indexed_action(
                self.action_label.as_deref(), scene.idle.unwrap(), 24., 1.,
            )?);
            self.pose_end = None;
        }
        self.idle = scene.idle;
        if changed || self.applied.1 != scene.face {
            if let Some(previous) = self.face_label.take() {
                model.puppet.stop_sdk_timeline(&previous)?;
            }
            if let Some(index) = scene.face {
                self.face_label = Some(model.puppet.play_indexed_overlay(index)?);
            }
        }
        if changed || view.map(|v| v.1) != self.last_view.map(|v| v.1) {
            for label in self.overlays.drain(..) {
                model.puppet.stop_sdk_timeline(&label)?;
            }
            if let Some(v) = viewer {
                for index in v.layers() {
                    self.overlays
                        .push(model.puppet.play_indexed_overlay(index)?);
                }
            }
        }
        self.applied = expression;
        // Eye and secondary-motion controllers keep ticking between MES messages,
        // including after a non-looping expression has settled.
        if !animate && !updated {
            self.last_ms = now;
            return Ok(());
        }
        if !updated && !start_idle && now >= self.last_ms && elapsed < 16 {
            return Ok(());
        }
        if changed || mouth_changed {
            model.puppet.set_sdk_variable("face_talk", mouth)?;
            self.last_mouth = mouth;
        }
        model.puppet.advance_windows_sdk_ms(elapsed)?;
        let mut frame = model.puppet.frame_on_canvas([width as f32, height as f32])?;
        frame.stored_rgb = true;
        frame.coverage_masks = true;
        frame.textures = model.textures.clone();
        if changed {
            let rect = [0, 0, width, height];
            host.submit_engine(client,1,&serde_json::to_vec(&json!({"layers":[{"op":"put","layer":{
                "id":LAYER,"order":[20,1],"rect":rect,"blend":{"stored_byte":{"mode":"alpha_over255"}},
                "paint":{"kind":"solid","color":[0,0,0,0]}}}]}))?)?;
        }
        host.present_puppet_frame(client, LAYER, &serde_json::to_vec(&frame)?)?;
        self.last_ms = now;
        self.last_view = view;
        self.animation = animate;
        self.shown = Some(path.to_owned());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::playback_sample;

    #[test]
    fn continuing_portrait_uses_the_whole_native_timer_interval() {
        assert_eq!(playback_sample(1_000, 1_016, true), (1_016, 16));
        assert_eq!(playback_sample(1_016, 1_266, true), (1_266, 250));
        assert_eq!(playback_sample(1_016, 1_841, true), (1_841, 825));
        assert_eq!(playback_sample(1_016, 1_841, false), (1_841, 0));
        assert_eq!(playback_sample(1_016, 1_000, true), (1_000, 0));
    }

    #[test]
    fn a_continuing_model_drains_a_large_interval_without_losing_time() {
        let target = 66_001;
        let mut cursor = 1_000;
        for _ in 0..6 {
            let (next, elapsed) = playback_sample(cursor, target, true);
            assert_eq!((next, elapsed), (cursor + 10_000, 10_000));
            cursor = next;
        }
        assert_eq!(playback_sample(cursor, target, true), (target, 5_001));
        assert_eq!(playback_sample(target, target, true), (target, 0));
        // A new model or restarted animation starts at the observed time.
        assert_eq!(playback_sample(cursor, target, false), (target, 0));
    }
}
