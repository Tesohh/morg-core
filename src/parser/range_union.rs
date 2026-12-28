use std::{
    cmp::{max, min},
    ops::Range,
};

pub trait RangeUnionExt {
    fn can_merge(&self, other: &Range<usize>) -> bool;

    /// Returns the merged range if the two ranges overlap or touch (aka. can_merge = true)
    /// otherwise returns None if the two are disjoint (aka. can_merge = false)
    fn merge(&self, other: &Range<usize>) -> Option<Range<usize>>;
}

impl RangeUnionExt for Range<usize> {
    fn can_merge(&self, other: &Range<usize>) -> bool {
        self.contains(&other.start)
            || self.contains(&other.end)
            || other.contains(&self.start)
            || other.contains(&self.end)
    }

    fn merge(&self, other: &Range<usize>) -> Option<Range<usize>> {
        if !self.can_merge(other) {
            None
        } else {
            let start = min(self.start, other.start);
            let end = max(self.end, other.end);
            Some(start..end)
        }
    }
}
