fn main() {
    let s = String::from("OpenBMC");

    let len = s.len();

    let slice = &s[..4];
    println!("&s[..4] = {slice}");
    
    let slice = &s[4..];
    println!("&s[4..] = {slice}");

    let slice = &s[4..len];
    println!("&s[4..len] = {slice}");

    let slice = &s[..];
    println!("&s[..] = {slice}");
}
