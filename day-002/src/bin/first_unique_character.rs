// Time: O(n^2)        Space: O(1)
fn first_uniq_char_brute(s: String) -> i32 {
    for (index, letter) in s.bytes().enumerate() {
        let count: i32 = count_letter(&s, letter);
        if count == 1 {
            return index as i32;
        }
    }
    -1
}

// Time: O(n)       Space: O(1)
fn first_uniq_char_optimal(s: String) -> i32 {
    let mut counts: [i32; 26] = [0; 26];

    for letter in s.bytes() {
        let slot: usize = (letter - b'a') as usize;
        counts[slot] += 1;
    }

    for (index, letter) in s.bytes().enumerate() {
        let slot: usize = (letter - b'a') as usize;

        if counts[slot] == 1 {
            return index as i32;
        }
    }

    -1
}

fn main() {
    println!(
        "brute: {}",
        first_uniq_char_brute("loveleetcode".to_string())
    );
    println!(
        "optimal: {}",
        first_uniq_char_optimal("loveleetcode".to_string())
    );
}

fn count_letter(word: &str, letter: u8) -> i32 {
    let mut count = 0;
    for byte in word.bytes() {
        if letter == byte {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(s: &str, expected: i32) {
        assert_eq!(first_uniq_char_brute(s.to_string()), expected, "brute");
        assert_eq!(first_uniq_char_optimal(s.to_string()), expected, "optimal");
    }

    #[test]
    fn first_letter() {
        check("leetcode", 0);
    }

    #[test]
    fn later_letter() {
        check("loveleetcode", 2);
    }

    #[test]
    fn no_unique_letter() {
        check("aabb", -1);
    }

    #[test]
    fn last_letter() {
        check("aabbc", 4);
    }
}
