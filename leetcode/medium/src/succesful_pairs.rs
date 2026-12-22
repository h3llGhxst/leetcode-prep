use std::{i32, i64};

use crate::min_pos_or;


struct Solution;

impl Solution {
    pub fn successful_pairs(spells: Vec<i32>, mut potions: Vec<i32>, success: i64) -> Vec<i32> {
    potions.sort_unstable();
    let m = potions.len();

    spells
        .iter()
        .map(|&s| {
            let first_good = potions.partition_point(|&p| (s as i64) * (p as i64) < success);
            (m - first_good) as i32
        })
        .collect()
    }
}
