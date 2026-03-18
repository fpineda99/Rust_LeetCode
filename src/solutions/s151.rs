pub struct Solution;
impl Solution {
    pub fn _reverse_words(s: String) -> String {
        let mut output = String::new();

        let words: Vec<&str> = s.split_whitespace().rev().collect();

        output.push_str(&words.join(" "));
        output
    }

    pub fn reverse_words(s: String) -> String {
        s.split_whitespace().rev().collect::<Vec<&str>>().join(" ")
    }
}
