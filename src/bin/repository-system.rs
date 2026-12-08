struct User {
    id: u64,
    name: String,
    email: String,
}

struct Product {
    id: u64,
    name: String,
    price: u64,
}

trait Entity {
    fn id(&self) -> u64;
}

struct Repository<T> {
    product_use: T
}

fn main() {
    
}