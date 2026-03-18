use std::i32;

pub struct Solution;
impl Solution {
    pub fn _increasing_triplet(nums: Vec<i32>) -> bool {
        let mut i = nums[0];
        let mut j:i32 = i32::MAX;

        for k in 0..nums.len() {
            if nums[k] < i {
                i = nums[k];
            } else if nums[k] > i && nums[k] < j {
                j = nums[k];
            } else if nums[k] > j {
                return true;
            }
        }

        false
    }

    pub fn increasing_triplet(nums: Vec<i32>) -> bool {        
        let mut i = i32::MAX;
        let mut j = i32::MAX;

        nums.iter().any(|&k| {
            if k <= i { i = k; }
            else if k <= j { j = k; }
            else { return true; }
            false
        })
    }
}