use std::{sync::atomic::AtomicBool, thread, time::Duration};
use std::sync::atomic::{Ordering::*, fence};
static mut DATA: [usize; 10] = [0;10];

const ATOMIC_FALSE: AtomicBool = AtomicBool::new(false);
static READY: [AtomicBool; 10] = [ATOMIC_FALSE; 10];

fn calc(i : usize) -> usize {
    thread::sleep(Duration::from_millis(30));
    i * i
}
fn main() {
    for i in 0..10 {
        thread::spawn(move || {
            let data = calc(i);
            unsafe {DATA[i] = data;}
            READY[i].store(true,Release);
        });
    }
    thread::sleep(Duration::from_millis(30));
    let ready : [bool;10] = std::array::from_fn(|i| READY[i].load(Relaxed));
    if ready.contains(&true) {
        fence(Acquire);
        for i in 0..10 {
            if ready[i] {
                println!("data{i} = {}",unsafe {DATA[i]});
            }
        }
    }
}