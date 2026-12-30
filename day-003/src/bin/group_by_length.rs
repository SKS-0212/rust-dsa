use std::collections::HashMap;

fn group_by_length(words: Vec<String>) -> HashMap<usize, Vec<String>> {
    let mut groups: HashMap<usize, Vec<String>> = HashMap::new();

    for word in words {
        let key: usize = word.len();
        let group: &mut Vec<String> = groups.entry(key).or_default();
        group.push(word);
        println!("key {key} -> {group:?}");
    }
    groups
}

fn main() {
    let words: Vec<String> = vec![
        "tea".to_string(),
        "milk".to_string(),
        "egg".to_string(),
        "rice".to_string(),
        "jam".to_string(),
    ];
    let groups: HashMap<usize, Vec<String>> = group_by_length(words);
    println!("groups: {}", groups.len());
}
