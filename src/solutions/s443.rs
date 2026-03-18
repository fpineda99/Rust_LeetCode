pub struct Solution;
impl Solution {
    pub fn _compress(chars: &mut Vec<char>) -> i32 {
        if chars.len() == 1 { return 1; }
        
        let mut i = chars[0];
        let mut count = 1;
        let mut idx = 0;
        let mut jdx = 1;

        loop {
            while jdx < chars.len() && chars[jdx] == i { 
                count += 1;
                jdx += 1;
            }

            chars[idx] = i;
            idx += 1;

            if count > 1 {
                for c in count.to_string().chars() {
                    chars[idx] = c;
                    idx += 1;
                }
            }

            println!("{chars:?}");
            if jdx >= chars.len() {
                return idx as i32
            }

            i = chars[jdx];
            jdx += 1;
            count = 1;
        }
    }

    pub fn compress(chars: &mut Vec<char>) -> i32 {
        let mut idx = 0;
        let mut jdx = 0;
        
        while jdx < chars.len() {
            let c = chars[idx];
            let mut count = 0;

            while jdx < chars.len() && chars[jdx] == c {
                count += 1;
                jdx += 1;
            }

            chars[idx] = c;
            idx += 1;

            if count > 2 {
                for c in count.to_string().chars() {
                    chars[idx] = c;
                    idx += 1;
                }
            }
        }

        idx as i32
    }
}