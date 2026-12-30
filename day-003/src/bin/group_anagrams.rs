use std::collections::HashMap;

fn is_anagram(s: &str, t: &str) -> bool {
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
// Time: O(n^2 * k)     Space: O(n * k)
fn group_anagrams_brute(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: Vec<Vec<String>> = Vec::new();

    for word in strs {
        let mut found: Option<usize> = None;
        for (i, group) in groups.iter().enumerate() {
            if is_anagram(&word, &group[0]) {
                found = Some(i);
                break;
            }
        }
        match found {
            Some(i) => groups[i].push(word),
            None => groups.push(vec![word]),
        }
    }
    groups
}

// Time: O(n * k log K)     Space: O(n * k)
fn group_anagrams_better(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: HashMap<Vec<u8>, Vec<String>> = HashMap::new();

    for word in strs {
        let mut key: Vec<u8> = word.clone().into_bytes();
        key.sort_unstable();
        let group: &mut Vec<String> = groups.entry(key).or_default();
        group.push(word);
    }
    groups.into_values().collect()
}

// Time: O(n * k)     Space: O(n * k)
fn group_anagrams_optimal(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: HashMap<[i32; 26], Vec<String>> = HashMap::new();

    for word in strs {
        let mut key: [i32; 26] = [0; 26];
        for letter in word.bytes() {
            let slot: usize = (letter - b'a') as usize;
            key[slot] += 1;
        }
        let group: &mut Vec<String> = groups.entry(key).or_default();
        group.push(word);
    }

    groups.into_values().collect()
}

fn main() {
    let words: Vec<String> = ["eat", "tea", "tan", "ate", "nat", "bat"]
        .map(String::from)
        .to_vec();
    println!("brute: {:?}", group_anagrams_brute(words.clone()));
    println!("better: {:?}", group_anagrams_better(words.clone()));
    println!("optimal: {:?}", group_anagrams_optimal(words.clone()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
        for group in &mut groups {
            group.sort_unstable();
        }
        groups.sort_unstable();
        groups
    }

    fn check(words: &[&str], expected: &[&[&str]]) {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        let expected: Vec<Vec<String>> = expected
            .iter()
            .map(|group| group.iter().map(|w| w.to_string()).collect())
            .collect();
        let expected: Vec<Vec<String>> = sorted(expected);
        assert_eq!(
            sorted(group_anagrams_brute(words.clone())),
            expected,
            "brute"
        );
        assert_eq!(
            sorted(group_anagrams_better(words.clone())),
            expected,
            "better"
        );
        assert_eq!(
            sorted(group_anagrams_optimal(words.clone())),
            expected,
            "optimal"
        );
    }

    #[test]
    fn three_groups() {
        check(
            &["eat", "tea", "tan", "ate", "nat", "bat"],
            &[&["eat", "tea", "ate"], &["tan", "nat"], &["bat"]],
        );
    }

    #[test]
    fn no_anagrams() {
        check(&["cat", "dog"], &[&["cat"], &["dog"]]);
    }

    #[test]
    fn empty_word() {
        check(&[""], &[&[""]]);
    }

    #[test]
    fn same_word_twice() {
        check(&["aab", "aab", "abb"], &[&["aab", "aab"], &["abb"]]);
    }
}
