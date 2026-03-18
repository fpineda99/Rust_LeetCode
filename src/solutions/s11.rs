use std::cmp::min;

pub struct Solution;
impl Solution {
    pub fn max_area(height: Vec<i32>) -> i32 {
        let mut lidx = 0;
        let mut ridx= height.len() - 1;
        let mut area = 0;
        
        while lidx < ridx {
            area = area.max(min(height[lidx], height[ridx]) * (ridx - lidx) as i32);

            if height[lidx] < height[ridx]{
                lidx += 1;
            } else {
                ridx -= 1;
            }
        }
        area
    }
}