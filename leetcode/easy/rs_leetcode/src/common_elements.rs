struct Solution;

impl Solution {
    pub fn find_intersection_values(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
        let mut res : Vec<i32> = Vec::with_capacity(2);

        res.push(0);
        res.push(0);

        for (_ , val) in nums1.iter().enumerate() { 
            if nums2.contains(val) {
                res[0] += 1; 
            }
        }

        for (_ , val) in nums2.iter().enumerate() { 
            if nums1.contains(val) {
                res[1] += 1; 
            }
        }
        res
    }
}
