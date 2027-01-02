use generics::{NewsArticle, Pair, SocialPost, Summary};
fn main() {
    let v = vec![1, 2, 5, 4, 3];
    let largest = largest(&v);

    println!("{largest}");

    // let wont_work = Point { x: 5, y: 4.0 };
    let a: Point<f32> = Point { x: 1.0, y: 1.0 };
    let dist = a.distance_from_origin();

    println!("a's distance from origin is: {dist}");

    let post = SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        repost: false,
    };

    println!("1 new post: {}", post.summarize());

    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from(
            "The Pittsburgh Penguins once again are the best \
             hockey team in the NHL.",
        ),
    };

    println!("New article available! {}", article.summarize());

    notify(&post);
    notify(&article);

    let l = longest_with_an_announcement("hi", ", there", 5);
    println!("{l}");
}

struct Point<T> {
    x: T,
    y: T,
}

impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

fn longest_with_an_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: std::fmt::Display,
{
    println!("Announcement! {ann}");
    if x.len() > y.len() { x } else { y }
}
