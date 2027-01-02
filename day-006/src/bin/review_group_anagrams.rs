use std::collections::HashMap;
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

    for group in group_anagrams_optimal(words) {
        println!("{group:?}");
    }
}
