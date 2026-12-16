impl Solution {
    pub fn single_number(nums: Vec<i32>) -> Vec<i32> {
        let mut xor = 0;

        for &num in &nums {
            xor ^= num;
        }

        let diff_bit = xor & -xor;

        let mut a = 0;
        let mut b = 0;

        for num in nums {
            if (num & diff_bit) == 0 {
                a ^= num;
            } else {
                b ^= num;
            }
        }

        vec![a, b]
    }
}