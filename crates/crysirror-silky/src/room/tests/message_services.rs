use super::*;

fn integers(code: &mut Vec<u8>, values: &[i32]) {
    for v in values {
        code.push(0x32);
        code.extend(v.to_be_bytes());
    }
}

fn call(code: &mut Vec<u8>, values: &[i32]) {
    integers(code, values);
    code.push(0x18);
}

fn banks(code: &mut Vec<u8>, first: &str, second: &str) {
    for name in [second, first] {
        code.push(0x33);
        code.extend(name.as_bytes());
        code.push(0);
    }
    call(code, &[6, 10, 29]);
}

pub(in crate::room) fn scenario(body: Vec<u8>) -> Result<Module> {
    let count = crate::story::MESSAGES as u32 + 1;
    let mut bytes = count.to_le_bytes().to_vec();
    bytes.extend([0; 4]);
    for i in 0..count {
        bytes.extend((5 * i).to_le_bytes());
    }
    for i in 0..count {
        bytes.push(0x19);
        bytes.extend(i.to_be_bytes());
    }
    bytes.extend(body);
    bytes.push(0);
    Module::parse("SYNTHETIC.MES", bytes)
}

#[test]
fn repeated_load_keeps_the_player_and_a_changed_pair_retires_after_fade() -> Result<()> {
    let mut body = vec![];
    banks(&mut body, "a.psb", "b.psb");
    call(&mut body, &[9, 10, 29]);
    banks(&mut body, "a.psb", "b.psb");
    banks(&mut body, "c.psb", "d.psb");
    call(&mut body, &[9, 10, 29]);
    call(&mut body, &[11, 10, 29]);
    body.extend(b"\x0bHello\0");
    call(&mut body, &[3, 22]);
    let script = scenario(body)?;
    let lib = Library::load(Module::parse("SYNTHETIC.LIB", vec![0; 9])?)?;
    let mut r = Room::enter(
        &script,
        &lib,
        &Scene {
            background: "silky/layer/ROOM.AKB".into(),
            ..Default::default()
        },
    )?;
    assert_eq!(r.wait, Wait::MessageFaceLoad);
    assert_eq!(r.face_generation, 1);
    r.reply(&script, &lib, None)?;
    assert_eq!(
        r.wait,
        Wait::MessageFaceFade {
            show: true,
            step: 0,
            steps: 16
        }
    );
    assert!(r.reply(&script, &lib, None).is_err());
    r.wait = Wait::MessageFaceFade {
        show: true,
        step: 16,
        steps: 16,
    };
    r.reply(&script, &lib, None)?;
    assert_eq!(r.wait, Wait::MessageFaceLoad);
    assert_eq!(r.face_generation, 1);
    assert!(r.outgoing_face.is_none());
    r.reply(&script, &lib, None)?;
    assert_eq!(r.face_generation, 2);
    assert_eq!(r.outgoing_face.as_ref().unwrap().generation, 1);
    r.reply(&script, &lib, None)?;
    assert_eq!(
        r.wait,
        Wait::MessageFaceFade {
            show: true,
            step: 0,
            steps: 8
        }
    );
    r.wait = Wait::MessageFaceFade {
        show: true,
        step: 8,
        steps: 8,
    };
    r.reply(&script, &lib, None)?;
    assert!(r.outgoing_face.is_none());
    assert_eq!(
        r.wait,
        Wait::MessageFaceFade {
            show: false,
            step: 0,
            steps: 16
        }
    );
    r.wait = Wait::MessageFaceFade {
        show: false,
        step: 16,
        steps: 16,
    };
    r.reply(&script, &lib, None)?;
    assert!(r.message_face.is_none());
    assert_eq!(r.wait, Wait::Message);
    Room::decode_checkpoint(&r.checkpoint()?)?.validate(&script, &lib)?;
    Ok(())
}

#[test]
fn unsupported_service_preserves_the_module_operands_and_variable_context() -> Result<()> {
    let mut body = vec![];
    integers(&mut body, &[77, 3]);
    body.push(0x0c);
    call(&mut body, &[423, 9999, 29]);
    let script = scenario(body)?;
    let lib = Library::load(Module::parse("SYNTHETIC.LIB", vec![0; 9])?)?;
    let error = Room::enter(&script, &lib, &Scene::default())
        .err()
        .context("expected explicit failure")?
        .to_string();
    for marker in [
        "SYNTHETIC.MES:",
        "unsupported syscall 29",
        "423",
        "9999",
        "byte_variables",
        "[3,77]",
        "calls",
    ] {
        assert!(error.contains(marker), "{marker}: {error}");
    }
    Ok(())
}
