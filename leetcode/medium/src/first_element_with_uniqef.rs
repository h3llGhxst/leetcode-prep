
struct Solution; 


use std::collections::HashMap;

impl Solution {
    pub fn first_unique_freq(nums: Vec<i32>) -> i32 {
        let mut freq = HashMap::new();       // value -> times seen
        let mut freq_count = HashMap::new(); // times seen -> how many values

        for &val in &nums {
            *freq.entry(val).or_insert(0) += 1;
        }

        for &v in freq.values() {
            *freq_count.entry(v).or_insert(0) += 1;
        }

        for &val in &nums {
            if freq_count[&freq[&val]] == 1 {
                return val;
            }
        }

        -1
    }
}
