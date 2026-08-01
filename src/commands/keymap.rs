use crate::config::keymap::{KeymapEntry, KeymapFile, LayerData};
use crate::device::{KeyboardHandle, DeviceError, Result};

const EXPECTED_ROWS: usize = 6;
const EXPECTED_COLS: usize = 21;

fn validate_matrix(layers: &[LayerData]) -> Result<()> {
    for (i, layer) in layers.iter().enumerate() {
        let rows = layer.keys.len();
        if rows != EXPECTED_ROWS {
            return Err(DeviceError::Protocol(format!(
                "Layer {i} has {rows} rows, expected {EXPECTED_ROWS}"
            )));
        }
        for (r, row) in layer.keys.iter().enumerate() {
            if row.len() != EXPECTED_COLS {
                return Err(DeviceError::Protocol(format!(
                    "Layer {i} row {r} has {} keys, expected {EXPECTED_COLS}",
                    row.len()
                )));
            }
        }
    }
    Ok(())
}

pub fn get(output: Option<String>) -> Result<()> {
    let handle = KeyboardHandle::open()?;
    let protocol = &handle.protocol;
    let layers = protocol.get_layer_count()
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;
    let raw_keymap = protocol.read_entire_keymap(layers, EXPECTED_ROWS as u8, EXPECTED_COLS as u8)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    let mut keymap_file = KeymapFile { layers: Vec::new() };
    for (layer_idx, layer_raw) in raw_keymap.into_iter().enumerate() {
        let mut layer_data = LayerData {
            name: format!("Layer {layer_idx}"),
            rows: EXPECTED_ROWS as u8,
            cols: EXPECTED_COLS as u8,
            keys: Vec::new(),
        };
        for row in layer_raw {
            let key_entries: Vec<KeymapEntry> = row
                .into_iter()
                .map(KeymapEntry::from_raw)
                .collect();
            layer_data.keys.push(key_entries);
        }
        keymap_file.layers.push(layer_data);
    }

    let json = serde_json::to_string_pretty(&keymap_file)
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
    let keymap_file: KeymapFile = serde_json::from_str(&json)
        .map_err(|e| DeviceError::Protocol(format!("JSON parse error: {e}")))?;

    validate_matrix(&keymap_file.layers)?;

    let handle = KeyboardHandle::open()?;
    let protocol = &handle.protocol;
    for (layer_idx, layer_data) in keymap_file.layers.iter().enumerate() {
        let raw_matrix = layer_data.to_matrix();
        for (row, row_keys) in raw_matrix.iter().enumerate() {
            for (col, &keycode) in row_keys.iter().enumerate() {
                protocol.set_keycode(layer_idx as u8, row as u8, col as u8, keycode)
                    .map_err(|e| DeviceError::Protocol(e.to_string()))?;
            }
        }
        eprintln!("Layer {layer_idx} uploaded");
    }
    println!("Keymap uploaded successfully ({})", keymap_file.layers.len());
    Ok(())
}

pub fn reset() -> Result<()> {
    let _handle = KeyboardHandle::open()?;
    println!("Keymap reset — use Fn+J+Z for factory reset, or re-upload a saved keymap");
    Ok(())
}
