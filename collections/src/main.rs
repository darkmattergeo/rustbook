fn main() {
    vectors();
    hashmaps();
}

fn vectors() {
    let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8];
    println!("{v:?}");

    let third: &i32 = &v[2];
    println!("3rd: {third}");

    let third = v.get(2);
    match third {
        Some(n) => println!("{n}"),
        None => println!("v doesn't have a third element."),
    };

    if let Some(n) = v.get(999) {
        println!("the 999th element of v is: {n}");
    } else {
        println!("v doesn't have a 999th element.");
    }

    for i in &v {
        print!("{i}");
    }
    println!();

    for i in &mut v {
        *i += 50;
    }

    println!("{v:?}");
}

fn hashmaps() {
    use std::collections::HashMap;

    let mut scores: HashMap<String, i32> = HashMap::new();

    scores.insert(String::from("blue"), 10);
    scores.insert(String::from("yellow"), 50);

    println!("{scores:#?}");

    let team_name = String::from("blue");
    let score = scores.get(&team_name).copied().unwrap_or(0);

    println!("The score of {team_name} is {score}!");
}
