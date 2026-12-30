fn main() {
    let four = IpAddrKind::V4(String::from("192.168.0.1"));
    let six = IpAddrKind::V6(String::from("::1"));

    route(four);
    route(six);

    let m = Message::Write(String::from("hello, there"));
    m.call();
}

enum IpAddrKind {
    V4(String),
    V6(String),
}

fn route(ip: IpAddrKind) {
    match ip {
        IpAddrKind::V4(s) => println!("the ip is v4: {s}"),
        IpAddrKind::V6(s) => println!("the ip is v6: {s}"),
    }
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        println!("you called Message.call()");
    }
}
