#[path = "../src/parser/range_union.rs"]
mod range_union;

use range_union::RangeUnionExt;

#[test]
fn overlapping_ranges_can_merge() {
    assert!((0..7).can_merge(&(2..5)));
    assert!((2..5).can_merge(&(0..7)));
}

#[test]
fn touching_ranges_can_merge() {
    assert!((0..7).can_merge(&(7..11)));
    assert!((7..11).can_merge(&(0..7)));
}

#[test]
fn disjoint_ranges_cannot_merge() {
    assert!(!(0..2).can_merge(&(5..7)));
    assert!(!(5..7).can_merge(&(0..2)));
}

#[test]
fn merge_overlapping_ranges() {
    assert_eq!((0..7).merge(&(2..5)), Some(0..7));
    assert_eq!((2..9).merge(&(5..12)), Some(2..12));
}

#[test]
fn merge_contained_range() {
    assert_eq!((0..10).merge(&(3..5)), Some(0..10));
    assert_eq!((3..5).merge(&(0..10)), Some(0..10));
}

#[test]
fn merge_touching_ranges() {
    assert_eq!((0..7).merge(&(7..11)), Some(0..11));
    assert_eq!((7..11).merge(&(0..7)), Some(0..11));
}

#[test]
fn merge_disjoint_ranges_returns_none() {
    assert_eq!((0..2).merge(&(5..7)), None);
    assert_eq!((5..7).merge(&(0..2)), None);
}
