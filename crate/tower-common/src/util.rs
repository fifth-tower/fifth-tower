use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

use tower_nanoid::nanoid;

///use nanoid!(len)
pub fn random_id(len: usize) -> String {
    nanoid!(len)
}

pub fn new_hash_set<T>(val: T) -> HashSet<T>
where
    T: Eq + Hash,
{
    let mut set = HashSet::new();
    set.insert(val);
    set
}

pub fn empty_req() -> HashMap<String, String> {
    HashMap::new()
}

pub fn float_equal(a: f32, b: f32) -> bool {
    (a - b).abs() < f32::EPSILON
}

pub fn float_round(a: f32, n: i32) -> f32 {
    let alpha = 10_f32.powi(n);
    (a * alpha).round() / alpha
}

#[cfg(test)]
mod tests {
    use crate::float_round;

    #[test]
    fn test_float_round() {
        let alpha = 10_f32.powi(2);
        println!("{:.2}", alpha);
        println!("{:.3}", float_round(1.0251, 2));
        println!("{:.3}", float_round(1.025, 2));
    }
}
