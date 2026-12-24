
impl Solution {
    pub fn find_max_consecutive_ones(nums: Vec<i32>) -> i32 {
        let mut current = 0;
        let mut max_count = 0;

        for num in nums {
            if num == 1 {
                current += 1;
                max_count = max_count.max(current);
            } else {
                current = 0;
            }
        }

        max_count
    }
}

