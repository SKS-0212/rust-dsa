fn main() {
    let word: &str = "dada";
    let mut counts: [i32; 26] = [0; 26];
    for letter in word.bytes() {
        let slot: usize = (letter - b'a') as usize;
        counts[slot] += 1;
        println!("letter {letter} -> slot {slot}");
    }
    println!("{:?}", &counts[0..5]);
}
