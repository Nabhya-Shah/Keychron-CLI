pub mod hid;
pub mod led_hw;
pub use hid::{Device, DeviceError, Result};

use via_protocol::{
    ViaProtocol,
    device::{discover_keyboards, KeyboardDevice},
};
use hidapi::HidApi;

pub struct KeyboardHandle {
    pub protocol: ViaProtocol<'static>,
    pub device: &'static KeyboardDevice,
}

impl KeyboardHandle {
    pub fn open() -> Result<Self> {
        let api = HidApi::new().map_err(|e| DeviceError::OpenFailed(e.to_string()))?;
        let via_keyboards = discover_keyboards(&api);
        for info in &via_keyboards {
            if info.vendor_id == 0x3434 && info.product_id == 0x02a1 {
                let dev = KeyboardDevice::open(&api, info.clone())
                    .map_err(|e| DeviceError::OpenFailed(e.to_string()))?;
                let dev_box = Box::new(dev);
                let dev_leak: &'static KeyboardDevice = Box::leak(dev_box);
                let protocol = ViaProtocol::new(dev_leak);
                return Ok(Self {
                    protocol,
                    device: dev_leak,
                });
            }
        }
        Err(DeviceError::NotFound(
            "K10 Pro not found via VIA discovery — run `info` first".into(),
        ))
    }
}
