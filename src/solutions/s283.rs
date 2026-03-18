pub struct Solution;
impl Solution {
    pub fn _move_zeroes_best(nums: &mut Vec<i32>) {
        let mut zeros = nums.extract_if(..,|x| *x == 0).collect::<Vec<_>>();
        nums.append(&mut zeros);
    }

    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut j = 0;

        for i in 0..nums.len() {
            if nums[i] != 0 {
                nums.swap(i, j);
                j += 1;
            }
        }
    }

    pub fn _move_zeroes_2(nums: &mut Vec<i32>) {
        let mut count = 0;
        nums.retain(|x| {
            if *x == 0 { count += 1; false } else { true }
        });

        nums.resize(nums.len() + count, 0);
    }

    pub fn _move_zeroes(nums: &mut Vec<i32>) {
        let mut left = 0;
        let mut right;

        while left < nums.len() {
            while left < nums.len() && nums[left] != 0 { left += 1; }
            right = left + 1;
            while right < nums.len() && nums[right] == 0 { right += 1; }
            
            if right < nums.len() { 
                nums.swap(left, right); 
                left += 1;
            } else {
                break
            }
        }
    }
}