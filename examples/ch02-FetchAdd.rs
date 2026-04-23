use std::{sync::atomic::AtomicUsize, thread, time::Duration};

fn main(){
    let num_one = &AtomicUsize::new(0);

    thread::scope(|s|{
        for _ in 0..4 {
            s.spawn(move ||{
                for _ in 0..25 {
                    thread::sleep(Duration::from_millis(50));
                    num_one.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            });
        }

        loop {
            let n = num_one.load(std::sync::atomic::Ordering::Relaxed);
            if n == 100 {break ;}
            println!("Working.. {n}/100 done.");
            thread::sleep(Duration::from_millis(300));
        }
    });
    println!("Done.");
}