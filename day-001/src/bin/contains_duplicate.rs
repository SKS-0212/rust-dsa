use std::collections::HashSet;

// Time: O(n*n)     Space: O(1)
fn contains_duplicate_brute(nums: Vec<i32>) -> bool {
    for i in 0..nums.len() {
        for j in i + 1..nums.len() {
            if nums[i] == nums[j] {
                return true;
            }
        }
    }

    false
}
// Time: O(n log n)     Space: O(1)
fn contains_duplicate_better(nums: Vec<i32>) -> bool {
    let mut sorted: Vec<i32> = nums;
    sorted.sort_unstable();

    for i in 1..sorted.len() {
        if sorted[i - 1] == sorted[i] {
            return true;
        }
    }
    false
}

// Time: O(n)       Space: O(n)
fn contains_duplicate_optimal(nums: Vec<i32>) -> bool {
    let mut seen: HashSet<i32> = HashSet::new();

    for num in nums {
        if !seen.insert(num) {
            return true;
        }
    }
    false
}

fn main() {
    let nums: Vec<i32> = vec![1, 2, 3, 1];
    println!("brute:  {}", contains_duplicate_brute(nums.clone()));
    println!("better: {}", contains_duplicate_better(nums.clone()));
    println!("optimal: {}", contains_duplicate_optimal(nums.clone()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: Vec<i32>, expected: bool) {
        assert_eq!(contains_duplicate_brute(nums.clone()), expected, "brute");
        assert_eq!(contains_duplicate_better(nums.clone()), expected, "better");
        assert_eq!(
            contains_duplicate_optimal(nums.clone()),
            expected,
            "optimal"
        );
    }

    #[test]
    fn finds_a_duplicate_far_apart() {
        check(vec![1, 2, 3, 1], true);
    }

    #[test]
    fn all_different() {
        check(vec![4, 2, 3, 1], false);
    }

    #[test]
    fn handles_negative_numbers() {
        check(vec![-7, 5, 0, -7], true);
    }

    #[test]
    fn empty_and_single() {
        check(vec![], false);
        check(vec![42], false);
    }
}
