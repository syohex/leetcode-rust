fn replace_digits(s: String) -> String {
    let bs: Vec<_> = s.bytes().collect();
    let mut ret = String::new();
    let len = bs.len();

    for i in (0..len).step_by(2) {
        ret.push(bs[i] as char);

        if i < len - 1 {
            let b = (bs[i] + bs[i + 1] - b'0') as char;
            ret.push(b);
        }
    }

    ret
}
fn main() {
    let ret = replace_digits("a1c1e1".to_string());
    println!("ret={ret}");
}

#[test]
fn test() {
    assert_eq!(replace_digits("a1c1e1".to_string()), "abcdef");
    assert_eq!(replace_digits("a1b2c3d4e".to_string()), "abbdcfdhe");
}
