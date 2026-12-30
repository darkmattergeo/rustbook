use crate::garden::vegetables::Asparagus;
use packages::eat_at_restaurant;

pub mod garden;
fn main() {
    let plant = Asparagus {};
    println!("I'm growing {plant:?}");
    eat_at_restaurant();
}
