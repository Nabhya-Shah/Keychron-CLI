use crate::device::KeyboardHandle;
use crate::device::Result;

pub fn run() -> Result<()> {
    let handle = KeyboardHandle::open()?;
    let protocol = &handle.protocol;
    println!("Connected to Keychron K10 Pro (via-protocol)");

    match protocol.get_protocol_version() {
        Ok(v) => println!("VIA protocol version: {v}"),
        Err(e) => println!("get_protocol_version: {e} (continuing)"),
    }

    match protocol.get_layer_count() {
        Ok(n) => println!("Layers: {n}"),
        Err(e) => println!("get_layer_count: {e}"),
    }

    Ok(())
}
