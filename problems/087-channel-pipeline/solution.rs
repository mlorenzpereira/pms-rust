use std::sync::mpsc;
use std::thread;

pub fn squares_via_channel(nums: &[i64], workers: usize) -> Vec<i64> {
    let workers = workers.max(1);
    let chunk = ((nums.len() + workers - 1) / workers).max(1);
    let (tx, rx) = mpsc::channel::<i64>();
    let mut handles = Vec::new();
    for part in nums.chunks(chunk) {
        let tx = tx.clone();
        let part = part.to_vec();
        handles.push(thread::spawn(move || {
            for n in part {
                tx.send(n * n).unwrap();
            }
        }));
    }
    drop(tx);
    let mut out: Vec<i64> = rx.iter().collect();
    for h in handles {
        h.join().unwrap();
    }
    out.sort();
    out
}
