mod solutions;

use solutions::s1768::Solution as s1768;
use solutions::s1071::Solution as s1071;
use solutions::s1431::Solution as s1431;
use solutions::s605::Solution  as s605;
use solutions::s345::Solution  as s345;
use solutions::s151::Solution  as s151;
use solutions::s238::Solution  as s238;
use solutions::s334::Solution  as s334;
use solutions::s443::Solution  as s443;
use solutions::s283::Solution  as s283;
use solutions::s1679::Solution as s1679;

use crate::solutions::{s11, s392};


fn main() {
    let w1 = "abc";
    let w2 = "def";
    println!("s1768: {}", s1768::merge_alernatly_best(w1.to_string(), w2.to_string())); 

    let w1 = "ababab";
    let w2 = "abab";
    println!("s1071: {}", s1071::gcd_of_strings_best(w1.to_string(), w2.to_string()));

    let candies= [2, 3, 5, 1, 3];
    let extra_candies = 3;
    println!("s1431: {:?}", s1431::kids_with_candies(candies.to_vec(), extra_candies));

    let flowerbed = [1,0,0,0,1];
    let n = 2;
    println!("s605:  {:?}", s605::can_place_flowers(flowerbed.to_vec(), n));

    let s = String::from("IceCreAm");
    println!("s345:  {}", s345::reverse_vowels(s));

    let s = String::from("a good     example");
    println!("s151:  {}", s151::reverse_words(s));

    let nums = [1, 2, 3, 4];
    println!("s238:  {:?}", s238::product_except_self(nums.to_vec()));

    let nums = [2, 1, 5, 0, 4, 6];
    println!("s334:  {}", s334::increasing_triplet(nums.to_vec()));

    let mut chars= vec!['a','a','a','b','b','b','c','c','c','c','c','c','c','c','c','c','c','c','c','c','c','d','d','d','d'];
    println!("s443:  {}", s443::compress(&mut chars));

    let mut nums = vec![0,1,0,3,12];
    s283::move_zeroes(&mut nums);
    println!("s283:  {:?}", nums);

    let s = "abc";
    let t = "ahbgdc";
    println!("s392:  {}", s392::Solution::is_subsequence(s.to_string(), t.to_string()));


    let height = vec![1,8,6,2,5,4,8,3,7];
    println!("s11:   {}", s11::Solution::max_area(height));

    let nums = vec![3,1,3,4,2,4,3];
    let k = 6;
    println!("s1679: {}", s1679::max_operations(nums, k));
}
