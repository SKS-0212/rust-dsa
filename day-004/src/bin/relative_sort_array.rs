// Time: O(n m + n log n)       Space: O(n)
fn relative_sort_array_brute(arr1: Vec<i32>, arr2: Vec<i32>) -> Vec<i32> {
    let mut answer: Vec<i32> = Vec::new();
    for &num in &arr2 {
        for &value in &arr1 {
            if num == value {
                answer.push(num);
            }
        }
    }

    let mut rest: Vec<i32> = Vec::new();

    for &num in &arr1 {
        if !arr2.contains(&num) {
            rest.push(num);
        }
    }
    rest.sort_unstable();

    answer.extend(rest);
    answer
}

fn relative_sort_array_optimal(arr1: Vec<i32>, arr2: Vec<i32>) -> Vec<i32> {
    let mut counts: [i32; 1001] = [0; 1001];

    for &num in &arr1 {
        counts[num as usize] += 1;
    }

    let mut answer: Vec<i32> = Vec::new();

    for &num in &arr2 {
        let count: i32 = counts[num as usize];

        for _ in 0..count {
            answer.push(num);
        }
        counts[num as usize] = 0;
    }

    for (index, &count) in counts.iter().enumerate() {
        for _ in 0..count {
            answer.push(index as i32);
        }
    }

    answer
}

fn main() {
    let arr1: Vec<i32> = vec![7, 2, 9, 2, 5, 3];
    let arr2: Vec<i32> = vec![2, 9];
    println!(
        "brute: {:?}",
        relative_sort_array_brute(arr1.clone(), arr2.clone())
    );
    println!(
        "optimal: {:?}",
        relative_sort_array_optimal(arr1.clone(), arr2.clone())
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(arr1: Vec<i32>, arr2: Vec<i32>, expected: Vec<i32>) {
        assert_eq!(
            relative_sort_array_brute(arr1.clone(), arr2.clone()),
            expected,
            "brute"
        );
        assert_eq!(
            relative_sort_array_optimal(arr1.clone(), arr2.clone()),
            expected,
            "optimal"
        );
    }

    #[test]
    fn some_numbers_left_over() {
        check(vec![7, 2, 9, 2, 5, 3], vec![2, 9], vec![2, 2, 9, 3, 5, 7]);
    }

    #[test]
    fn nothing_left_over() {
        check(vec![1, 3, 1, 2], vec![3, 1, 2], vec![3, 1, 1, 2]);
    }

    #[test]
    fn leftover_repeats() {
        check(vec![8, 4, 8, 6], vec![6], vec![6, 4, 8, 8]);
    }

    #[test]
    fn smallest_and_largest_values() {
        check(vec![1000, 0, 5], vec![5], vec![5, 0, 1000]);
    }
}
