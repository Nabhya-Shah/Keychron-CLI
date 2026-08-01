use serde::{Deserialize, Serialize};
use via_protocol::Keycode;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeymapEntry {
    pub name: String,
    pub raw: u16,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerData {
    pub name: String,
    pub rows: u8,
    pub cols: u8,
    pub keys: Vec<Vec<KeymapEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeymapFile {
    pub layers: Vec<LayerData>,
}

impl KeymapEntry {
    pub fn from_raw(raw: u16) -> Self {
        let kc = Keycode(raw);
        Self {
            name: kc.name(),
            raw,
            description: kc.description(),
        }
    }
}

impl LayerData {
    pub fn from_matrix(raw: Vec<Vec<u16>>) -> Self {
        let rows = raw.len() as u8;
        let cols = raw.first().map(|r| r.len()).unwrap_or(0) as u8;
        let keys = raw
            .into_iter()
            .map(|row| row.into_iter().map(KeymapEntry::from_raw).collect())
            .collect();
        Self {
            name: String::new(),
            rows,
            cols,
            keys,
        }
    }

    pub fn to_matrix(&self) -> Vec<Vec<u16>> {
        self.keys
            .iter()
            .map(|row| row.iter().map(|entry| entry.raw).collect())
            .collect()
    }
}
