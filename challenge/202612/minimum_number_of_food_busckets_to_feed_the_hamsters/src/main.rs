fn minimum_buckets(hamsters: String) -> i32 {
    let cs: Vec<_> = hamsters.chars().collect();
    let mut ret = 0;
    let len = cs.len();

    let mut i = 0;
    while i < len {
        if cs[i] != 'H' {
            i += 1;
            continue;
        }

        if i + 1 < len && cs[i + 1] == '.' {
            ret += 1;
            i += 3;
            continue;
        }

        if i >= 1 && cs[i - 1] == '.' {
            ret += 1;
            i += 1;
            continue;
        }

        return -1;
    }

    ret
}

fn main() {
    let ret = minimum_buckets("H..H".to_string());
    println!("ret={ret}");
}

#[test]
fn test() {
    assert_eq!(minimum_buckets("H..H".to_string()), 2);
    assert_eq!(minimum_buckets(".H.H.".to_string()), 1);
    assert_eq!(minimum_buckets(".HHH.".to_string()), -1);
}
