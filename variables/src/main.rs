const THREE_HOURS_IN_SECONDS: u16 = 60 * 60 * 3;

fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    println!("The seconds in three hours are: {THREE_HOURS_IN_SECONDS}");

    {
        let x = x * 2;
        println!("\tThe value of x in the new scope is: {x}");
    }

    println!("The value of x in the main scope is: {x}");

    let spaces = "    ";
    let spaces = spaces.len();
    println!("The best tab width is {spaces} spaces. Periodt.");

    let sht: char = 'Щ';
    println!("sht is supposedly utf8: {sht}");

    let tup = (500i32, 6.4f64, 1u8);

    let (x, y, z) = tup;

    println!("The value of x is: {x}");
    println!("The value of y is: {y}");
    println!("The value of z is: {z}");

    let arr: [u8; 5] = [1, 2, 3, 4, 5];

    println!("arr = {:?}", arr);

    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];

    println!("months = {:?}", months);

    println!("fib(5) is {}", fib(8));

    for el in arr {
        print!("{el} ");
    }

    println!();

    for month in months.iter().rev().take(4) {
        print!("{month} ")
    }
}

fn fib(n: i32) -> i32 {
    if n <= 1 {
        return 1;
    }

    fib(n - 1) + fib(n - 2)
}
