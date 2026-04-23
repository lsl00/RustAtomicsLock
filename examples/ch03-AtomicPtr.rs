use std::{sync::atomic::AtomicPtr, thread, time::Duration};
use std::sync::atomic::Ordering::*;
fn get_data(x : i32) -> &'static i32 {
    static PTR: AtomicPtr<i32> = AtomicPtr::new(std::ptr::null_mut());

    let mut p : *mut i32 = PTR.load(Acquire);
    if p.is_null() {
        let F = ||{
            let thread_id = thread::current().id();
            println!("{thread_id:?}");
            thread::sleep(Duration::from_millis(50));
            x
        };
        p = Box::into_raw(Box::new(F()));
        
        if let Err(e) = PTR.compare_exchange(
            std::ptr::null_mut(), p, Release, Acquire
        ) {
            drop(unsafe { Box::from_raw(p) });
            p = e;
        }
    }
    unsafe { &*p }
}

fn main() {
    thread::scope(|s| {
        for i in 0..4 {
            s.spawn(move ||{
                println!("{}",get_data(i));
            });
        }
    });
}