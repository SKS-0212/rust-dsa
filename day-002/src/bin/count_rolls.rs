use std::collections::HashMap;

fn count_rolls(rolls: &[i32]) -> HashMap<i32, i32> {
    let mut counts: HashMap<i32, i32> = HashMap::new();

    for &roll in rolls {
        let count: &mut i32 = counts.entry(roll).or_insert(0);
        *count += 1;
        println!("rolled {roll}, count is now {count}");
    }

    counts
}

fn main() {
    let rolls: [i32; 5] = [6, 2, 6, 5, 6];
    let counts: HashMap<i32, i32> = count_rolls(&rolls);
    println!("different numbers: {}", counts.len());
}
