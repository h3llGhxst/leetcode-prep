
struct Solution ; 

impl Solution {
    pub fn min_start_value(nums: Vec<i32>) -> i32 {
        
        let mut sum = 0 ; 
        let mut min_prefix = 0 ; 

        for n in nums { 
            sum += n ; 
            min_prefix = min_prefix.min(sum); 
        }

        1-min_prefix
    }
}
