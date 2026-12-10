use core::borrow::Borrow;
use core::hash::Hash;
use std::collections::HashSet;

#[derive(Debug)]
pub struct Set<Item>(pub HashSet<Item>);

impl<Item: Eq + Hash> Set<Item> {
    pub fn contains<Key>(&self, item: &Key) -> bool
    where
        Item: Borrow<Key>,
        Key: Eq + Hash + ?Sized,
    {
        self.0.contains(item)
    }

    pub fn new() -> Self {
        Self(HashSet::with_capacity(usize::MIN))
    }
}

impl<Item: Eq + Hash> Default for Set<Item> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Item: Eq + Hash, const N: usize> From<[Item; N]> for Set<Item> {
    fn from(items: [Item; N]) -> Self {
        Self(HashSet::from(items))
    }
}

impl<Item: Eq + Hash> FromIterator<Item> for Set<Item> {
    fn from_iter<Iter>(iter: Iter) -> Self
    where
        Iter: IntoIterator<Item = Item>,
    {
        Self(iter.into_iter().collect())
    }
}
