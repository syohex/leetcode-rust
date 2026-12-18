fn find_mirror_exception(nums: Vec<i32>) -> i32 {
    use std::collections::HashSet;

    fn f(n: i32) -> i32 {
        let mut n = n;
        let mut v = 0;
        while n > 0 {
            v = 10 * v + n % 10;
            n /= 10;
        }

        v
    }

    let s: HashSet<_> = nums.into_iter().collect();
    if let Some(v) = s.iter().find(|&&n| !s.contains(&f(n))) {
        *v
    } else {
        -1
    }
}

fn main() {
    let ret = find_mirror_exception(vec![19, 18, 18, 18, 91]);
    println!("ret={ret}");
}

#[test]
fn test() {
    assert_eq!(find_mirror_exception(vec![10, 1]), -1);
    assert_eq!(find_mirror_exception(vec![19, 18, 18, 18, 91]), 18);
    assert_eq!(find_mirror_exception(vec![7]), -1);
}
