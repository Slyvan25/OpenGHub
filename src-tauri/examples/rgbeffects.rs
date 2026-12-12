//! Read-only: dumps what 0x8071 (RGB Effects) reports for every zone and
//! effect — the raw `getInfo` replies, so effect ids and their capability
//! bytes can be read off devices with effects OpenGHub does not know yet.
//!
//!     cargo run --example rgbeffects
use openghub_lib::hidpp::ReportKind;
use openghub_lib::state::DeviceManager;

fn main() {
    let m = DeviceManager::new();
    for d in m.refresh() {
        let r = m.with_handle(&d.id, |h| {
            let idx = h.feature_index(0x8071)?;
            let dev = h.call(idx, 0, &[0xff, 0xff, 0], ReportKind::Long)?;
            println!("== {} ({:04x}) device: {:02x?}", d.name, d.product_id, dev.params);
            for zone in 0..dev.param(2) {
                let z = h.call(idx, 0, &[zone, 0xff, 0], ReportKind::Long)?;
                println!("  zone {zone}: {:02x?}", z.params);
                for e in 0..z.param(4) {
                    let info = h.call(idx, 0, &[zone, e, 0], ReportKind::Long)?;
                    println!("    effect index {e}: {:02x?}", info.params);
                }
            }
            Ok(())
        });
        if let Err(e) = r {
            println!("== {}: {e}", d.name);
        }
    }
}
