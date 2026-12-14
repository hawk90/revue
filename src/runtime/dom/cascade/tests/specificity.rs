//! Specificity tests

use crate::dom::cascade::specificity::Specificity;

#[test]
fn test_specificity_ordering() {
    // Type < Class < ID
    let type_spec = Specificity::new(0, 0, 1, 0);
    let class_spec = Specificity::new(0, 1, 0, 0);
    let id_spec = Specificity::new(1, 0, 0, 0);

    assert!(type_spec < class_spec);
    assert!(class_spec < id_spec);
}

/// The counts compare in order, not as a sum: one id beats any number of
/// classes and types, one class any number of types, whatever the source order
#[test]
fn higher_counts_never_make_up_for_a_lower_one_on_a_more_important_level() {
    let one_id = Specificity::new(1, 0, 0, 0);
    assert!(Specificity::new(0, 100, 100, 99) < one_id);
    assert!(Specificity::new(0, usize::MAX, usize::MAX, usize::MAX) < one_id);

    let one_class = Specificity::new(0, 1, 0, 0);
    assert!(Specificity::new(0, 0, 100, 99) < one_class);
    assert!(Specificity::new(0, 0, usize::MAX, usize::MAX) < one_class);

    let one_type = Specificity::new(0, 0, 1, 0);
    assert!(Specificity::new(0, 0, 0, usize::MAX) < one_type);

    // A lower level only counts when the higher ones tie
    assert!(Specificity::new(1, 0, 5, 0) < Specificity::new(1, 1, 0, 0));
    assert!(Specificity::new(1, 1, 0, 9) < Specificity::new(1, 1, 1, 0));
}

#[test]
fn test_specificity_same_level() {
    // More of same type wins
    let one_class = Specificity::new(0, 1, 0, 0);
    let two_classes = Specificity::new(0, 2, 0, 0);

    assert!(one_class < two_classes);
}

#[test]
fn test_specificity_order_tiebreak() {
    // Later declaration wins
    let first = Specificity::new(0, 1, 0, 0);
    let second = Specificity::new(0, 1, 0, 1);

    assert!(first < second);
}

#[test]
fn test_specificity_inline() {
    let inline = Specificity::inline();
    let id = Specificity::new(1, 0, 0, 0);

    assert!(id < inline);
}

#[test]
fn test_specificity_important() {
    let normal_id = Specificity::new(1, 0, 0, 0);
    let important_class = Specificity::new(0, 1, 0, 0).important();

    assert!(normal_id < important_class);
}

#[test]
fn test_specificity_important_over_inline() {
    let inline = Specificity::inline();
    let important = Specificity::new(0, 0, 0, 0).important();
    assert!(inline < important);
}

#[test]
fn test_specificity_both_inline() {
    let inline1 = Specificity {
        inline: true,
        important: false,
        ids: 0,
        classes: 0,
        types: 0,
        order: 0,
    };
    let inline2 = Specificity {
        inline: true,
        important: false,
        ids: 0,
        classes: 0,
        types: 0,
        order: 1,
    };
    assert!(inline1 < inline2); // Order matters
}

#[test]
fn test_specificity_both_important() {
    let important1 = Specificity::new(0, 1, 0, 0).important();
    let important2 = Specificity::new(1, 0, 0, 0).important();
    assert!(important1 < important2); // IDs still count
}

#[test]
fn test_specificity_types_tiebreak() {
    let a = Specificity::new(0, 0, 1, 0);
    let b = Specificity::new(0, 0, 2, 0);
    assert!(a < b);
}

#[test]
fn important_and_inline_win_from_either_side_of_the_comparison() {
    let important_class = Specificity::new(0, 1, 0, 0).important();
    let normal_id = Specificity::new(1, 0, 0, 9);
    assert_eq!(important_class.cmp(&normal_id), std::cmp::Ordering::Greater);
    assert_eq!(normal_id.cmp(&important_class), std::cmp::Ordering::Less);

    let inline = Specificity::inline();
    let id = Specificity::new(1, 0, 0, 9);
    assert_eq!(inline.cmp(&id), std::cmp::Ordering::Greater);
    assert_eq!(id.cmp(&inline), std::cmp::Ordering::Less);
}
