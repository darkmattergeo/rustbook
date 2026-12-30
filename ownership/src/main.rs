fn main() {
    // let mut s = String::from("hello");
    // s.push_str(", world");
    // // take_ownership(s);
    // println!("{}", calculate_length(&s));
    // println!("{s}");

    let s = String::from("hello world");
    let first_word_index = first_word(&s);
    println!("{first_word_index}");
}

// fn take_ownership(x: String) {
//     println!("take_ownership: {x}")
// }
//
// fn calculate_length(s: &String) -> usize {
//     s.len()
// }

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }

    s
}
