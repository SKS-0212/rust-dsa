use std::collections::HashSet;

// Time: O(n)       Space: O(n)
fn contains_duplicate_optimal(nums: Vec<i32>) -> bool {
    let mut count_set: HashSet<i32> = HashSet::new();

    for num in nums {
        if !count_set.insert(num) {
            return true;
        }
    }

    false
}

fn main() {
    println!(" optimal {}", contains_duplicate_optimal(vec![1, 2, 3, 1]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_duplicate_far_apart() {
        assert!(contains_duplicate_optimal(vec![1, 2, 3, 1]));
    }

    #[test]
    fn all_different() {
        assert!(!contains_duplicate_optimal(vec![4, 2, 3, 1]));
    }

    #[test]
    fn handles_negative_numbers() {
        assert!(contains_duplicate_optimal(vec![-7, 5, 0, -7]));
    }

    #[test]
    fn single_number() {
        assert!(!contains_duplicate_optimal(vec![42]));
    }
}
