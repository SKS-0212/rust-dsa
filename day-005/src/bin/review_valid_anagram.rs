// Time: O(n)       Space: O(1)
fn is_anagram_optimal(s: String, t: String) -> bool {
    if s.len() != t.len() {
        return false;
    }
    let mut counts: [i32; 26] = [0; 26];

    for letter in s.bytes() {
        let slot: usize = (letter - b'a') as usize;
        counts[slot] += 1;
    }

    for letter in t.bytes() {
        let slot: usize = (letter - b'a') as usize;

        counts[slot] -= 1;

        if counts[slot] < 0 {
            return false;
        }
    }

    true
}

fn main() {
    let result: bool = is_anagram_optimal("anagram".to_string(), "nagaram".to_string());
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(s: &str, t: &str, expected: bool) {
        assert_eq!(is_anagram_optimal(s.to_string(), t.to_string()), expected);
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
    #[test]
    fn first_word_longer() {
        check("ab", "a", false);
    }
}
