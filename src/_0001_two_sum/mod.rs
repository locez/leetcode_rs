pub struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let n = nums.len();
        for i in 0..n {
            for j in i + 1..n {
                if nums[i] + nums[j] == target {
                    return vec![i as i32, j as i32];
                }
            }
        }
        vec![]
    }
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn test_1() {
        let nums = vec![2, 7, 11, 15];
        let target = 9;

        let result = Solution::two_sum(nums, target);
        assert_eq!(result, vec![0, 1])
    }
    #[test]
    fn test_2() {
        let nums = vec![3, 2, 4];
        let target = 6;

        let result = Solution::two_sum(nums, target);
        assert_eq!(result, vec![1, 2])
    }
    #[test]
    fn test_3() {
        let nums = vec![3, 3];
        let target = 6;

        let result = Solution::two_sum(nums, target);
        assert_eq!(result, vec![0, 1])
    }
}
