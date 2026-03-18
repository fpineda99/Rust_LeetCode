pub struct Solution;
impl Solution {
    pub fn _merge_alernatly_naive(word1: String, word2: String) -> String {
        let mut output = String::new();

        for i in 0..100 {
            let c1 = word1.chars().nth(i);
            let c2 = word2.chars().nth(i);
            if c1.is_none() && c2.is_none() { break }
            if let Some(c) = c1 { output.push(c); }
            if let Some(c) = c2 { output.push(c); }
        }

        output
    }

    pub fn _merge_alernatly_better(word1: String, word2: String) -> String {
        let mut output = String::new();

        let len = word1.len().max(word2.len());
        for i in 0..len {
            if let Some(c) = word1.chars().nth(i) { output.push(c); }
            if let Some(c) = word2.chars().nth(i) { output.push(c); }
        }

        output
    }

    pub fn merge_alernatly_best(word1: String, word2: String) -> String {
        let mut output = String::with_capacity(word1.len() + word2.len());

        for (c1, c2) in word1.chars().zip(word2.chars()) {
            output.push(c1);
            output.push(c2);
        }
        output.extend(word1.chars().skip(word2.len()));
        output.extend(word2.chars().skip(word1.len()));

        output
    }
}