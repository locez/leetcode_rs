pub struct Solution;

impl Solution {
    pub fn is_palindrome(x: i32) -> bool {
        let x = x.to_string().chars().collect::<Vec<char>>();
        let n = x.len();
        let mid = n / 2;
        println!("{:?},{:?},{:?}", x, n, mid);
        for i in 0..mid {
            if x[i] != x[n - 1 - i] {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_1() {
        let x = 121;
        let result = Solution::is_palindrome(x);
        assert_eq!(result, true);

        let x = 100001;
        let result = Solution::is_palindrome(x);
        assert_eq!(result, true);
    }

    #[test]
    fn test_2() {
        let x = -121;
        let result = Solution::is_palindrome(x);
        assert_eq!(result, false);
    }
    #[test]
    fn test_3() {
        let x = 10;
        let result = Solution::is_palindrome(x);
        assert_eq!(result, false);
    }
}
