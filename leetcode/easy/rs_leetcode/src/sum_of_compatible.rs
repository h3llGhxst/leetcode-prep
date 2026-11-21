struct Solution; 

impl Solution {
    pub fn sum_of_good_integers(n: i32, k: i32) -> i32 {
        let mut sum = 0;

        for val in (n - k).max(1)..=(n + k) {
            if (n & val) == 0 {
                sum += val;
            }
        }

        sum
    }
}
