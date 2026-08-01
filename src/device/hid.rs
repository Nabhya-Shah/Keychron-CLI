use hidapi::{HidApi, HidDevice};
use thiserror::Error;

const VID: u16 = 0x3434;
const PID: u16 = 0x02a1;
const INTERFACE: i32 = 1;
const TIMEOUT_MS: i32 = 2000;

#[derive(Error, Debug)]
pub enum DeviceError {
    #[error("HID device not found: {0}")]
    NotFound(String),
    #[error("Failed to open HID device: {0}")]
    OpenFailed(String),
    #[error("HID read/write failed: {0}")]
    IoFailed(String),
    #[error("Unexpected response from device")]
    UnexpectedResponse,
    #[error("Protocol error: {0}")]
    Protocol(String),
}

pub type Result<T> = std::result::Result<T, DeviceError>;

impl From<std::io::Error> for DeviceError {
    fn from(e: std::io::Error) -> Self {
        DeviceError::IoFailed(e.to_string())
    }
}

pub struct Device {
    device: HidDevice,
}

impl Device {
    pub fn open() -> Result<Self> {
        let api = HidApi::new().map_err(|e| DeviceError::OpenFailed(e.to_string()))?;

        for device_info in api.device_list() {
            if device_info.vendor_id() == VID
                && device_info.product_id() == PID
                && device_info.interface_number() == INTERFACE
            {
                let dev = api
                    .open_path(device_info.path())
                    .map_err(|e| DeviceError::OpenFailed(e.to_string()))?;
                return Ok(Self { device: dev });
            }
        }

        for device_info in api.device_list() {
            if device_info.vendor_id() == VID && device_info.product_id() == PID {
                let dev = api
                    .open(device_info.vendor_id(), device_info.product_id())
                    .map_err(|e| DeviceError::OpenFailed(e.to_string()))?;
                let _ = dev.set_blocking_mode(true);
                return Ok(Self { device: dev });
            }
        }

        Err(DeviceError::NotFound(format!(
            "Keychron K10 Pro not found (VID:PID {:04x}:{:04x}, interface {})",
            VID, PID, INTERFACE
        )))
    }

    pub fn write(&self, data: &[u8]) -> Result<usize> {
        let written = self
            .device
            .write(data)
            .map_err(|e| DeviceError::IoFailed(format!("write: {e}")))?;
        Ok(written)
    }

    pub fn read(&self, buf: &mut [u8]) -> Result<usize> {
        let n = self
            .device
            .read_timeout(buf, TIMEOUT_MS)
            .map_err(|e| DeviceError::IoFailed(format!("read: {e}")))?;
        if n == 0 {
            return Err(DeviceError::UnexpectedResponse);
        }
        Ok(n)
    }

    pub fn send_command(&self, cmd: &[u8], resp: &mut [u8]) -> Result<usize> {
        self.write(cmd)?;
        self.read(resp)
    }

    pub fn send_command_u8(&self, cmd: &[u8]) -> Result<u8> {
        let mut resp = [0u8; 64];
        let _n = self.send_command(cmd, &mut resp)?;
        Ok(resp[0])
    }
}
