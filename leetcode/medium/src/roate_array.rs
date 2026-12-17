struct Solution ; 

impl Solution {
    pub fn rotate(nums: &mut Vec<i32>, k: i32) {
        let n = nums.len();
        let k = k as usize % n;

        reverse(&mut nums[..]); // everything
        reverse(&mut nums[..k]); // first k
        reverse(&mut nums[k..]); // the rest
    }
}

fn reverse(s: &mut [i32]) {
    if s.is_empty() {
        return;
    }
    let (mut l, mut r) = (0, s.len() - 1);
    while l < r {
        s.swap(l, r);
        l += 1;
        r -= 1;
    }
}
