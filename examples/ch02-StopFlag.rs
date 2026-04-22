use std::{sync::atomic::AtomicBool, thread, time::Duration};

fn main(){
    static STOP: AtomicBool = AtomicBool::new(false);

    let background_thread = thread::spawn(||{
        let mut i = 0;
        while !STOP.load(std::sync::atomic::Ordering::Relaxed) {
            i += 1;
            thread::sleep(Duration::from_millis(100));
        }
        println!("Background loop {i} times.");
    });

    for line in std::io::stdin().lines() {
        match line.unwrap().as_str() {
            "help" => println!("Help!"),
            "stop" => break,
            cmd => println!("Unknown cmd {cmd:?}"),
        }
    }

    STOP.store(true, std::sync::atomic::Ordering::Relaxed);
    background_thread.join().unwrap();
}