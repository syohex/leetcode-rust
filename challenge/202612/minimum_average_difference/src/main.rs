fn minimum_average_differences(nums: Vec<i32>) -> i32 {
    let mut right = nums.iter().fold(0i64, |acc, &n| acc + n as i64);
    let len = nums.len() as i64;

    let mut left = 0;
    let mut min_avg = i64::MAX;
    let mut ret = len;
    for (i, n) in nums.into_iter().enumerate() {
        let i = i as i64;
        let n = n as i64;
        left += n;
        right -= n;

        let left_avg = left / (i + 1);
        let right_avg = if i == len - 1 {
            0
        } else {
            right / (len - i - 1)
        };
        let avg = (left_avg - right_avg).abs();
        if avg < min_avg {
            min_avg = avg;
            ret = i;
        }
    }

    ret as i32
}

fn main() {
    let ret = minimum_average_differences(vec![2, 5, 3, 9, 5, 3]);
    println!("ret={ret}");
}

#[test]
fn test() {
    assert_eq!(minimum_average_differences(vec![2, 5, 3, 9, 5, 3]), 3);
    assert_eq!(minimum_average_differences(vec![0]), 0);
}
