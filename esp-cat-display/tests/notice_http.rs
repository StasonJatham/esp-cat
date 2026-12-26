#[path = "../src/net/body.rs"]
mod body;

use body::content_length;

#[test]
fn notification_envelope_bounds_and_framing() {
    let line = "POST /v2/notify HTTP/1.1\r\n";
    for n in [1, 470, 474] {
        let head =
            format!("{line}content-type: text/plain; charset=utf-8\r\nContent-Length: {n}\r\n\r\n");
        assert_eq!(content_length(&head, true), Some(n));
    }
    assert_eq!(
        content_length(&format!("{line}Content-Length: 1\r\n\r\n"), true),
        None
    );
    for headers in [
        "",
        "Content-Length: 0",
        "Content-Length: 475",
        "Content-Length: +5",
        "Content-Length: 18446744073709551616",
        "Content-Length: 5\r\ncontent-length: 5",
        "Content-Length: 5\r\nTransfer-Encoding: chunked",
        "Content-Length: 5\r\nContent-Type: text/plain",
    ] {
        assert_eq!(
            content_length(
                &format!("{line}Content-Type: text/plain\r\n{headers}\r\n\r\n"),
                true
            ),
            None
        );
    }
    for route in ["GET /v2/notify", "POST /v2/notify?x", "POST /v2/notify/"] {
        let head =
            format!("{route} HTTP/1.1\r\nContent-Type: text/plain\r\nContent-Length: 5\r\n\r\n");
        assert_eq!(content_length(&head, true), None);
    }
    let state = "POST /v2/state HTTP/1.1\r\nContent-Length: 1024\r\n\r\n";
    assert_eq!(content_length(state, false), Some(1024));
}

#[test]
fn response_excludes_message_and_buffers_are_cleared() {
    let mut data = *b"temporary message";
    body::clear(&mut data);
    assert!(data.iter().all(|&b| b == 0));
    let payload = body::status_json(u32::MAX, "pending", 86_400_000, 255, 2);
    assert_eq!(
        payload.as_bytes(),
        br#"{"id":4294967295,"status":"pending","remaining_ms":86400000,"page":255,"cached":2}"#
    );
}

#[test]
fn shared_request_buffer_survives_until_ota_has_consumed_the_body_prefix() {
    let source = include_str!("../src/net.rs");
    let (dispatch, cleanup) = source.split_once("body::clear(&mut buf)").unwrap();
    assert!(dispatch.contains("ota::serve(&mut sock, &mut device, &buf, upload).await"));
    assert!(cleanup.contains("body::clear(&mut rx)"));
}

#[test]
fn shared_framing_rejects_ambiguous_headers() {
    for h in [
        "Content-Length: 0\r\ncontent-length: 0",
        "transfer-encoding: chunked\r\nContent-Length: 0",
        "Content-Length: +0",
        "Content-Length : 0",
        "Content-Length: ",
    ] {
        let request = format!("POST /v2/visitor HTTP/1.1\r\n{h}\r\n\r\n");
        assert_eq!(content_length(&request, false), None);
        assert_eq!(esp_cat::state::visitor::visitor_length(&request), None);
    }
    let body = format!("4294967295|4|86400000|1|{}", "€".repeat(150));
    assert_eq!(body.len(), 474);
    assert!(
        esp_cat::notice::Presentation::new()
            .command(&body, 0)
            .is_some()
    );
}
