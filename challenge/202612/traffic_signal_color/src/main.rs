fn traffic_signal(timer: i32) -> String {
    match timer {
        0 => "Green".to_string(),
        30 => "Orange".to_string(),
        n if n > 30 && n <= 90 => "Red".to_string(),
        _ => "Invalid".to_string(),
    }
}

fn main() {
    let ret = traffic_signal(60);
    println!("ret={ret}");
}

#[test]
fn test() {
    assert_eq!(traffic_signal(60), "Red");
    assert_eq!(traffic_signal(5), "Invalid");
}
