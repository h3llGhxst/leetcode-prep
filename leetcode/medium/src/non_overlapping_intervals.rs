struct Solution;


impl Solution {
    pub fn erase_overlap_intervals(mut intervals: Vec<Vec<i32>>) -> i32 {
        intervals.sort_by_key(|a| a[0]);

        let mut end = intervals[0][1]; // keep the first
        let mut counter = 0;

        for cur in &intervals[1..] {
            if cur[0] >= end {
                end = cur[1];          // no clash: cur is the new survivor
            } else {
                counter += 1;          // clash: one of them dies
                end = end.min(cur[1]); // the earlier finisher lives
            }
        }

        counter
    }
}
