use std::{collections::{HashSet, VecDeque}, mem::swap};

pub struct Solution;
impl Solution {
    pub fn _reverse_vowels_naive(s: String) -> String {
        let vowels: HashSet<char> = HashSet::from(['a', 'e', 'i', 'o', 'u']);
        let mut reverse_vowels: VecDeque<char> = VecDeque::new();

        s.chars().for_each(|c| {
            if vowels.contains(&c.to_ascii_lowercase()) {
                reverse_vowels.push_front(c);
            }
        });

        s.chars().map(|c| {
            if vowels.contains(&c.to_ascii_lowercase()) {
                reverse_vowels.pop_front().unwrap()
            } else {
                c
            }
        }).collect::<String>()
    }

    pub fn _reverse_vowels_alright(s: String) -> String {
        let vowels: HashSet<u8> = HashSet::from([b'a', b'e', b'i', b'o', b'u', b'A', b'E', b'I', b'O', b'U']);
        let mut bytes = s.into_bytes();
        let mut left = 0;
        let mut right = bytes.len() - 1;

        while left < right {
            while left < right && !vowels.contains(&bytes[left]) { left += 1}
            while left < right && !vowels.contains(&bytes[right]) { right -= 1}
            bytes.swap(left, right);
            left += 1;
            right -= 1;

        }
        String::from_utf8(bytes).unwrap()
    }

    pub fn reverse_vowels(mut s: String) -> String {
        let bytes = unsafe { s.as_bytes_mut() };

        let mut iter = bytes.iter_mut();
        while let (Some(left), Some(right)) = (
            iter.find(|c| Self::is_vowel(c)),
            iter.rfind(|c| Self::is_vowel(c))
        ) {
            swap(left, right);
        }

        s
    } 

    fn is_vowel(c: &u8) -> bool {
        matches!(c.to_ascii_lowercase(), b'a' | b'e' | b'i' | b'o' | b'u')
    }
}