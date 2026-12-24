

struct Solution ; 

impl Solution {
    pub fn min_operations(target: String) -> i32 {
        let bytes = target.as_bytes();
        let mut count = 0;

        for i in 0..bytes.len() {
            if i == 0 {
                if bytes[i] == b'1' {
                    count += 1;
                }
            } else if bytes[i] != bytes[i - 1] {
                count += 1;
            }
        }

        count
    }
}

