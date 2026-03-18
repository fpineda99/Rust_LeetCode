use std::collections::HashMap;

pub struct Solution;
impl Solution {
    pub fn _max_operations(mut nums: Vec<i32>, k: i32) -> i32 {
        nums.sort();

        let mut lidx = 0;
        let mut ridx = nums.len() - 1;
        let mut count = 0;

        while lidx < ridx {
            if nums[lidx] + nums[ridx] > k {
                ridx -= 1;
            } else if nums[lidx] + nums[ridx] < k {
                lidx += 1;
            } else {
                count += 1;
                lidx += 1;
                ridx -= 1;
            }
        }
        
        count
    }

    pub fn max_operations(mut nums: Vec<i32>, k: i32) -> i32 {
        let mut map: HashMap<i32, i32> = HashMap::new();
        let mut count = 0;

        for n in nums {
            let compliment = k - n;
            if let Some(c) = map.get_mut(&compliment) {
                count += 1;
                *c -= 1;
                if *c == 0 { map.remove(&compliment); }
            } else {
                *map.entry(n).or_insert(0) += 1;
            }
        }

        count
    }
}