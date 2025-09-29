use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn roman_to_int(s: String) -> i32 {
        let map = HashMap::from([
            ('I', 1),
            ('V', 5),
            ('X', 10),
            ('L', 50),
            ('C', 100),
            ('D', 500),
            ('M', 1000),
        ]);
        let v = s.chars().collect::<Vec<char>>();
        let mut sum = 0;

        for i in 0..v.len() - 1 {
            let n = match v[i] {
                'I' => match v[i + 1] {
                    'V' | 'X' => -map[&v[i]],
                    _ => map[&v[i]],
                },
                'X' => match v[i + 1] {
                    'L' | 'C' => -map[&v[i]],
                    _ => map[&v[i]],
                },
                'C' => match v[i + 1] {
                    'D' | 'M' => -map[&v[i]],
                    _ => map[&v[i]],
                },
                _ => map[&v[i]],
            };
            sum += n;
        }
        sum + map[v.last().unwrap()]
    }
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn test() {
        let tests = vec![("III", 3), ("LVIII", 58), ("MCMXCIV", 1994)];

        for (test, truth) in tests {
            assert_eq!(Solution::roman_to_int(test.to_string()), truth);
        }
    }
}
