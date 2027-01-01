use std::collections::HashMap;
// Time: O(n)       Space: O(n)
fn two_sum_optimal(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut seen: HashMap<i32, i32> = HashMap::new();

    for (index, &num) in nums.iter().enumerate() {
        let remaining: i32 = target - num;

        if let Some(&i) = seen.get(&remaining) {
            return vec![i, index as i32];
        }

        seen.insert(num, index as i32);
    }
    vec![]
}

fn main() {
    println!("{:?}", two_sum_optimal(vec![2, 7, 11, 15], 9));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_at_the_start() {
        assert_eq!(two_sum_optimal(vec![2, 7, 11, 15], 9), vec![0, 1]);
    }

    #[test]
    fn pair_at_the_end() {
        assert_eq!(two_sum_optimal(vec![3, 2, 4], 6), vec![1, 2]);
    }

    #[test]
    fn same_number_twice() {
        assert_eq!(two_sum_optimal(vec![3, 3], 6), vec![0, 1]);
    }

    #[test]
    fn negative_number() {
        assert_eq!(two_sum_optimal(vec![-3, 4, 3, 90], 0), vec![0, 2]);
    }
}
