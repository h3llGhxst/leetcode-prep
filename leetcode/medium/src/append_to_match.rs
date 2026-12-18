struct Solution; 


impl Solution {
    pub fn append_characters(s: String, t: String) -> i32 {


        let t = t.as_bytes();            // &[u8], indexable, no UTF-8 headaches
        let mut j = 0;                   // how much of t we've matched
                                         //

        for c in s.bytes() {             // iterate bytes of s
            // if j hasn't finished t AND c matches t[j], advance j

            if j < t.len() &&  c ==  t[j] {
                j += 1; 
            }

        }

        (t.len() - j ) as i32 

    }
}
