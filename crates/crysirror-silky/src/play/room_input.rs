use super::*;
use crate::room::Wait;

impl Play {
    pub(super) fn room_input(
        &mut self,
        title: &Title,
        host: &mut dyn HostServices,
        client: ClientId,
        pool: &TaskPool,
        input: InputFrame,
        now: u64,
    ) -> Result<()> {
        let Some(room) = self.room.as_ref() else {
            return Ok(());
        };
        if let Wait::LoadModule(path) = &room.wait {
            let storage = host.storage(client)?;
            let path = path.clone();
            let location = format!(
                "room transfer at {:#x}, label {:?}",
                room.wait_pc(),
                room.label()
            );
            self.io = Some(pool.spawn(move |cancel| {
                cancel.check()?;
                Ok(Completion::RoomModule(
                    crate::room::Room::read_module(storage.as_ref(), &path)
                        .with_context(|| location)?,
                ))
            })?);
            return Ok(());
        }
        if let Wait::LoadVoice(member) = &room.wait {
            let storage = host.storage(client)?;
            let member = member.clone();
            let location = format!("room VO at {:#x}, label {:?}", room.wait_pc(), room.label());
            self.io = Some(pool.spawn(move |cancel| {
                cancel.check()?;
                Ok(Completion::RoomVoice(
                    crate::room::VoiceTrack::load(storage.as_ref(), member)
                        .with_context(|| location)?,
                ))
            })?);
            return Ok(());
        }
        let skip = self.forward == Forward::All
            || input.buttons_down & buttons::CTRL != 0 && !self.settings.read_only_skip;
        if room.wait == Wait::Surface {
            let (incoming, tween) = room.surface_tween().context("missing surface rule")?;
            if self.room_rule.is_none() {
                let storage = host.storage(client)?;
                let incoming = incoming.to_owned();
                self.io = Some(pool.spawn(move |cancel| {
                    cancel.check()?;
                    Ok(Completion::RoomRule(
                        tween.rule,
                        crate::room::read_rule(storage.as_ref(), client, tween.rule, &incoming)?,
                    ))
                })?);
                return Ok(());
            }
            if !tween.done() {
                self.room.as_mut().unwrap().advance_surface(skip)?;
                self.dirty = true;
                return Ok(());
            }
            self.room
                .as_mut()
                .unwrap()
                .reply(&title.opening.script, &title.library, None)?;
            return self.room_presentation(host, client, pool, now);
        }
        match &room.wait {
            Wait::PlayEffect { lane, path } => self.sound.room_effect(host, client, *lane, path)?,
            Wait::StopEffect { lane, fade_steps } => {
                self.sound
                    .stop_room_effect(host, client, *lane, fade_steps.unwrap_or(0))?
            }
            _ => {}
        }
        match room.wait {
            Wait::Cover { step, steps, .. } if step < steps => {
                let Wait::Cover { step, .. } = &mut self.room.as_mut().unwrap().wait else {
                    unreachable!()
                };
                *step = if skip { steps } else { *step + 1 };
                self.dirty = true;
                return Ok(());
            }
            Wait::Delay(ms) if !skip && now.saturating_sub(self.entered) < u64::from(ms) => {
                return Ok(());
            }
            Wait::Cover { .. }
            | Wait::Delay(_)
            | Wait::PlayEffect { .. }
            | Wait::StopEffect { .. }
            | Wait::AutoRead => {
                let answer = (room.wait == Wait::AutoRead).then(|| i32::from(self.settings.auto));
                self.room
                    .as_mut()
                    .unwrap()
                    .reply(&title.opening.script, &title.library, answer)?;
                return self.room_presentation(host, client, pool, now);
            }
            _ => {}
        }
        let click = input.buttons_pressed & buttons::MOUSE_LEFT != 0;
        let (x, y) = (input.pointer_x, input.pointer_y);
        let action_menu = matches!(room.wait, Wait::Action(_) | Wait::Hotspot { .. });
        let command = if click && action_menu {
            title
                .room_maps
                .actions
                .iter()
                .find(|area| area.hit(x, y))
                .map(|area| area.id)
        } else {
            None
        };
        if !matches!(room.wait, Wait::Frame)
            && (input.buttons_pressed & buttons::F6 != 0 || command == Some(0xf03))
        {
            self.menu(Screen::Save, now);
            return Ok(());
        }
        if (input.buttons_pressed & buttons::F8 != 0 || command == Some(0xf04)) && self.has_save() {
            self.menu(Screen::Load, now);
            return Ok(());
        }
        if command == Some(0xf00) {
            self.menu(Screen::Settings, now);
            return Ok(());
        }
        let answer = match &room.wait {
            Wait::Frame => None,
            Wait::Message => {
                if !self.room_message_input(title, host, client, pool, input, now)? {
                    return Ok(());
                }
                None
            }
            wait => {
                let hit = title.room_maps.at(wait, x, y);
                if room.hover != hit {
                    self.room.as_mut().unwrap().hover = hit;
                    self.dirty = true;
                }
                if matches!(self.room.as_ref().unwrap().wait, Wait::Hotspot { .. })
                    && input.buttons_pressed & (buttons::ESCAPE | buttons::MOUSE_RIGHT) != 0
                {
                    Some(100)
                } else if click && hit.is_some() {
                    hit
                } else {
                    return Ok(());
                }
            }
        };
        let room = self.room.as_mut().unwrap();
        room.reply(&title.opening.script, &title.library, answer)?;
        self.room_presentation(host, client, pool, now)
    }

    pub(super) fn room_presentation(
        &mut self,
        host: &mut dyn HostServices,
        client: ClientId,
        pool: &TaskPool,
        now: u64,
    ) -> Result<()> {
        let room = self.room.as_mut().context("missing room presentation")?;
        self.entered = now;
        self.next_skip = now.saturating_add(220 - 2 * u64::from(self.settings.skip_speed));
        self.message_press_pending = false;
        self.voice_repeat = false;
        self.hover = None;
        self.visible = 0;
        if let Some(page) = &mut room.page {
            if let Some(path) = page.lip_curve.take() {
                let storage = host.storage(client)?;
                self.io = Some(pool.spawn(move |cancel| {
                    cancel.check()?;
                    let bytes = crate::profile::read(storage.as_ref(), &path, 128 << 10)?;
                    Ok(Completion::RoomMouth(crate::story::parse_mouth_curve(
                        &bytes,
                    )?))
                })?);
            } else {
                self.new_speech = Some(false);
            }
        }
        self.dirty = true;
        Ok(())
    }

    fn room_message_input(
        &mut self,
        title: &Title,
        host: &mut dyn HostServices,
        client: ClientId,
        pool: &TaskPool,
        input: InputFrame,
        now: u64,
    ) -> Result<bool> {
        let click = input.buttons_pressed & buttons::MOUSE_LEFT != 0;
        let enter = input.buttons_pressed & (buttons::ENTER | buttons::SPACE) != 0;
        let right = input.buttons_pressed & buttons::MOUSE_RIGHT != 0;
        let (x, y) = (input.pointer_x, input.pointer_y);
        if right || self.message_hidden && (click || enter) || click && ui::hide_message_at(x, y) {
            self.message_hidden = !self.message_hidden;
            self.message_press_pending = false;
            self.forward = Forward::Manual;
            self.dirty = true;
            return Ok(false);
        }
        if self.message_hidden {
            return Ok(false);
        }
        let hover = ui::button_at(x, y, self.collapsed);
        if hover != self.hover {
            self.hover = hover;
            self.dirty = true;
        }
        if click && let Some(button) = hover {
            if button.enabled(self, title) {
                self.toolbar(button, title, host, client, pool, now)?;
            }
            return Ok(false);
        }
        let room = self.room.as_ref().context("missing room")?;
        let page = room.page.as_ref().context("message wait without a page")?;
        let total = page.text.chars().count();
        let elapsed = now.saturating_sub(self.entered);
        let visible = self.settings.visible(&page.text, elapsed);
        if visible > self.visible {
            self.visible = visible;
            self.dirty = true;
        }
        let ctrl = input.buttons_down & buttons::CTRL != 0;
        let read = room.current_line_read();
        if ctrl && (!self.settings.read_only_skip || read)
            || self.forward == Forward::All
            || self.forward == Forward::Read && read
        {
            return Ok(now >= self.next_skip);
        }
        if self.forward == Forward::Auto && self.visible == total {
            let interval = 1 + (100 - self.settings.speed) as u64 / 2;
            if elapsed >= total as u64 * interval + 2000 - u64::from(self.settings.auto_speed) * 20
                && !self.sound.voice_busy(host, client)?
            {
                return Ok(true);
            }
        }
        Ok(self.message_acknowledged(
            total,
            enter,
            click,
            input.buttons_down & buttons::MOUSE_LEFT != 0,
        ))
    }
}
