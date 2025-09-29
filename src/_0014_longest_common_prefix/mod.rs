pub struct Solution;

impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let min_len = strs
            .iter()
            .map(|x| x.len())
            .collect::<Vec<usize>>()
            .into_iter()
            .min()
            .unwrap();
        let n = strs.len();

        let mut result: Vec<String> = vec![];
        for i in 0..min_len {
            let mut set = std::collections::HashSet::new();
            for j in 0..n {
                set.insert(strs[j].chars().collect::<Vec<char>>()[i]);
            }
            if set.len() == 1 {
                let x = set.iter().next().unwrap().to_string();
                result.push(x);
            } else {
                break;
            }
        }
        result.join("")
    }
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn test() {
        let tests = vec![
            (
                vec![
                    "flower".to_string(),
                    "flow".to_string(),
                    "flight".to_string(),
                ],
                "fl".to_string(),
            ),
            (
                vec!["dog".to_string(), "racecar".to_string(), "car".to_string()],
                "".to_string(),
            ),
            (vec!["cir".to_string(), "car".to_string()], "c".to_string()),
        ];

        for (test, truth) in tests {
            let result = Solution::longest_common_prefix(test);
            assert_eq!(result, truth);
        }
    }
}
