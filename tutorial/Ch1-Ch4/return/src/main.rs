fn foo1() -> u32 {
    6
}

fn foo2() -> u32{
    let x = 2;

    return x;

    let x = 4;

    return x;
}

fn main() {
    let y1 = foo1();
    let y2 = foo2();

    println!("The value of y1 is: {y1}");
    println!("The value of y2 is: {y2}");
}
