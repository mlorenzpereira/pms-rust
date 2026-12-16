use std::thread;

pub fn parallel_sum(nums: &[u64], workers: usize) -> u64 {
    if nums.is_empty() {
        return 0;
    }
    let workers = workers.max(1);
    let chunk_size = nums.len().div_ceil(workers);

    let handles: Vec<thread::JoinHandle<u64>> = nums
        .chunks(chunk_size)
        .map(|chunk| {
            let owned = chunk.to_vec();
            thread::spawn(move || owned.iter().sum::<u64>())
        })
        .collect();

    handles
        .into_iter()
        .map(|h| h.join().expect("worker thread panicked"))
        .sum()
}
