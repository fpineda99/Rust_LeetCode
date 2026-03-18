pub struct Solution;
impl Solution {
    pub fn _is_subsequence(s: String, t: String) -> bool {
        let mut sidx = 0;
        let mut tidx = 0;

        while sidx < s.len() && tidx < t.len() {
            if s.chars().nth(sidx) == t.chars().nth(tidx) {
                sidx += 1;
            }
            tidx += 1;
        }
        sidx == s.len()
    }

    pub fn is_subsequence(s: String, t: String) -> bool {
        let mut sidx = 0;
        let mut tidx = 0;

        while sidx < s.len() && tidx < t.len() {
            if s.as_bytes()[sidx] == t.as_bytes()[tidx] {
                sidx += 1;
            }
            tidx += 1;
        }
        sidx == s.len()
    }
}