struct NumArray {
    signs: Vec<i32>,
}

impl NumArray {
    //Time: O(n)        Space:O(n)
    fn new(nums: Vec<i32>) -> Self {
        let mut total: i32 = 0;
        let mut signs: Vec<i32> = vec![0];

        for num in nums {
            total += num;
            signs.push(total);
        }
        NumArray { signs }
    }

    //Time: O(1)        Space:O(1)
    fn sum_range(&self, left: i32, right: i32) -> i32 {
        let left: usize = left as usize;
        let right: usize = right as usize;

        self.signs[right + 1] - self.signs[left]
    }
}

fn main() {
    let array: NumArray = NumArray::new(vec![-2, 0, 3, -5, 2, -1]);
    println!("{:?}", array.signs);
    println!("0 to 2: {}", array.sum_range(0, 2));
    println!("2 to 5: {}", array.sum_range(2, 5));
}
