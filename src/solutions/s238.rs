pub struct Solution;
impl Solution {
    pub fn _product_except_self_naive(nums: Vec<i32>) -> Vec<i32> {
        let mut output: Vec<i32> = vec![1; nums.len()];

        for i in 0..nums.len() {
            for j in 0..nums.len() {
                if j != i {
                    output[j] *= nums[i];
                }
            }
        }

        output
    }

    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut output: Vec<i32> = vec![1; nums.len()];

        let n = nums.len();
        let mut left = 1;
        let mut right = 1;

        for i in 1..n {
            left *= nums[i-1];
            output[i] *= left;
        }

        for i in (0..n-1).rev() {
            right *= nums[i+1];
            output[i] *= right;
        }

        output
    }
}