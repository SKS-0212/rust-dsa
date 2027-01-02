// Time: O(n ^2)        Space: O(n)
fn product_except_self_brute(nums: Vec<i32>) -> Vec<i32> {
    let mut answer: Vec<i32> = Vec::new();

    for i in 0..nums.len() {
        let mut product: i32 = 1;

        for j in 0..nums.len() {
            if i != j {
                product *= nums[j];
            }
        }
        answer.push(product)
    }

    answer
}

fn left_products(nums: &[i32]) -> Vec<i32> {
    let mut left: Vec<i32> = Vec::new();
    let mut product: i32 = 1;

    for num in nums {
        left.push(product);
        product *= num
    }
    left
}

fn right_products(nums: &[i32]) -> Vec<i32> {
    let mut right: Vec<i32> = vec![1; nums.len()];
    let mut product: i32 = 1;

    for i in (0..nums.len()).rev() {
        right[i] = product;
        product *= nums[i];
    }

    right
}

// Time: O(n)       Space: O(n)
fn product_except_self_better(nums: Vec<i32>) -> Vec<i32> {
    let left: Vec<i32> = left_products(&nums);
    let right: Vec<i32> = right_products(&nums);
    let mut answer: Vec<i32> = Vec::new();

    for i in 0..nums.len() {
        answer.push(left[i] * right[i]);
    }
    answer
}

// Time: O(n)       Space: O(1)
fn product_except_self_optimal(nums: Vec<i32>) -> Vec<i32> {
    let mut answer: Vec<i32> = left_products(&nums);
    let mut product: i32 = 1;

    for i in (0..nums.len()).rev() {
        answer[i] *= product;
        product *= nums[i];
    }

    answer
}

fn main() {
    let nums: Vec<i32> = vec![2, 3, 4, 5];
    println!("brute: {:?}", product_except_self_brute(nums.clone()));
    println!("left:  {:?}", left_products(&nums));
    println!("right: {:?}", right_products(&nums));
    println!("better: {:?}", product_except_self_better(nums.clone()));
    println!("optimal: {:?}", product_except_self_optimal(nums.clone()));
}
