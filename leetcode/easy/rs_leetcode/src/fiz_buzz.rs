
struct Solution; 

impl Solution {
    pub fn fizz_buzz(n: i32) -> Vec<String> {
        (1..=n). 
            map(|i| match (i % 3, i % 5) {
                (0 , 0) => String::from("FizzBuzz"),
                (0 , _ ) => String::from("Fizz"),
                (_ , 0) => String::from("Buzz"), 
                _ => i.to_string()
            }).collect()
    }
}
