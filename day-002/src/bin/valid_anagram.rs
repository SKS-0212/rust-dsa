fn count_letter(word: &str, letter: u8) -> i32 {
    let mut count: i32 = 0;
    for byte in word.bytes() {
        if byte == letter {
            count += 1;
        }
    }
    count
}

// Time: O(n * n )      Space: O(1)
fn is_anagram_brute(s: String, t: String) -> bool {
    if s.len() != t.len() {
        return false;
    }

    for letter in s.bytes() {
        let s_count: i32 = count_letter(&s, letter);
        let t_count: i32 = count_letter(&t, letter);

        if s_count != t_count {
            return false;
        }
    }

    true
}

// Time: O(n log n)       Space: O(1)
fn is_anagram_better(s: String, t: String) -> bool {
    if s.len() != t.len() {
        return false;
    }

    let mut s_bytes: Vec<u8> = s.into_bytes();
    s_bytes.sort_unstable();
    let mut t_bytes: Vec<u8> = t.into_bytes();
    t_bytes.sort_unstable();

    for i in 0..s_bytes.len() {
        if s_bytes[i] != t_bytes[i] {
            return false;
        }
    }

    true
}

// Time: O(n)       Space: O(1)
fn is_anagram_optimal(s: String, t: String) -> bool {
    if s.len() != t.len() {
        return false;
    }
    let mut counts: [i32; 26] = [0; 26];

    for letter in s.into_bytes() {
        let slot: usize = (letter - b'a') as usize;
        counts[slot] += 1;
    }

    for letter in t.into_bytes() {
        let slot: usize = (letter - b'a') as usize;
        counts[slot] -= 1;
        if counts[slot] < 0 {
            return false;
        }
    }

    true
}

fn main() {
    println!(
        "brute: {}",
        is_anagram_brute("anagram".to_string(), "nagaram".to_string())
    );
    println!(
        "better: {}",
        is_anagram_better("anagram".to_string(), "nagaram".to_string())
    );
    println!(
        "optimal: {}",
        is_anagram_optimal("anagram".to_string(), "nagaram".to_string())
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(s: &str, t: &str, expected: bool) {
        assert_eq!(
            is_anagram_brute(s.to_string(), t.to_string()),
            expected,
            "brute"
        );
        assert_eq!(
            is_anagram_better(s.to_string(), t.to_string()),
            expected,
            "better"
        );
        assert_eq!(
            is_anagram_optimal(s.to_string(), t.to_string()),
            expected,
            "optimal"
        );
    }

    #[test]
    fn same_letters() {
        check("anagram", "nagaram", true);
    }

    #[test]
    fn different_letter() {
        check("rat", "car", false);
    }

    #[test]
    fn different_length() {
        check("a", "ab", false);
    }

    #[test]
    fn same_letters_different_counts() {
        check("aacc", "ccac", false);
    }
}
