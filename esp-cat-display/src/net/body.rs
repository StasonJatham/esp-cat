pub fn content_length(head: &str, notify: bool) -> Option<usize> {
    let mut lines = head.lines();
    let first = lines.next()?;
    if notify && first != "POST /v2/notify HTTP/1.1" {
        return None;
    }
    let mut length = None;
    let mut typed = false;
    for line in lines.take_while(|line| !line.is_empty()) {
        let (key, value) = line.split_once(':')?;
        if key.trim() != key || key.eq_ignore_ascii_case("transfer-encoding") {
            return None;
        }
        let value = value.trim();
        if key.eq_ignore_ascii_case("content-length") {
            if length.is_some() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            length = Some(value.parse::<usize>().ok()?);
        } else if notify && key.eq_ignore_ascii_case("content-type") {
            if typed
                || !value
                    .split(';')
                    .next()?
                    .trim()
                    .eq_ignore_ascii_case("text/plain")
            {
                return None;
            }
            typed = true;
        }
    }
    length.filter(|n| !notify || (typed && (1..=470).contains(n)))
}

pub fn clear(bytes: &mut [u8]) {
    bytes.fill(0);
    core::hint::black_box(bytes);
}

pub fn status_json(id: u32, status: &str, remaining_ms: u32) -> esp_cat::logbuf::Buf<96> {
    use core::fmt::Write;
    let mut payload = esp_cat::logbuf::Buf::new();
    if write!(
        payload,
        r#"{{"id":{id},"status":"{status}","remaining_ms":{remaining_ms}}}"#
    )
    .is_err()
    {
        return esp_cat::logbuf::Buf::overflow();
    }
    payload
}
