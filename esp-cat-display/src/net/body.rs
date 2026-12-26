pub use esp_cat::state::framing::content_length;

pub fn clear(bytes: &mut [u8]) {
    bytes.fill(0);
    core::hint::black_box(bytes);
}

pub fn status_json(
    id: u32,
    status: &str,
    remaining_ms: u32,
    page: u8,
    cached: usize,
) -> esp_cat::logbuf::Buf<96> {
    use core::fmt::Write;
    let mut payload = esp_cat::logbuf::Buf::new();
    if write!(
        payload,
        r#"{{"id":{id},"status":"{status}","remaining_ms":{remaining_ms},"page":{page},"cached":{cached}}}"#
    )
    .is_err()
    {
        return esp_cat::logbuf::Buf::overflow();
    }
    payload
}
