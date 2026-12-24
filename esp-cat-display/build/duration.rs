pub const MIN_DURATION_MS: u32 = 100;
pub const MAX_DURATION_MS: u32 = 600_000;

pub fn validate_duration(n: u64) -> Result<u32, String> {
    if !(MIN_DURATION_MS as u64..=MAX_DURATION_MS as u64).contains(&n) {
        return Err(format!(
            "duration_ms {n} out of range {MIN_DURATION_MS}..{MAX_DURATION_MS}"
        ));
    }
    Ok(n as u32)
}
