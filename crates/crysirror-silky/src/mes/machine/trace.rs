//! Optional local execution evidence for the installed-script test. The runtime
//! and its public artifacts never write script traces or read this variable.
use super::{Instruction, Machine};
use anyhow::{Context, Result};
use std::{
    cell::RefCell,
    fs::File,
    io::{BufWriter, Write},
};

thread_local! {
    static OUTPUT: RefCell<Option<BufWriter<File>>> = const { RefCell::new(None) };
}

pub(crate) struct Capture;

pub(crate) fn capture_from_env() -> Result<Capture> {
    if let Some(path) = std::env::var_os("KIMATEN_MES_TRACE") {
        let file = File::create_new(path).context("create a new private MES trace")?;
        OUTPUT.with(|sink| sink.replace(Some(BufWriter::new(file))));
    }
    Ok(Capture)
}

impl Drop for Capture {
    fn drop(&mut self) {
        OUTPUT.with(|sink| sink.borrow_mut().take());
    }
}

pub(super) fn instruction(
    vm: &Machine,
    module: &str,
    ins: Instruction<'_>,
    frame: Option<i32>,
) -> Result<()> {
    OUTPUT.with_borrow_mut(|sink| {
        if let Some(file) = sink {
            let mut row = serde_json::json!({"module": module, "pc": vm.pc, "label": vm.label,
                "function": frame, "op": ins.op, "immediate": ins.integer});
            if matches!(ins.op, 0x14 | 0x17 | 0x18 | 0x19) {
                row["state"] = vm.context();
            }
            serde_json::to_writer(&mut *file, &row)?;
            file.write_all(b"\n")?;
            if ins.op == 0x19 {
                file.flush()?;
            }
        }
        Ok(())
    })
}
