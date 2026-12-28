use std::collections::HashSet;

fn missing_numbers(have: &[i32], need: &[i32]) -> Vec<i32> {
    let mut bag: HashSet<i32> = HashSet::new();

    for &num in have {
        let is_new: bool = bag.insert(num);
        println!("insert {num} -> {is_new}");
    }

    let mut missing: Vec<i32> = Vec::new();
    for &num in need {
        if !bag.contains(&num) {
            missing.push(num)
        }
    }

    missing
}

fn main() {
    let have: [i32; 3] = [5, 8, 5];
    let need: [i32; 4] = [8, 3, 5, 9];

    let missing: Vec<i32> = missing_numbers(&have, &need);
    println!("missing: {missing:?}");
}
