use std::collections::HashMap;

// Time: O(n^2)     Space: O(1)
fn subarray_sum_brute(nums: Vec<i32>, k: i32) -> i32 {
    let mut count: i32 = 0;

    for start in 0..nums.len() {
        let mut total: i32 = 0;
        for end in start..nums.len() {
            total += nums[end];

            if total == k {
                count += 1;
            }
        }
    }
    count
}

// Time: O(n)     Space: O(n)
fn subarray_sum_optimal(nums: Vec<i32>, k: i32) -> i32 {
    let mut passed: HashMap<i32, i32> = HashMap::new();
    passed.insert(0, 1);

    let mut total: i32 = 0;
    let mut count: i32 = 0;

    for num in nums {
        total += num;

        let wanted: i32 = total - k;

        if let Some(times) = passed.get(&wanted) {
            count += times;
        }

        *passed.entry(total).or_insert(0) += 1;
    }

    count
}

fn main() {
    let nums: Vec<i32> = vec![1, 2, 1, 3];
    println!("brute: {}", subarray_sum_brute(nums.clone(), 3));
    println!("optimal: {}", subarray_sum_optimal(nums.clone(), 3));
    println!("optimal: {}", subarray_sum_optimal(vec![1, -1, 1], 1));
}
