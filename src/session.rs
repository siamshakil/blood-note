//! Scalar ABI shared with engine/main.blood.
#[link(name = "blood_session")]
unsafe extern "C" {
    fn bw_progress(words: u64, goal: u64) -> u64;
    fn bw_pace(words: u64, elapsed_ms: u64) -> u64;
    fn bw_minutes(words: u64, goal: u64, pace: u64) -> u64;
}

// Safety: all arguments and return values are plain unsigned 64-bit integers.
// No references or allocations cross the DLL boundary.
pub fn progress(words: usize, goal: usize) -> f32 {
    unsafe { bw_progress(words as u64, goal as u64) as f32 / 10000.0 }
}
pub fn pace(words: u64, ms: u64) -> u64 {
    unsafe { bw_pace(words, ms) }
}
pub fn minutes(words: usize, goal: usize, rate: u64) -> u64 {
    unsafe { bw_minutes(words as u64, goal as u64, rate) }
}

#[test]
fn session_uses_native_blood() {
    assert_eq!(progress(75, 300), 0.25);
    assert_eq!(pace(75, 90000), 50);
    assert_eq!(minutes(75, 300, 50), 5);
}
