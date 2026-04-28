use std::{hint::black_box, sync::atomic::AtomicU64, thread, time::Instant};

static A: [AtomicU64;3] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];

fn main(){
    black_box(&A);

    thread::spawn(|| {
        loop {
            A[0].store(0, std::sync::atomic::Ordering::Relaxed);
            A[2].store(0, std::sync::atomic::Ordering::Relaxed);
        }
    });

    let start = Instant::now();
    for _ in 0..1_000_000_000 {
        black_box(A[1].load(std::sync::atomic::Ordering::Relaxed));
    }
    println!("{:?}",start.elapsed());
}