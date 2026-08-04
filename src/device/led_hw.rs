use crate::device::DeviceError;
use crate::device::Result;
use futures_lite::future::block_on;
use nusb::transfer::Direction;

#[derive(Debug, Clone, Copy)]
pub enum LedMode {
    Write = 0x24,
    Direct = 0x25,
    Keyboard = 0x26,
}

#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn from_hex(hex: &str) -> Result<Self> {
        let hex = hex.trim_start_matches('#');
        if hex.len() != 6 {
            return Err(DeviceError::Protocol(format!(
                "Invalid hex color: {hex} (expected RRGGBB)"
            )));
        }
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|e| DeviceError::Protocol(format!("Invalid red: {e}")))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|e| DeviceError::Protocol(format!("Invalid green: {e}")))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|e| DeviceError::Protocol(format!("Invalid blue: {e}")))?;
        Ok(Self { r, g, b })
    }

    pub fn to_hex(self) -> String {
        format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

pub const VENDOR_ID: u16 = 0x3434;
pub const PRODUCT_ID_MOD: u16 = 0x02A0;
pub const INTERFACE_ID: u8 = 1;
pub const BATCH_SIZE: usize = 9;
pub const LED_COUNT: usize = 108;

pub fn check_firmware() -> Result<()> {
    let mut devices = nusb::list_devices()
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;

    let has_mod_fw = devices.any(|d| {
        d.vendor_id() == VENDOR_ID && d.product_id() == PRODUCT_ID_MOD
    });

    if has_mod_fw {
        Ok(())
    } else {
        Err(DeviceError::Protocol(
            "Per-key RGB requires modified QMK firmware (SRGBmods).\n\
             Current firmware uses PID 0x02A1 (stock).\n\
             Flash modified firmware from:\n\
             https://github.com/SRGBmods/QMK-Binaries/tree/main/QMK+VIA-Firmware/0.14.29-keychron\n\n\
             After flashing, the keyboard will enumerate as PID 0x02A0.".to_string()
        ))
    }
}

pub fn set_all_leds(color: Color) -> Result<()> {
    check_firmware()?;
    let device = find_keychron_device()?;
    let interface = device.claim_interface(INTERFACE_ID)
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;
    let out_ep = find_out_endpoint(&interface)?;

    for batch in (0..LED_COUNT).step_by(BATCH_SIZE) {
        let mut payload = [0u8; 30];
        payload[0] = LedMode::Write as u8;
        payload[1] = (batch / BATCH_SIZE) as u8;
        payload[2] = BATCH_SIZE as u8;
        for i in 0..BATCH_SIZE {
            let idx = 3 + i * 3;
            payload[idx] = color.r;
            payload[idx + 1] = color.g;
            payload[idx + 2] = color.b;
        }
        block_on(interface.interrupt_out(out_ep, payload.to_vec()))
            .into_result()
            .map_err(|e| DeviceError::IoFailed(e.to_string()))?;
    }

    Ok(())
}

pub fn set_key_led(key_id: usize, color: Color) -> Result<()> {
    check_firmware()?;
    if key_id >= LED_COUNT {
        return Err(DeviceError::Protocol(format!(
            "Key ID {key_id} out of range (0-{LED_COUNT})"
        )));
    }

    let device = find_keychron_device()?;
    let interface = device.claim_interface(INTERFACE_ID)
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;
    let out_ep = find_out_endpoint(&interface)?;

    let batch = key_id / BATCH_SIZE;
    let offset = key_id % BATCH_SIZE;

    let mut payload = [0u8; 30];
    payload[0] = LedMode::Write as u8;
    payload[1] = batch as u8;
    payload[2] = BATCH_SIZE as u8;
    let idx = 3 + offset * 3;
    payload[idx] = color.r;
    payload[idx + 1] = color.g;
    payload[idx + 2] = color.b;

    block_on(interface.interrupt_out(out_ep, payload.to_vec()))
        .into_result()
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;

    Ok(())
}

pub fn set_direct_mode() -> Result<()> {
    check_firmware()?;
    let device = find_keychron_device()?;
    let interface = device.claim_interface(INTERFACE_ID)
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;
    let out_ep = find_out_endpoint(&interface)?;

    let mut payload = [0u8; 30];
    payload[0] = LedMode::Direct as u8;
    payload[1] = 0x00;
    payload[2] = BATCH_SIZE as u8;

    block_on(interface.interrupt_out(out_ep, payload.to_vec()))
        .into_result()
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;

    Ok(())
}

pub fn set_keyboard_mode() -> Result<()> {
    check_firmware()?;
    let device = find_keychron_device()?;
    let interface = device.claim_interface(INTERFACE_ID)
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;
    let out_ep = find_out_endpoint(&interface)?;

    let mut payload = [0u8; 30];
    payload[0] = LedMode::Keyboard as u8;
    payload[1] = 0x00;
    payload[2] = BATCH_SIZE as u8;

    block_on(interface.interrupt_out(out_ep, payload.to_vec()))
        .into_result()
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;

    Ok(())
}

fn find_keychron_device() -> Result<nusb::Device> {
    let mut devices = nusb::list_devices()
        .map_err(|e| DeviceError::IoFailed(e.to_string()))?;

    devices
        .find(|d| d.vendor_id() == VENDOR_ID && d.product_id() == PRODUCT_ID_MOD)
        .ok_or_else(|| DeviceError::NotFound(
            "Modified Keychron firmware (PID 0x02A0) not found. Flash SRGBmods firmware first.".into()
        ))?
        .open()
        .map_err(|e| DeviceError::IoFailed(e.to_string()))
}

fn find_out_endpoint(interface: &nusb::Interface) -> Result<u8> {
    for alt in interface.descriptors() {
        for ep in alt.endpoints() {
            if ep.direction() == Direction::Out {
                return Ok(ep.address());
            }
        }
    }
    Err(DeviceError::Protocol(
        "No OUT endpoint found on interface 1".into()
    ))
}
