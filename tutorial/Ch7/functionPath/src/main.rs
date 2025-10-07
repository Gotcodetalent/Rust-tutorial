use functionPath::eat_at_restaurant;

fn main() {
    let mut customers = 0;
    customers = eat_at_restaurant(&mut customers);
    println!("customers = {customers}");  
}
