use std::iter::once;

pub struct Solution;
impl Solution {
    pub fn _can_place_flowers(flowerbed: Vec<i32>, n: i32) -> bool {
        let mut count = 0;
        let mut padded = vec![0];
        padded.extend(&flowerbed);
        padded.push(0);
        let mut prev = false;

        padded.windows(3).for_each(|w| {
            if !prev && w[0] != 1 && w[1] != 1 && w[2] != 1 {
                count += 1;
                prev = true;
            } else {
                prev = false;
            }
        });

        count >= n
    }

    pub fn can_place_flowers(flowerbed: Vec<i32>, n: i32) -> bool {
        n == 0 
            || flowerbed
                .iter()
                .chain(once(&0)) 
                .fold((1, 0), |(consecustive_zeros, open_pots), pot| {
                    if *pot == 1 {
                        (0, open_pots)
                    } else if consecustive_zeros == 2 {
                        (1, open_pots + 1)
                    } else {
                        (consecustive_zeros + 1, open_pots)
                    }
                })
                .1 >= n
                /*
                    (consecutive_zeros, open_pots).1 >= n
                    each fold iteration we check first
                    1. if the current pot is full
                    2. then if we have come accross 2 consecutive empty pots already
                    3. if neither then update that this pot is empty; consecutive_zero++

                    the init: (1, 0) handles the left out of bounds check
                    chain(once(&0)) handles the right adding a 0 to the vec
                    iter had reached the end of thet vec then we pass the 0
                    to fold()


                */


    }
}