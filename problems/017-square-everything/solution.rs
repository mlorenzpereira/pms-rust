pub fn squares(nums: &[i32]) -> Vec<i32> {
    nums.iter().map(|x| x * x).collect()
}
