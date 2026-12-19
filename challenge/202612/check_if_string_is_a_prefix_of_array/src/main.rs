fn is_prefix_string(s: String, words: Vec<String>) -> bool {
    let mut p = &s[0..];

    for w in words {
        if !p.starts_with(&w) {
            return false;
        }

        p = &p[w.len()..];
        if p.is_empty() {
            return true;
        }
    }

    false
}

fn main() {
    let s: String = "iloveleetcode".to_string();
    let words: Vec<String> = vec![
        "i".to_string(),
        "love".to_string(),
        "leetcode".to_string(),
        "apples".to_string(),
    ];
    let ret = is_prefix_string(s, words);
    println!("ret={ret}");
}

#[test]
fn test() {
    {
        let s: String = "ccccccccc".to_string();
        let words: Vec<String> = vec![
            "c".to_string(),
            "cc".to_string(),
        ];
        assert!(!is_prefix_string(s, words));
    }
    {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec![
            "i".to_string(),
            "love".to_string(),
            "leetcode".to_string(),
            "apples".to_string(),
        ];
        assert!(is_prefix_string(s, words));
    }
    {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec![
            "apples".to_string(),
            "i".to_string(),
            "love".to_string(),
            "leetcode".to_string(),
        ];
        assert!(!is_prefix_string(s, words));
    }
}
