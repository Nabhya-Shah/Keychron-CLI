use keychron_k10_pro_ctl::config::keymap::{KeymapEntry, LayerData, KeymapFile};

#[test]
fn keycode_name_basic_keys() {
    assert_eq!(KeymapEntry::from_raw(0x04).name, "A");
    assert_eq!(KeymapEntry::from_raw(0x1E).name, "1");
    assert_eq!(KeymapEntry::from_raw(0x29).name, "Esc");
    assert_eq!(KeymapEntry::from_raw(0x2C).name, "Space");
    assert_eq!(KeymapEntry::from_raw(0xE0).name, "LCtrl");
}

#[test]
fn keycode_name_transparent_none() {
    assert_eq!(KeymapEntry::from_raw(0x0000).name, "NONE");
    assert_eq!(KeymapEntry::from_raw(0x0001).name, "TRNS");
}

#[test]
fn keycode_name_preserves_raw() {
    let entry = KeymapEntry::from_raw(32516);
    assert_eq!(entry.raw, 32516);
    assert!(entry.name.starts_with("0x") || entry.name == "TRNS" || entry.name == "NONE");
}

#[test]
fn layer_round_trip() {
    let raw = vec![
        vec![0x04u16, 0x05, 0x06],
        vec![0x29, 0x28, 0x2A],
    ];
    let layer = LayerData::from_matrix(raw.clone());
    assert_eq!(layer.rows, 2);
    assert_eq!(layer.cols, 3);
    assert_eq!(layer.to_matrix(), raw);
}

#[test]
fn keymap_file_round_trip() {
    let json = r#"
    {
      "layers": [
        {
          "name": "Layer 0",
          "rows": 2,
          "cols": 3,
          "keys": [
            [{"name": "A", "raw": 4, "description": "Character A"}, {"name": "B", "raw": 5, "description": "Character B"}, {"name": "C", "raw": 6, "description": "Character C"}],
            [{"name": "Esc", "raw": 41, "description": "Escape"}, {"name": "TRNS", "raw": 1, "description": "Transparent"}, {"name": "Bksp", "raw": 42, "description": "Backspace"}]
          ]
        }
      ]
    }
    "#;
    let parsed: KeymapFile = serde_json::from_str(json).unwrap();
    assert_eq!(parsed.layers.len(), 1);
    assert_eq!(parsed.layers[0].keys.len(), 2);
    assert_eq!(parsed.layers[0].keys[0][0].raw, 4);
    assert_eq!(parsed.layers[0].keys[0][0].name, "A");
}
