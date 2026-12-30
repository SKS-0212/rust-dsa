fn count_letter(word: &str, letter: u8) -> i32 {
    let mut count: i32 = 0;
    for byte in word.bytes() {
        println!("{byte}");
        if byte == letter {
            count += 1;
        }
    }
    count
}

fn main() {
    let count: i32 = count_letter("abca", b'a');
    println!("a appears {count} times");
}
