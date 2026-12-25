use super::*;

#[test]
fn simple_v2_react_http_parsing_bounds_and_auth() {
    let ok = "POST /v2/react/happy/85/0/120/hi_there HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n";
    let st = state::parse_v2_react(ok, "k").unwrap();
    assert_eq!(st.animation_name(), "happy");
    assert_eq!(st.intensity, 85);
    assert_eq!(st.duration_ms, 0);
    assert_eq!(st.resolved_duration_ms(), 2500);
    assert_eq!(st.speed_pct, 120);
    assert!(st.bubble_set);
    assert_eq!(st.bubble.text.as_str(), "hi there");
    assert_eq!(
        state::parse_v2_react(ok, "bad").unwrap_err(),
        animation::V2WireError::Forbidden
    );
    let default_dash = "POST /v2/react/dance/50/-/100/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n";
    let st = state::parse_v2_react(default_dash, "k").unwrap();
    assert_eq!(st.animation_name(), "dance");
    assert_eq!(st.duration_ms, 0);
    assert!(!st.bubble_set);
    let clamp_low = state::parse_v2_react(
        "POST /v2/react/dance/50/7/100/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "k",
    )
    .unwrap();
    assert_eq!(clamp_low.duration_ms, 100);
    let clamp_high = state::parse_v2_react(
        "POST /v2/react/dance/50/999999/100/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "k",
    )
    .unwrap();
    assert_eq!(clamp_high.duration_ms, 600_000);
    let unknown = state::parse_v2_react(
        "POST /v2/react/not_real/50/0/100/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "k",
    )
    .unwrap_err();
    assert_eq!(
        unknown,
        animation::V2WireError::Reject(V2Reason::UnknownAnimation)
    );
    let noop = state::parse_v2_react(
        "POST /v2/react/no_reaction/50/0/100/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "k",
    )
    .unwrap();
    assert!(noop.no_reaction);
    for bad in [
        "POST /v2/react/happy/101/0/100/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "POST /v2/react/happy/50/0/24/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "POST /v2/react/happy/50/0/201/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "POST /v2/react/happy/50/0/100/too_long_text_that_is_over_limit HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "POST /v2/react/happy/50/0/100/a%2Fb HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "POST /v2/react/happy/50/0/100/a/b HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "GET /v2/react/happy/50/0/100/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
    ] {
        assert_eq!(
            state::parse_v2_react(bad, "k").unwrap_err(),
            animation::V2WireError::Malformed,
            "{bad}"
        );
    }
}

#[test]
fn pipe_state_grammar_roundtrip_and_bounds() {
    let parts = pipe_parts();
    let body = pipe_body(&parts);
    assert!(body.len() <= 1024);
    let st = state::parse_v2_state_body(&body).unwrap();
    assert_eq!(
        st.emotion,
        Some(esp_cat::animation::token_id(EMOTION_TOKENS, "happy").unwrap())
    );
    assert_eq!(st.animation_name(), "dance");
    assert_eq!(st.intensity, 85);
    assert_eq!(st.duration_ms, 0);
    assert_eq!(st.speed_pct, 120);
    assert_eq!(st.look[0], Some(3));
    assert_eq!(st.look[1], Some(2));
    assert_eq!(st.face[0], Some(3));
    assert_eq!(st.track_count, 4);
    assert_eq!(st.effect_count, 1);
    assert_eq!(st.bubble.kind, 1);
    assert_eq!(st.bubble.icon, 1);
    assert_eq!(st.bubble.text.as_str(), "NVDA");
    assert_eq!(st.bubble.value.as_str(), "187.42");
    assert_eq!(st.bubble.secondary.as_str(), "+4.82%");
    assert_eq!(st.priority, 85);
    assert_eq!(st.cooldown_ms, 1000);
    assert!(st.transition_set);
    assert!(st.transition.restore_previous);

    let http = http_v2_state(&body, "k");
    let st2 = state::parse_v2_state(&http, "k").unwrap();
    assert_eq!(st2, st);
    assert_eq!(
        state::parse_v2_state(&http, "bad").unwrap_err(),
        animation::V2WireError::Forbidden
    );
    assert_eq!(
        state::parse_v2_state(&http.replace("text/plain", "application/json"), "k").unwrap_err(),
        animation::V2WireError::Malformed
    );
    let mut bad_len = http;
    bad_len = bad_len.replace("Content-Length: ", "Content-Length: 1");
    assert_eq!(
        state::parse_v2_state(&bad_len, "k").unwrap_err(),
        animation::V2WireError::Malformed
    );
    assert_eq!(
        state::parse_v2_state_body("v1|happy|dance|50|0|100|-|-|-|-|-|-|-|-").unwrap_err(),
        animation::V2WireError::Reject(V2Reason::UnsupportedSchema)
    );
    assert_eq!(
        state::parse_v2_state_body("").unwrap_err(),
        animation::V2WireError::Malformed
    );
    let unknown_emotion = body.replace("|happy|dance|", "|bogus|dance|");
    assert_eq!(
        state::parse_v2_state_body(&unknown_emotion).unwrap_err(),
        animation::V2WireError::Reject(V2Reason::UnknownToken)
    );
    let unknown_face = body.replace(
        "face:happy,smile,upright,up_right,raised",
        "face:happy,smile,upright,sideways,raised",
    );
    assert_eq!(
        state::parse_v2_state_body(&unknown_face).unwrap_err(),
        animation::V2WireError::Reject(V2Reason::UnknownToken)
    );
    let unknown_effect = body.replace("effects:coin_rain:60:4000", "effects:laser:60:4000");
    assert_eq!(
        state::parse_v2_state_body(&unknown_effect).unwrap_err(),
        animation::V2WireError::Reject(V2Reason::UnknownToken)
    );
    let unknown_track = body.replace("body:bounce", "tail:nod");
    assert_eq!(
        state::parse_v2_state_body(&unknown_track).unwrap_err(),
        animation::V2WireError::Reject(V2Reason::UnknownToken)
    );
    let too_many_tracks = body.replace(
        "head:nod:2:100:85:60:700",
        "head:nod:2:100:85:60:700;eyes:blink:1:100:50:0:0;eyes:look:1:100:50:0:0;mouth:chew:1:100:50:0:0;tail:wag:1:100:50:0:0;ears:twitch:1:100:50:0:0",
    );
    assert_eq!(
        state::parse_v2_state_body(&too_many_tracks).unwrap_err(),
        animation::V2WireError::Reject(V2Reason::LimitExceeded)
    );
    let too_many_effects = body.replace(
        "effects:coin_rain:60:4000",
        "effects:coin_rain:60:4000;hearts:50:1000;sparkle:50:1000;note:50:1000;steam:50:1000",
    );
    assert_eq!(
        state::parse_v2_state_body(&too_many_effects).unwrap_err(),
        animation::V2WireError::Reject(V2Reason::LimitExceeded)
    );
    let long_text = body.replace("NVDA", "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    assert_eq!(
        state::parse_v2_state_body(&long_text).unwrap_err(),
        animation::V2WireError::Reject(V2Reason::LimitExceeded)
    );
    let long_value = body.replace("187.42", "12345678901234567");
    assert_eq!(
        state::parse_v2_state_body(&long_value).unwrap_err(),
        animation::V2WireError::Reject(V2Reason::LimitExceeded)
    );
    let huge = "v2|".to_string() + &"a".repeat(1024);
    assert_eq!(
        state::parse_v2_state_body(&huge).unwrap_err(),
        animation::V2WireError::Reject(V2Reason::LimitExceeded)
    );
    let noop = "v2|no_reaction|-|-|0|-|-|-|-|-|-|-|-|-";
    assert!(state::parse_v2_state_body(noop).unwrap().no_reaction);
}

#[test]
fn application_response_json_and_status_mapping() {
    assert_eq!(
        response_json(&"x".repeat(192), V2Outcome::Accepted).as_bytes(),
        br#"{"error":"response_too_large"}"#
    );
    assert!(!V2Outcome::Accepted.played());
    let hidden = response_json("happy", V2Outcome::Accepted);
    assert!(
        std::str::from_utf8(hidden.as_bytes())
            .unwrap()
            .contains(r#""accepted":true,"played":false,"reason":"suppressed""#)
    );
    let ok = response_json("happy", V2Outcome::Played);
    assert_eq!(
        core::str::from_utf8(ok.as_bytes()).unwrap(),
        "{\"received\":true,\"accepted\":true,\"played\":true,\"reason\":\"started\",\"animation\":\"happy\",\"version\":2}"
    );
    assert_eq!(V2Outcome::Accepted.status_code(), 200);
    let rejected = response_json("", V2Outcome::Rejected(V2Reason::Meeting));
    let s = core::str::from_utf8(rejected.as_bytes()).unwrap();
    assert!(s.contains(r#""animation":null"#));
    assert!(s.contains("\"received\":true"));
    assert!(s.contains("\"accepted\":false"));
    assert!(s.contains("\"played\":false"));
    assert!(s.contains("\"reason\":\"meeting\""));
    assert_eq!(V2Outcome::Rejected(V2Reason::Meeting).status_code(), 409);
    assert_eq!(V2Outcome::Rejected(V2Reason::Timeout).reason(), "timeout");
    let noop = response_json("no_reaction", V2Outcome::NoReaction);
    let s = core::str::from_utf8(noop.as_bytes()).unwrap();
    assert!(s.contains("\"accepted\":false"));
    assert!(s.contains("\"played\":false"));
    assert!(s.contains("\"reason\":\"no_reaction\""));
    assert_eq!(V2Outcome::NoReaction.status_code(), 200);
    for r in [
        V2Reason::Meeting,
        V2Reason::Offline,
        V2Reason::Cooldown,
        V2Reason::Priority,
        V2Reason::Touch,
        V2Reason::NoReaction,
        V2Reason::UnknownAnimation,
        V2Reason::UnknownToken,
        V2Reason::LimitExceeded,
        V2Reason::UnsupportedSchema,
        V2Reason::UnsupportedFeature,
        V2Reason::Timeout,
    ] {
        assert!(!r.as_str().is_empty());
        assert!(response_json("x", V2Outcome::Rejected(r)).as_bytes().len() <= 192);
    }
}

#[test]
fn openapi_examples_match_firmware() {
    let spec = include_str!(concat!(env!("OUT_DIR"), "/openapi.json"));
    let page = include_str!(concat!(env!("OUT_DIR"), "/swagger.html"));
    assert!(page.contains(spec));
    assert_eq!(spec.matches(r#""/ota":"#).count(), 1);
    assert!(spec.contains("Read firmware status"));
    assert!(spec.contains("Install signed firmware"));
    assert!(page.contains("supportedSubmitMethods:[]"));
    assert_eq!(spec.contains("\"/debug\""), cfg!(feature = "debug-api"));
    for path in [
        "/v2/caps",
        "/v2/state",
        "/v2/notify",
        "/v2/watch",
        "/v2/bell",
        "/v2/bell/quiet",
        "/v2/visitor",
        "/logs",
        "/react/",
        "/v2/react/",
        "/{temperature}",
    ] {
        assert!(spec.contains(&format!("\"{path}")), "{path}");
    }
    let body = spec
        .split_once("\"/v2/state\":")
        .unwrap()
        .1
        .split_once("\"example\":\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    assert!(body.len() <= 1024);
    assert!(esp_cat::animation::parse_pipe_state(body).is_ok());
}

#[test]
fn openapi_visitor_accepts_empty_or_hex_in_both_media_types() {
    let spec = include_str!(concat!(env!("OUT_DIR"), "/openapi.json"));
    let operation = spec.split_once(r#""/v2/visitor":"#).unwrap().1;
    let body = operation.split_once(r#""responses":"#).unwrap().0;
    assert!(body.contains(r#""required":false"#));
    for media in ["application/octet-stream", "text/plain"] {
        let schema = body
            .split_once(media)
            .unwrap()
            .1
            .split_once("},")
            .unwrap()
            .0;
        assert!(schema.contains(r#""pattern":"^([0-9a-f]{64})?$""#));
    }
}

#[test]
fn noop_validates_all_parameters() {
    for (i, value) in [(1, "101"), (2, "abc"), (3, "0"), (4, "%")] {
        let mut parts = ["no_reaction", "50", "0", "100", "-"];
        parts[i] = value;
        assert!(parse_simple_react(&parts).is_err());
    }
}

#[test]
fn notify_schema_matches_parser_limit() {
    let spec = include_str!(concat!(env!("OUT_DIR"), "/openapi.json"));
    let body = spec
        .split_once(r#""/v2/notify":"#)
        .unwrap()
        .1
        .split_once(r#""responses":"#)
        .unwrap()
        .0;
    assert!(body.contains(&format!(
        r#""maxLength":{}"#,
        state::framing::MAX_NOTICE_BYTES
    )));
}
