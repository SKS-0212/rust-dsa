use std::collections::HashMap;

fn find_seats(guests: &[&str], wanted: &[&str]) {
    let mut seats: HashMap<&str, usize> = HashMap::new();

    for (i, &name) in guests.iter().enumerate() {
        seats.insert(name, i);
    }

    for &name in wanted {
        if let Some(&seat) = seats.get(name) {
            println!("{name} -> seat {seat}");
        } else {
            println!("{name} -> not here");
        }
    }
}

fn main() {
    let guests: [&str; 4] = ["asha", "ravi", "meena", "ravi"];
    let wanted: [&str; 3] = ["meena", "ravi", "kabir"];
    find_seats(&guests, &wanted);
}
