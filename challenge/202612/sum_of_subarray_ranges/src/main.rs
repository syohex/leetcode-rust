fn sub_array_ranges(nums: Vec<i32>) -> i64 {
    let mut ret = 0i64;
    let len = nums.len();

    for i in 0..len {
        let mut min = nums[i];
        let mut max = nums[i];
        for j in i..len {
            min = std::cmp::min(min, nums[j]);
            max = std::cmp::max(max, nums[j]);
            ret += (max - min) as i64;
        }
    }
    ret
}

fn main() {
    let ret = sub_array_ranges(vec![1, 2, 3]);
    println!("ret={ret}");
}

#[test]
fn test() {
    assert_eq!(sub_array_ranges(vec![1, 2, 3]), 4);
    assert_eq!(sub_array_ranges(vec![1, 3, 3]), 4);
    assert_eq!(sub_array_ranges(vec![4, -2, -3, 4, 1]), 59);
}
