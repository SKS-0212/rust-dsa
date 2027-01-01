fn counting_sort(ratings: &[i32]) -> Vec<i32> {
    let mut counts: [i32; 6] = [0; 6];

    for &rating in ratings {
        counts[rating as usize] += 1;
    }

    println!("counts: {counts:?}");

    let mut sorted: Vec<i32> = Vec::new();
    for (value, &count) in counts.iter().enumerate() {
        for _ in 0..count {
            sorted.push(value as i32);
        }
    }
    sorted
}

fn main() {
    let ratings: [i32; 7] = [3, 1, 5, 3, 1, 3, 4];
    println!("sorted: {:?}", counting_sort(&ratings));
}
