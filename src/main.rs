mod classes;

class!{
    Point:(x:u32,y:u32) => {x:u32,y:u32};{}:
    fn new(x:u32,y:u32) -> Self {
        Self {x:x,y:y}
    },
}
fn main() {
    println!("Hello, world!");
}
