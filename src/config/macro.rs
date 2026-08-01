use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Error)]
pub enum MacroError {
    #[error("Invalid delay value: {0} (max 65535ms)")]
    InvalidDelay(u32),
    #[error("Macro buffer overflow: {0} bytes exceeds {1} byte limit")]
    BufferOverflow(usize, usize),
    #[error("Keycode out of range: {0} (max 255 for macro buffer)")]
    KeycodeOutOfRange(u16),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MacroAction {
    Tap { keycode: u16 },
    Delay { duration_ms: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Macro {
    pub actions: Vec<MacroAction>,
}

impl Macro {
    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacrosFile {
    pub macros: Vec<Macro>,
}

impl MacrosFile {
    pub fn empty(count: usize) -> Self {
        Self {
            macros: vec![Macro { actions: vec![] }; count],
        }
    }
}

pub fn encode_macros(macros: &[Macro], buffer_size: usize) -> Result<Vec<u8>, MacroError> {
    let mut buf = Vec::with_capacity(buffer_size);
    buf.reserve(buffer_size);

    for macro_def in macros {
        if buf.len() >= buffer_size {
            return Err(MacroError::BufferOverflow(buf.len(), buffer_size));
        }
        for action in &macro_def.actions {
            match action {
                MacroAction::Tap { keycode } => {
                    if *keycode > 255 {
                        return Err(MacroError::KeycodeOutOfRange(*keycode));
                    }
                    if buf.len() >= buffer_size {
                        return Err(MacroError::BufferOverflow(buf.len(), buffer_size));
                    }
                    buf.push(*keycode as u8);
                }
                MacroAction::Delay { duration_ms } => {
                    if *duration_ms > 65535 {
                        return Err(MacroError::InvalidDelay(*duration_ms));
                    }
                    let delay_str = duration_ms.to_string();
                    if buf.len() + delay_str.len() + 1 > buffer_size {
                        return Err(MacroError::BufferOverflow(
                            buf.len() + delay_str.len() + 1,
                            buffer_size,
                        ));
                    }
                    for byte in delay_str.bytes() {
                        buf.push(byte);
                    }
                    buf.push(0);
                }
            }
        }
        if buf.len() >= buffer_size {
            return Err(MacroError::BufferOverflow(buf.len(), buffer_size));
        }
        buf.push(0);
    }

    buf.resize(buffer_size, 0);
    Ok(buf)
}

fn is_ascii_digit(b: u8) -> bool {
    b.is_ascii_digit()
}

pub fn decode_macros(data: &[u8], count: usize) -> Result<MacrosFile, MacroError> {
    let mut macros = Vec::with_capacity(count);
    let mut current_actions = Vec::new();
    let mut i = 0;

    while i < data.len() && macros.len() < count {
        let byte = data[i];

        if byte == 0 {
            macros.push(Macro {
                actions: std::mem::take(&mut current_actions),
            });
            i += 1;
        } else if is_ascii_digit(byte) {
            // Potential delay: look for ASCII digits followed by null
            let mut delay_str = Vec::new();
            let mut j = i;
            while j < data.len() && is_ascii_digit(data[j]) {
                delay_str.push(data[j]);
                j += 1;
            }
            if j < data.len() && data[j] == 0 {
                let delay_str = String::from_utf8_lossy(&delay_str);
                let duration = delay_str.parse::<u32>().unwrap_or(0);
                current_actions.push(MacroAction::Delay { duration_ms: duration });
                i = j + 1;
            } else {
                current_actions.push(MacroAction::Tap { keycode: byte as u16 });
                i += 1;
            }
        } else {
            current_actions.push(MacroAction::Tap { keycode: byte as u16 });
            i += 1;
        }
    }

    if !current_actions.is_empty() {
        macros.push(Macro {
            actions: current_actions,
        });
    }

    while macros.len() < count {
        macros.push(Macro { actions: vec![] });
    }

    Ok(MacrosFile { macros })
}
