use super::*;
fn input(p: u64, x: i32, y: i32) -> InputFrame {
    InputFrame {
        buttons_down: p,
        buttons_pressed: p,
        pointer_x: x,
        pointer_y: y,
    }
}
#[test]
fn clicking_a_caption_does_not_zero_a_bus_and_drag_is_captured() {
    let mut d = Data::default();
    let mut panel = Panel::default();
    let click = buttons::MOUSE_LEFT;
    panel.edit(&mut d, input(click, 42, 260), false);
    assert_eq!(d.settings.volume[1], 70);
    panel.edit(&mut d, input(click, 665, 260), false);
    assert_eq!(d.settings.volume[1], 50);
    panel.edit(
        &mut d,
        InputFrame {
            buttons_pressed: 0,
            ..input(click, 999, 315)
        },
        false,
    );
    assert_eq!(d.settings.volume[1], 100);
    assert!(d.settings.audible[1]);
    panel.edit(&mut d, input(0, 75, 260), false);
    panel.edit(&mut d, input(buttons::LEFT, 75, 260), false);
    assert_eq!(d.settings.volume[1], 95);
    panel.edit(&mut d, input(click, 961, 265), false);
    assert_eq!(d.gain(0, 0), 0.);
}
#[test]
fn confirm_cancel_and_defaults_do_not_reset_read_or_route_state() {
    let mut d = Data::default();
    let mut p = Panel::default();
    let mut f = Flow::new(1, true);
    f.pages = 33;
    d.mark_read(&f);
    let click = buttons::MOUSE_LEFT;
    p.edit(&mut d, input(click, 591, 525), false);
    assert!(!d.settings.movies);
    p.edit(&mut d, input(click, 1150, 470), false);
    p.edit(&mut d, input(buttons::ENTER, 1150, 470), false);
    assert!(!d.settings.movies && !p.reset);
    p.edit(&mut d, input(click, 1150, 470), false);
    p.edit(&mut d, input(buttons::LEFT, 1150, 470), false);
    p.edit(&mut d, input(buttons::ENTER, 1150, 470), false);
    assert!(d.has_read(&f) && d.settings.movies && !p.reset);
    assert!(p.edit(&mut d, input(0, 0, 0), true));
}
#[test]
fn voice_strips_use_recording_identity_and_both_master_switches() {
    let mut d = Data::default();
    assert_eq!(d.actor("silky/voice/VI0123.OGG"), 7);
    assert_eq!(d.actor("silky/voice/VH0123.OGG"), 8);
    assert_eq!(d.actor("silky/voice/VX0123.OGG"), 9);
    let expected = d.gain(1, 0);
    assert_eq!(expected, 1.);
    assert!(d.gain(1, 1) < expected);
    Speaker(1).set(&mut d, None);
    assert_eq!(d.gain(1, 1), 0.);
    assert_eq!(d.gain(1, 0), expected);
    Bus(3).set(&mut d, None);
    assert_eq!(d.gain(1, 0), 0.);
    assert!(d.gain(2, 0) > 0.);
    Bus(0).set(&mut d, None);
    assert_eq!(d.gain(2, 0), 0.);
}
#[test]
fn instant_and_punctuation_are_independent_of_auto_and_movie_flags() {
    let mut d = Data::default();
    let mut p = Panel::default();
    for (x, y) in [(550, 600), (110, 680), (475, 680), (785, 680)] {
        p.edit(&mut d, input(buttons::MOUSE_LEFT, x, y), false);
    }
    assert!(!d.settings.progressive && !d.settings.punctuation);
    assert!(d.settings.movies && d.settings.read_only_skip && d.settings.auto_voice_wait);
    assert_eq!(
        MessageClock::default().reveal(&d.settings, "甲、乙", 0, 0),
        3
    );
}
