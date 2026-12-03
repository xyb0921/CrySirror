use super::*;
use crate::story::Scene;

#[test]
fn input_uses_authored_hit_rects_and_numbered_pixels_without_advancing_blank_cells() {
    let mut bytes = vec![0u8; (CANVAS[0] * CANVAS[1]) as usize];
    bytes[4 * 1280 + 7] = 3;
    bytes[4 * 1280 + 8] = 255;
    let masks = BTreeMap::from([("map".to_owned(), bytes)]);
    let actions = vec![
        Area {
            id: 0,
            rect: [10, 11, 20, 30],
        },
        Area {
            id: 1,
            rect: [40, 41, 10, 10],
        },
        Area {
            id: 256,
            rect: [1100, 680, 52, 38],
        },
    ];
    let hotspot_controls = vec![Area {
        id: 256,
        rect: [1090, 660, 78, 57],
    }];
    let maps = Maps {
        masks,
        actions,
        hotspot_controls,
        highlights: Default::default(),
    };
    let wait = Wait::Action([true, false, false, false]);
    assert_eq!(maps.at(&wait, 10, 11), Some(1));
    for (x, y) in [(30, 11), (40, 41), (0, -1)] {
        assert_eq!(maps.at(&wait, x, y), None);
    }
    let wait = Wait::Hotspot {
        member: "map".into(),
        count: 4,
    };
    assert_eq!(maps.at(&wait, 7, 4), Some(3));
    assert_eq!(maps.at(&wait, 1101, 682), Some(100));
    assert_eq!(maps.at(&wait, 1091, 661), Some(100));
    for (x, y) in [(6, 4), (8, 4), (1280, 4), (0, 720), (-1, 0)] {
        assert_eq!(maps.at(&wait, x, y), None);
    }
}

#[test]
#[ignore = "needs original Kimaten MES and LIB files"]
fn installed_menu_cancel_and_positive_click_follow_the_real_script() {
    let d = std::path::PathBuf::from(std::env::var_os("KIMATEN_SCENE_SCRIPTS").unwrap());
    let load = |n: &str| Module::parse(n, std::fs::read(d.join(n)).unwrap()).unwrap();
    let script = load("01.MES");
    let library = Library::load(load("LIBLARY.LIB")).unwrap();
    let scene = Scene {
        background: "silky/layer/BG009_03.AKB".into(),
        ..Scene::default()
    };
    let mut room = Room::enter(&script, &library, &scene).unwrap();
    let settle = |room: &mut Room| {
        for _ in 0..32 {
            if room.wait != Wait::Frame {
                return;
            }
            room.reply(&script, &library, None).unwrap();
        }
        panic!("room did not reach an input wait");
    };
    let action = Wait::Action([true, false, false, false]);
    settle(&mut room);
    let roundtrip = |room: &Room| {
        let bytes = room.checkpoint().unwrap();
        let restored = Room::decode_checkpoint(&bytes).unwrap();
        restored.validate(&script, &library).unwrap();
        assert_eq!(restored.checkpoint().unwrap(), bytes);
        let mut damaged = bytes;
        *damaged.last_mut().unwrap() ^= 1;
        assert!(Room::decode_checkpoint(&damaged).is_err());
        restored
    };
    room = roundtrip(&room);
    assert_eq!(room.wait, action);
    assert_eq!((room.vm.pc, room.scene.music), (0xa3c8, Some(1)));
    assert!(room.reply(&script, &library, Some(2)).is_err());
    for answer in [100, 4] {
        room.reply(&script, &library, Some(1)).unwrap();
        settle(&mut room);
        assert_eq!((room.vm.pc, room.vm.label), (0xa4b4, Some(145)));
        assert_eq!(
            room.wait,
            Wait::Hotspot {
                member: "BG009_03_A.CAREA".into(),
                count: 4
            }
        );
        room = roundtrip(&room);
        room.reply(&script, &library, Some(answer)).unwrap();
        settle(&mut room);
        if answer == 100 {
            assert_eq!(room.wait, action);
            assert_eq!(room.vm.vars.byte(106), 0);
        }
    }
    let page = room.page.as_ref().unwrap();
    assert_eq!(room.vm.label, Some(149));
    assert!(page.text.chars().count() > 4);
    assert_eq!(page.voice.as_deref(), Some("silky/voice/KT_A0024.OGG"));
    assert_eq!(page.lip_curve.as_deref(), Some("silky/data/KT_A0024.CSV"));
    assert_eq!(page.scene.pose, Some(147));
    assert_eq!(page.scene.standing_x(), 400.0);
    assert_eq!(
        page.scene.portrait.as_deref(),
        Some("silky/data/TB00_H0007.PSB")
    );
    room = roundtrip(&room);
    room.reply(&script, &library, None).unwrap();
    assert_eq!(room.vm.label, Some(150));
    for _ in 0..96 {
        if matches!(room.wait, Wait::Action(_)) {
            break;
        }
        assert!(matches!(room.wait, Wait::Message | Wait::Frame));
        room.reply(&script, &library, None).unwrap();
    }
    assert_eq!(room.wait, Wait::Action([true, true, false, false]));
    assert_eq!(room.vm.vars.byte(106), 1);
    assert_eq!(room.scene.background, "silky/layer/BG009_04.AKB");
    let mut restored = roundtrip(&room);
    restored.vm.pc += 1;
    assert!(restored.validate(&script, &library).is_err());
}
