pub struct Solution;
impl Solution {
    pub fn kids_with_candies(candies: Vec<i32>, extra_candies: i32) -> Vec<bool> {
        let greatest = candies.iter().max().unwrap();

        candies.iter().map(|c| c + extra_candies >= *greatest).collect()
    }
}