
struct Solution ; 

impl Solution {
    pub fn bag_of_tokens_score(tokens: Vec<i32>, power: i32) -> i32 {
        let mut tokens = tokens;
        tokens.sort();

        let mut power = power;
        let (mut score, mut best) = (0, 0);
        let (mut lo, mut hi) = (0i32, tokens.len() as i32 - 1);

        while lo <= hi {

            if power >= tokens[lo as usize] {  // play up face 
                power -= tokens[lo as usize]; 
                score += 1 ; 
                lo += 1; 
                best = best.max(score); 
            } else if score >=  1  { // play face down 
                power += tokens[hi as usize]; 
                score -=1 ; 
                hi -= 1; 
                best = best.max(score); 
            } else { 
                break; 
            }
        }
        best
    }
}
