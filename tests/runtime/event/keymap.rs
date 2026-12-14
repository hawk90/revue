//! KeyMap tests

use revue::event::{Key, KeyBinding, KeyMap};

/// Every variant is its own key: no two compare equal.
#[test]
fn every_key_variant_differs_from_every_other() {
    let keys = [
        Key::Char('a'),
        Key::Enter,
        Key::Escape,
        Key::Tab,
        Key::BackTab,
        Key::Backspace,
        Key::Delete,
        Key::Up,
        Key::Down,
        Key::Left,
        Key::Right,
        Key::Home,
        Key::End,
        Key::PageUp,
        Key::PageDown,
        Key::F(1),
        Key::Insert,
        Key::Null,
        Key::Unknown,
    ];
    for (i, a) in keys.iter().enumerate() {
        for (j, b) in keys.iter().enumerate() {
            assert_eq!(a == b, i == j, "{a:?} vs {b:?}");
        }
    }
}

#[test]
fn test_key_function() {
    let f1 = Key::F(1);
    let f12 = Key::F(12);
    assert_eq!(f1, Key::F(1));
    assert_eq!(f12, Key::F(12));
    assert_ne!(f1, f12);
}

#[test]
fn test_key_equality() {
    assert_eq!(Key::Char('a'), Key::Char('a'));
    assert_ne!(Key::Char('a'), Key::Char('b'));
    assert_ne!(Key::Char('a'), Key::Enter);
}

#[test]
fn test_key_debug() {
    let key = Key::Enter;
    let debug = format!("{:?}", key);
    assert!(debug.contains("Enter"));
}

#[test]
fn test_key_hash() {
    use std::collections::HashSet;
    let mut set = HashSet::new();
    set.insert(Key::Char('a'));
    set.insert(Key::Enter);
    set.insert(Key::Char('a')); // Duplicate
    assert_eq!(set.len(), 2);
}

#[test]
fn test_key_ctrl() {
    let binding = Key::ctrl('c');
    assert_eq!(binding.key, Key::Char('c'));
    assert!(binding.ctrl);
    assert!(!binding.alt);
    assert!(!binding.shift);
}

#[test]
fn test_key_alt() {
    let binding = Key::alt('x');
    assert_eq!(binding.key, Key::Char('x'));
    assert!(!binding.ctrl);
    assert!(binding.alt);
    assert!(!binding.shift);
}

#[test]
fn test_keybinding_equality() {
    let b1 = KeyBinding {
        key: Key::Char('a'),
        ctrl: true,
        alt: false,
        shift: false,
    };
    let b2 = KeyBinding {
        key: Key::Char('a'),
        ctrl: true,
        alt: false,
        shift: false,
    };
    let b3 = KeyBinding {
        key: Key::Char('a'),
        ctrl: false,
        alt: false,
        shift: false,
    };
    assert_eq!(b1, b2);
    assert_ne!(b1, b3);
}

#[test]
fn test_keybinding_debug() {
    let binding = Key::ctrl('c');
    let debug = format!("{:?}", binding);
    assert!(debug.contains("Char"));
    assert!(debug.contains("ctrl"));
}

#[test]
fn test_keybinding_hash() {
    use std::collections::HashSet;
    let mut set = HashSet::new();
    set.insert(Key::ctrl('c'));
    set.insert(Key::ctrl('v'));
    set.insert(Key::ctrl('c')); // Duplicate
    assert_eq!(set.len(), 2);
}

#[derive(Debug, Clone, PartialEq)]
enum TestAction {
    Save,
    Quit,
    Copy,
    Paste,
    Undo,
}

#[test]
fn test_keymap_new() {
    let map: KeyMap<TestAction> = KeyMap::new();
    assert!(map.get(&Key::ctrl('s')).is_none());
}

#[test]
fn test_keymap_default() {
    let map: KeyMap<TestAction> = KeyMap::default();
    assert!(map.get(&Key::ctrl('s')).is_none());
}

#[test]
fn test_keymap_get() {
    let mut map = KeyMap::new();
    map.bind(Key::ctrl('s'), TestAction::Save);

    let result = map.get(&Key::ctrl('s'));
    assert_eq!(result, Some(&TestAction::Save));
}

#[test]
fn test_keymap_get_not_found() {
    let map: KeyMap<TestAction> = KeyMap::new();
    let result = map.get(&Key::ctrl('x'));
    assert!(result.is_none());
}

#[test]
fn test_keymap_multiple_bindings() {
    let mut map = KeyMap::new();
    map.bind(Key::ctrl('s'), TestAction::Save);
    map.bind(Key::ctrl('q'), TestAction::Quit);
    map.bind(Key::ctrl('c'), TestAction::Copy);
    map.bind(Key::ctrl('v'), TestAction::Paste);
    map.bind(Key::ctrl('z'), TestAction::Undo);

    assert_eq!(map.get(&Key::ctrl('s')), Some(&TestAction::Save));
    assert_eq!(map.get(&Key::ctrl('q')), Some(&TestAction::Quit));
    assert_eq!(map.get(&Key::ctrl('c')), Some(&TestAction::Copy));
    assert_eq!(map.get(&Key::ctrl('v')), Some(&TestAction::Paste));
    assert_eq!(map.get(&Key::ctrl('z')), Some(&TestAction::Undo));
}

#[test]
fn test_keymap_overwrite_binding() {
    let mut map = KeyMap::new();
    map.bind(Key::ctrl('s'), TestAction::Save);
    map.bind(Key::ctrl('s'), TestAction::Quit); // Overwrite

    assert_eq!(map.get(&Key::ctrl('s')), Some(&TestAction::Quit));
}

#[test]
fn test_keymap_with_different_modifiers() {
    let mut map = KeyMap::new();

    // Same key, different modifiers
    let ctrl_a = KeyBinding {
        key: Key::Char('a'),
        ctrl: true,
        alt: false,
        shift: false,
    };
    let alt_a = KeyBinding {
        key: Key::Char('a'),
        ctrl: false,
        alt: true,
        shift: false,
    };

    map.bind(ctrl_a.clone(), TestAction::Copy);
    map.bind(alt_a.clone(), TestAction::Paste);

    assert_eq!(map.get(&ctrl_a), Some(&TestAction::Copy));
    assert_eq!(map.get(&alt_a), Some(&TestAction::Paste));
}

#[test]
fn test_keymap_with_non_char_keys() {
    let mut map = KeyMap::new();

    let f1_binding = KeyBinding {
        key: Key::F(1),
        ctrl: false,
        alt: false,
        shift: false,
    };
    let enter_binding = KeyBinding {
        key: Key::Enter,
        ctrl: false,
        alt: false,
        shift: false,
    };

    map.bind(f1_binding.clone(), TestAction::Save);
    map.bind(enter_binding.clone(), TestAction::Quit);

    assert_eq!(map.get(&f1_binding), Some(&TestAction::Save));
    assert_eq!(map.get(&enter_binding), Some(&TestAction::Quit));
}

#[test]
fn test_keymap_with_string_action() {
    let mut map: KeyMap<String> = KeyMap::new();
    map.bind(Key::ctrl('s'), "save".to_string());
    map.bind(Key::ctrl('q'), "quit".to_string());

    assert_eq!(map.get(&Key::ctrl('s')), Some(&"save".to_string()));
    assert_eq!(map.get(&Key::ctrl('q')), Some(&"quit".to_string()));
}

#[test]
fn test_keymap_with_integer_action() {
    let mut map: KeyMap<i32> = KeyMap::new();
    map.bind(Key::ctrl('1'), 1);
    map.bind(Key::ctrl('2'), 2);
    map.bind(Key::ctrl('3'), 3);

    assert_eq!(map.get(&Key::ctrl('1')), Some(&1));
    assert_eq!(map.get(&Key::ctrl('2')), Some(&2));
    assert_eq!(map.get(&Key::ctrl('3')), Some(&3));
}

// =============================================================================

/// Each modifier is part of the key: flipping any one of them reaches a
/// different entry, and the plain key keeps its own.
#[test]
fn each_modifier_on_its_own_makes_a_separate_binding() {
    let plain = KeyBinding {
        key: Key::Char('k'),
        ctrl: false,
        alt: false,
        shift: false,
    };
    let flips: [fn(&mut KeyBinding); 3] = [|b| b.ctrl = true, |b| b.alt = true, |b| b.shift = true];

    let mut map = KeyMap::new();
    map.bind(plain.clone(), 0);
    for (i, flip) in flips.iter().enumerate() {
        let mut b = plain.clone();
        flip(&mut b);
        map.bind(b, i + 1);
    }

    assert_eq!(map.get(&plain), Some(&0));
    for (i, flip) in flips.iter().enumerate() {
        let mut b = plain.clone();
        flip(&mut b);
        assert_eq!(map.get(&b), Some(&(i + 1)), "{b:?}");
    }
}

/// Shift+Tab arrives as `BackTab`, with or without the shift flag depending
/// on the terminal: both spellings are one binding, whichever was bound.
#[test]
fn backtab_with_or_without_shift_is_one_binding() {
    let backtab = |shift| KeyBinding {
        key: Key::BackTab,
        ctrl: false,
        alt: false,
        shift,
    };
    for (bound, asked) in [(true, false), (false, true), (true, true), (false, false)] {
        let mut map = KeyMap::new();
        map.bind(backtab(bound), "prev");
        assert_eq!(
            map.get(&backtab(asked)),
            Some(&"prev"),
            "bound {bound}, asked {asked}"
        );
    }

    // Shift still counts for every other key
    let mut map = KeyMap::new();
    map.bind(
        KeyBinding {
            key: Key::Tab,
            ctrl: false,
            alt: false,
            shift: true,
        },
        "prev",
    );
    assert_eq!(
        map.get(&KeyBinding {
            key: Key::Tab,
            ctrl: false,
            alt: false,
            shift: false,
        }),
        None
    );
}
