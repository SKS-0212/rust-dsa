use std::collections::HashMap;

// Time: O(n*n)     Space: O(1)
fn two_sum_brute(nums: Vec<i32>, target: i32) -> Vec<i32> {
    for i in 0..nums.len() {
        for j in i + 1..nums.len() {
            if nums[i] + nums[j] == target {
                return vec![i as i32, j as i32];
            }
        }
    }

    vec![]
}

// Time: O(n)       Space: O(n)
fn two_sum_optimal(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut seen: HashMap<i32, usize> = HashMap::new();

    for (i, &num) in nums.iter().enumerate() {
        let complement: i32 = target - num;

        if let Some(&index) = seen.get(&complement) {
            return vec![index as i32, i as i32];
        }
        seen.insert(num, i);
    }

    vec![]
}

fn main() {
    let nums: Vec<i32> = vec![2, 7, 11, 15];
    println!("brute: {:?}", two_sum_brute(nums.clone(), 9));
    println!("optimal: {:?}", two_sum_optimal(nums.clone(), 9));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: Vec<i32>, target: i32, expected: Vec<i32>) {
        assert_eq!(two_sum_brute(nums.clone(), target), expected, "brute");
        assert_eq!(two_sum_optimal(nums.clone(), target), expected, "optimal");
    }

    #[test]
    fn pair_at_the_start() {
        check(vec![2, 7, 11, 15], 9, vec![0, 1]);
    }

    #[test]
    fn pair_at_the_end() {
        check(vec![3, 2, 4], 6, vec![1, 2]);
    }

    #[test]
    fn same_number_twice() {
        check(vec![3, 3], 6, vec![0, 1]);
    }

    #[test]
    fn negative_number() {
        check(vec![-3, 4, 3, 90], 0, vec![0, 2]);
    }
}
