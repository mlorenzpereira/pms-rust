use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

pub fn shared_counter(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let c = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    *c.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let total = *counter.lock().unwrap();
    total
}

pub fn count_words_concurrent(lines: &[String]) -> HashMap<String, usize> {
    let counts = Arc::new(Mutex::new(HashMap::new()));
    thread::scope(|s| {
        for line in lines {
            let counts = Arc::clone(&counts);
            s.spawn(move || {
                for w in line.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
                    let mut map = counts.lock().unwrap();
                    *map.entry(w.to_lowercase()).or_insert(0) += 1;
                }
            });
        }
    });
    Arc::try_unwrap(counts).unwrap().into_inner().unwrap()
}
