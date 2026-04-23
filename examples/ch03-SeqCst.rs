use std::{sync::atomic::{AtomicBool, AtomicUsize}, thread};
use std::sync::atomic::Ordering::*;

static A : AtomicBool = AtomicBool::new(false);
static B : AtomicBool = AtomicBool::new(false);

static S: AtomicUsize = AtomicUsize::new(0);

fn main(){
    let mut cnt = 0;
    loop {
        // Will break.
        let a = thread::spawn(||{
            A.store(true, Release);
            if !B.load(Acquire) {
                S.fetch_add(1, Relaxed);
            }
        });
        let b = thread::spawn(||{
            B.store(true, Release);
            if !A.load(Acquire) {
                S.fetch_add(1, Relaxed);
            }
        });
        a.join().unwrap();
        b.join().unwrap();
        if S.load(Relaxed) == 2 {
            eprintln!("Break in {cnt} loops.");
            break;
        } else {
            cnt += 1;
        }
        S.store(0, Relaxed);
        A.store(false, Relaxed);
        B.store(false, Relaxed);
    }

    S.store(0, Relaxed);
    A.store(false, Relaxed);
    B.store(false, Relaxed);
    loop {
        // Dead loop.
        let a = thread::spawn(||{
            A.store(true, SeqCst);
            if !B.load(SeqCst) {
                S.fetch_add(1, Relaxed);
            }
        });
        let b = thread::spawn(||{
            B.store(true, SeqCst);
            if !A.load(SeqCst) {
                S.fetch_add(1, Relaxed);
            }
        });
        a.join().unwrap();
        b.join().unwrap();
        if S.load(Relaxed) == 2 {
            eprintln!("Break in {cnt} loops.");
            break;
        } else {
            cnt += 1;
        }
        S.store(0, Relaxed);
        A.store(false, Relaxed);
        B.store(false, Relaxed);
    }
}