use keychron_k10_pro_ctl::config::r#macro::{Macro, MacroAction, MacrosFile, encode_macros, decode_macros};

#[test]
fn encode_single_keycode() {
    let macros = vec![Macro { actions: vec![MacroAction::Tap { keycode: 4 }] }];
    let encoded = encode_macros(&macros, 32).unwrap();
    // keycode 4, null terminator for macro, padding
    assert_eq!(&encoded[..2], &[4u8, 0u8]);
}

#[test]
fn encode_delay() {
    let macros = vec![Macro { actions: vec![MacroAction::Delay { duration_ms: 100 }] }];
    let encoded = encode_macros(&macros, 32).unwrap();
    // "100" = [49, 48, 48], then null
    assert_eq!(&encoded[..4], &[49u8, 48, 48, 0]);
}

#[test]
fn encode_multiple_macros() {
    let macros = vec![
        Macro { actions: vec![MacroAction::Tap { keycode: 4 }] },
        Macro { actions: vec![MacroAction::Tap { keycode: 5 }] },
    ];
    let encoded = encode_macros(&macros, 32).unwrap();
    // macro1: [4, 0], macro2: [5, 0]
    assert_eq!(&encoded[..4], &[4u8, 0, 5, 0]);
}

#[test]
fn round_trip_with_delays() {
    let original = MacrosFile {
        macros: vec![
            Macro {
                actions: vec![
                    MacroAction::Tap { keycode: 4 },
                    MacroAction::Delay { duration_ms: 100 },
                    MacroAction::Tap { keycode: 5 },
                ],
            },
            Macro {
                actions: vec![
                    MacroAction::Tap { keycode: 20 },
                    MacroAction::Delay { duration_ms: 50 },
                    MacroAction::Tap { keycode: 26 },
                ],
            },
        ],
    };
    let encoded = encode_macros(&original.macros, 64).unwrap();
    let decoded = decode_macros(&encoded, 2).unwrap();
    assert_eq!(decoded.macros.len(), 2);
    assert_eq!(decoded.macros[0].actions.len(), 3);
    match &decoded.macros[0].actions[0] {
        MacroAction::Tap { keycode } => assert_eq!(*keycode, 4),
        _ => panic!("Expected Tap"),
    }
    match &decoded.macros[0].actions[1] {
        MacroAction::Delay { duration_ms } => assert_eq!(*duration_ms, 100),
        _ => panic!("Expected Delay"),
    }
    match &decoded.macros[0].actions[2] {
        MacroAction::Tap { keycode } => assert_eq!(*keycode, 5),
        _ => panic!("Expected Tap"),
    }
    assert_eq!(decoded.macros[1].actions.len(), 3);
}

#[test]
fn decode_empty_macros() {
    let data = vec![0u8; 32];
    let decoded = decode_macros(&data, 16).unwrap();
    assert_eq!(decoded.macros.len(), 16);
    assert!(decoded.macros.iter().all(|m| m.is_empty()));
}
