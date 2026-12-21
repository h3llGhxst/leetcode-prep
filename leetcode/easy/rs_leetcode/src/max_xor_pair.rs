struct Solution; 

impl Solution {
    pub fn maximum_strong_pair_xor(nums: Vec<i32>) -> i32 {
        let mut best_xor = 0;  

        for i in 0..nums.len() { 
            for j in 0..nums.len() { 
                let val1 = nums[i]; 
                let val2 = nums[j]; 

                if Solution::abs(val1 - val2) >= val2.min(val1) {
                    best_xor  = best_xor.max(val2 ^  val1)
                }
            }
        }

        best_xor
    }
    fn abs(a : i32) ->  i32  {
         if a <  0  {
             return -a 
         }
         a
    }
}
