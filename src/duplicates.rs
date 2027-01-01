//! Groups equal elements.

use std::borrow::Borrow;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::tree::{Element, SourceFile, TokenHash};

/// Smallest element that counts as a duplicate.
pub const DEFAULT_MIN_SIZE: usize = 45;

/// A byte range in one of the analysed files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    /// Index into the slice given to [`find`].
    pub file: usize,
    pub start: usize,
    pub end: usize,
}

type Key = (TokenHash, usize);

/// Groups of equal code, largest first. A group is left out if all its places lie inside places of
/// larger groups.
#[must_use]
pub fn find<F: Borrow<SourceFile>>(files: &[F], min_size: usize) -> Vec<Vec<Place>> {
    let mut nodes: Vec<(Key, Option<usize>)> = Vec::new();
    let mut groups: HashMap<Key, BTreeMap<Place, usize>> = HashMap::new();
    for (file, source) in files.iter().enumerate() {
        let mut stack: Vec<(&Element, Option<usize>)> = vec![(&source.borrow().root, None)];
        while let Some((element, mut parent)) = stack.pop() {
            if element.ignored || element.size < min_size {
                continue;
            }
            if element.candidate {
                let key = (element.hash, element.size);
                let place = Place {
                    file,
                    start: element.start,
                    end: element.end,
                };
                groups.entry(key).or_default().insert(place, nodes.len());
                nodes.push((key, parent));
                parent = Some(nodes.len() - 1);
            }
            stack.extend(element.children.iter().map(|child| (child, parent)));
        }
    }
    groups.retain(|_, places| has_separate_places(places.keys()));

    // Parents come before their children in `nodes`.
    let mut covered = vec![false; nodes.len()];
    for (i, &(key, parent)) in nodes.iter().enumerate() {
        if let Some(parent) = parent {
            let parent_key = nodes[parent].0;
            covered[i] = covered[parent] || (parent_key != key && groups.contains_key(&parent_key));
        }
    }

    let mut found: Vec<Vec<Place>> = groups
        .into_values()
        .filter(|places| places.values().any(|&i| !covered[i]))
        .map(|places| places.into_keys().collect())
        .collect();
    found.sort_by_cached_key(|group| {
        let longest = group.iter().map(|p| p.end - p.start).max();
        (std::cmp::Reverse(longest), group.clone())
    });
    found
}

/// Whether at least two places do not contain one another.
fn has_separate_places<'p>(mut places: impl Iterator<Item = &'p Place>) -> bool {
    let Some(&first) = places.next() else {
        return false;
    };
    let mut end = first.end;
    for place in places {
        if place.file != first.file || place.start >= end {
            return true;
        }
        end = end.max(place.end);
    }
    false
}

/// The places of all groups, without those that lie inside another one. RustRover shows one warning
/// for each.
#[must_use]
pub fn outermost(groups: &[Vec<Place>]) -> Vec<Place> {
    let mut places: Vec<Place> = groups
        .iter()
        .flatten()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    places.sort_by_key(|p| (p.file, p.start, std::cmp::Reverse(p.end)));
    let mut last: Option<Place> = None;
    places.retain(|p| {
        // Elements nest or are separate, so only the previous outermost place can contain this one.
        let inside = last.is_some_and(|l| l.file == p.file && p.end <= l.end);
        if !inside {
            last = Some(*p);
        }
        !inside
    });
    places
}
