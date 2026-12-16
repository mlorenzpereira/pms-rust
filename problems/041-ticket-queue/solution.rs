use std::collections::VecDeque;

pub fn round_robin(jobs: &[(&str, u32)], quantum: u32) -> Vec<String> {
    let mut queue: VecDeque<(String, u32)> = jobs
        .iter()
        .map(|(name, work)| (name.to_string(), *work))
        .collect();
    let mut finished = Vec::new();
    while let Some((name, remaining)) = queue.pop_front() {
        if remaining <= quantum {
            finished.push(name);
        } else {
            queue.push_back((name, remaining - quantum));
        }
    }
    finished
}
