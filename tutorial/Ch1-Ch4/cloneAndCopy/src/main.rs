fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1-value: {s1}, s1: {:p}", &s1);
    println!("s2-value: {s2}, s2: {:p}", &s2);

    let x = 5;
    let y = x;

    println!("x-value: {x}, x: {:p}", &x);
    println!("y-value: {y}, y: {:p}", &y);
}
