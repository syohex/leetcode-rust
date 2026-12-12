fn max_product(nums: Vec<i32>) -> i64 {
    let mut nums: Vec<_> = nums.into_iter().map(|n| n as i64).collect();
    nums.sort_unstable();
    let len = nums.len();

    let v1 = (nums[len - 2] * nums[len - 1]).abs();
    let v2 = (nums[len - 1] * nums[0]).abs();
    let v3 = (nums[0] * nums[1]).abs();

    let v = std::cmp::max(v1, std::cmp::max(v2, v3));
    v * 100_000
}

fn main() {
    let ret = max_product(vec![-5, 7, 0]);
    println!("ret={ret}");
}

#[test]
fn test() {
    assert_eq!(max_product(vec![-5, 7, 0]), 3500000);
    assert_eq!(max_product(vec![-4, -2, -1, -3]), 1200000);
    assert_eq!(max_product(vec![0, 10, 0]), 0);
}
