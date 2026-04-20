use std::cell::Cell;

fn f(a: &Cell<i32>,b: &Cell<i32>) {
    let before = a.get();
    b.set(b.get()+1);
    let after = a.get();
    if before != after {
        println!("Different!");
    }
}

fn main() {
    let cell = Cell::new(1);
    f(&cell,&cell);
}