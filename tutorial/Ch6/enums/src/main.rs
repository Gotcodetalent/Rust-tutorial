struct QuitMessage; // unit struct
struct MoveMessage {
    x: i32,
    y: i32,
}
struct WriteMessage(String); // tuple struct
struct ChangeColorMessage(i32, i32, i32); // tuple struct


#[derive(Debug)]
enum IpAddr {
    V4(String),
    V6(String),
    V4_sep(u8, u8, u8, u8),

}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        // method body would be defined here
        println!("{self:?}");
    }
}

fn main() {
    let home = IpAddr::V4(String::from("127.0.0.1"));
    let home_sep = IpAddr::V4_sep(127, 0, 0, 1);

    let loopback = IpAddr::V6(String::from("::1"));

    println!("home is {home:?}");
    println!("loopback is {loopback:?}");
    println!("home_sep is {home_sep:?}");

    let m = Message::Write(String::from("hello"));
    m.call();
}