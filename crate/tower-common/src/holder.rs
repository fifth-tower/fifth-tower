use std::{collections::HashMap, hash::Hash};

pub struct Holder<K: Clone + Eq + Hash, V: Clone> {
    items: HashMap<K, V>,
    init_fn: Box<dyn Fn(K) -> V>,
}
impl<K: Clone + Eq + Hash, V: Clone> Holder<K, V> {
    pub fn new(init_fn: Box<dyn Fn(K) -> V>) -> Self {
        Self {
            items: HashMap::new(),
            init_fn,
        }
    }

    pub fn get(&mut self, key: K) -> V {
        if self.items.contains_key(&key) {
            self.items.get(&key).unwrap().clone()
        } else {
            let item = (self.init_fn)(key.clone());
            self.items.insert(key, item.clone());
            item
        }
    }
}
