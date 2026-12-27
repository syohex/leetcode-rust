fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
    use std::collections::HashMap;

    let h = bulbs.into_iter().fold(HashMap::new(), |mut acc, n| {
        *acc.entry(n).or_insert(0) += 1;
        acc
    });

    let mut ret = vec![];
    for (k, v) in h {
        if v % 2 != 0 {
            ret.push(k);
        }
    }

    ret.sort_unstable();
    ret
}

fn main() {
    let ret = toggle_light_bulbs(vec![10, 30, 20, 10]);
    println!("ret={ret:?}");
}

#[test]
fn test() {
    assert_eq!(toggle_light_bulbs(vec![10, 30, 20, 10]), vec![20, 30]);
    assert_eq!(toggle_light_bulbs(vec![100, 100]), vec![]);
}
