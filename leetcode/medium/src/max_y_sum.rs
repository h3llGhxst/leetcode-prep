
struct Solution; 


use std::collections::HashMap;

impl Solution {
    pub fn max_sum_distinct_triplet(x: Vec<i32>, y: Vec<i32>) -> i32 {
        let mut map: HashMap<i32, i32> = HashMap::new();


        for (a, b) in x.iter().zip(y.iter()) {
            map.entry(*a)
                .and_modify(|max| *max = (*max).max(*b))
                .or_insert(*b);
        }

        if map.len() < 3 {
            return -1;
        }

        let mut values: Vec<i32> = map.into_values().collect();

        values.sort_unstable_by(|a, b| b.cmp(a));

        values.iter().take(3).sum()
    }
}
