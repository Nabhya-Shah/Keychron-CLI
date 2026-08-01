use via_protocol::{ViaCommand, ViaCommandId};
use crate::config::r#macro::{MacrosFile, decode_macros, encode_macros};
use crate::device::{KeyboardHandle, DeviceError, Result};

fn read_macro_buffer(device: &via_protocol::device::KeyboardDevice, size: u16) -> Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(size as usize);
    let chunk_size: u16 = 28;
    let mut offset: u16 = 0;

    while offset < size {
        let remaining = (size - offset) as usize;
        let this_chunk = chunk_size.min(remaining as u16) as u8;
        let cmd_data = vec![(offset >> 8) as u8, (offset & 0xFF) as u8, this_chunk];
        let resp = device
            .send_command(&ViaCommand::with_data(
                ViaCommandId::DynamicKeymapMacroGetBuffer,
                &cmd_data,
            ))
            .map_err(|e| DeviceError::Protocol(e.to_string()))?;
        let payload_start = 4;
        let end = (payload_start + this_chunk as usize).min(resp.len());
        buf.extend_from_slice(&resp[payload_start..end]);
        offset += this_chunk as u16;
    }

    Ok(buf)
}

fn write_macro_buffer(device: &via_protocol::device::KeyboardDevice, data: &[u8]) -> Result<()> {
    let chunk_size: usize = 28;
    let mut offset: usize = 0;

    while offset < data.len() {
        let remaining = data.len() - offset;
        let this_chunk = chunk_size.min(remaining) as u8;
        let mut cmd_data = vec![(offset >> 8) as u8, (offset & 0xFF) as u8, this_chunk];
        cmd_data.extend_from_slice(&data[offset..offset + this_chunk as usize]);

        device
            .send_command(&ViaCommand::with_data(
                ViaCommandId::DynamicKeymapMacroSetBuffer,
                &cmd_data,
            ))
            .map_err(|e| DeviceError::Protocol(e.to_string()))?;

        offset += this_chunk as usize;
    }

    Ok(())
}

pub fn get(output: Option<String>) -> Result<()> {
    let handle = KeyboardHandle::open()?;
    let count = handle.protocol.get_macro_count()
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;
    let buf_size = handle.protocol.get_macro_buffer_size()
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    let raw = read_macro_buffer(handle.device, buf_size)?;
    let macros = decode_macros(&raw, count as usize)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    let json = serde_json::to_string_pretty(&macros)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;
    match output {
        Some(path) => std::fs::write(&path, json)
            .map_err(|e| DeviceError::IoFailed(e.to_string()))?,
        None => println!("{json}"),
    }
    Ok(())
}

pub fn set(input: String) -> Result<()> {
    let json = std::fs::read_to_string(&input)
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;
    let macros: MacrosFile = serde_json::from_str(&json)
        .map_err(|e| DeviceError::Protocol(format!("JSON parse error: {e}")))?;

    let handle = KeyboardHandle::open()?;
    let count = handle.protocol.get_macro_count()
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;
    let buf_size = handle.protocol.get_macro_buffer_size()
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    let encoded = encode_macros(&macros.macros, buf_size as usize)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    write_macro_buffer(handle.device, &encoded)?;

    // Save to EEPROM
    handle.device
        .send_command(&ViaCommand::with_data(ViaCommandId::CustomSave, &[0x00]))
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    println!("Macros uploaded ({count} macros, {buf_size} bytes)");
    Ok(())
}
