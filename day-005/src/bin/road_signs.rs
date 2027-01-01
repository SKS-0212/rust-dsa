fn road_sum(signs: &[i32], left: usize, right: usize) -> i32 {
    signs[right + 1] - signs[left]
}

fn slow_sum(nums: &[i32], left: usize, right: usize) -> i32 {
    let mut total: i32 = 0;
    for i in left..=right {
        total += nums[i];
    }
    total
}

fn main() {
    let roads: Vec<i32> = vec![3, 1, 4, 2, 5];
    let mut total: i32 = 0;
    let mut signs: Vec<i32> = vec![0]; // new: town A's sign is 0

    for road in &roads {
        total += road;
        signs.push(total); // new: save this total
    }

    println!("{signs:?}");

    // B to E
    println!("roads 1 to 3: {}", road_sum(&signs, 1, 3));
    println!("roads 2 to 4: {}", road_sum(&signs, 2, 4));
    println!("roads 3 to 3: {}", road_sum(&signs, 3, 3));
    println!("slow: {}", slow_sum(&roads, 1, 3));
}
