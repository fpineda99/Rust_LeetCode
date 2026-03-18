pub struct Solution;
impl Solution {
    pub fn _gcd_of_strings_naive(str1: String, str2: String) -> String {
        if str1 == str2 {
            return str2
        }

        if let Some(remainder) = str1.strip_prefix(&str2) {
            return Self::_gcd_of_strings_naive(remainder.to_string(), str2);
        }
        if let Some(remainder) = str2.strip_prefix(&str1) {
            return Self::_gcd_of_strings_naive(remainder.to_string(), str1);
        }

        "".to_string()
    }

    pub fn gcd_of_strings_best(str1: String, str2: String) -> String {
        let (mut s1, mut s2) = (str1.clone(), str2.clone());
        s1 += &str2;
        s2 += &str1;
        if s1 != s2 {
            return "".to_string();
        }

        let n = Self::gcd(str1.len(), str2.len());
        str1.get(0..n).unwrap().to_string()
    }

    fn gcd(s1: usize, s2: usize) -> usize {
        if s2 == 0 { s1 } else { Self::gcd(s2, s1%s2) }
    }
}