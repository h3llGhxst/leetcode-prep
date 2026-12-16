struct Solution; 

impl Solution {

    pub fn merge_alternately(word1: String, word2: String) -> String {
        let (a , b) = (word1.as_bytes() , word2.as_bytes()); 
        let mut res  = Vec::with_capacity(a.len() + b.len()); 

        for i in  0..a.len().max(b.len()) { 
            if let Some(&c) = a.get(i) { 
                res.push(c);
            }
            if let Some(&c) = b.get(i) { 
                res.push(c);
            } 
        }
        String::from_utf8(res).unwrap()
    }
}
