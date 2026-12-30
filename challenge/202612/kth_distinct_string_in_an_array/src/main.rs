fn kth_distinct(arr: Vec<String>, k: i32) -> String {
    use std::collections::HashMap;

    let mut h = HashMap::new();
    for s in &arr {
        *h.entry(s).or_insert(0) += 1;
    }

    let mut n = 0;
    for s in &arr {
        if let Some(v) = h.get(s)
            && *v == 1
        {
            n += 1;
            if n == k {
                return s.to_string();
            }
        }
    }

    String::new()
}

fn main() {
    let arr: Vec<String> = vec![
        "d".to_string(),
        "b".to_string(),
        "c".to_string(),
        "b".to_string(),
        "c".to_string(),
        "a".to_string(),
    ];
    let k: i32 = 2;
    let ret = kth_distinct(arr, k);
    println!("ret={ret}");
}

#[test]
fn test() {
    {
        let arr: Vec<String> = vec![
            "d".to_string(),
            "b".to_string(),
            "c".to_string(),
            "b".to_string(),
            "c".to_string(),
            "a".to_string(),
        ];
        let k: i32 = 2;
        let ret = kth_distinct(arr, k);
        assert_eq!(ret, "a")
    }
    {
        let arr: Vec<String> = vec!["aaa".to_string(), "aa".to_string(), "a".to_string()];
        let k: i32 = 1;
        let ret = kth_distinct(arr, k);
        assert_eq!(ret, "aaa")
    }
    {
        let arr: Vec<String> = vec!["a".to_string(), "b".to_string(), "a".to_string()];
        let k: i32 = 3;
        let ret = kth_distinct(arr, k);
        assert_eq!(ret, "")
    }
}
