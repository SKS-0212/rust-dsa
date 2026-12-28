fn smallest_gap(nums: &[i32]) -> i32 {
    let mut sorted: Vec<i32> = nums.to_vec();
    sorted.sort_unstable();

    let mut best: i32 = i32::MAX;
    for i in 1..sorted.len() {
        let gap: i32 = sorted[i] - sorted[i - 1];
        println!("{} and {} -> gap {}", sorted[i - 1], sorted[i], gap);
        best = best.min(gap);
    }
    best
}

fn main() {
    let nums: [i32; 5] = [30, 4, 18, 9, 21];
    let answer: i32 = smallest_gap(&nums);

    println!("smallest gap: {answer}");
    println!("nums: {nums:?}");
}
