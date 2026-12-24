use ctutils::CtEq;
use sha2::{Digest, Sha256};

#[derive(Clone, Copy)]
pub struct PanelKey(pub [u8; 32]);

#[cfg(not(target_arch = "xtensa"))]
impl From<&str> for PanelKey {
    fn from(key: &str) -> Self {
        Self(Sha256::digest(key.as_bytes()).into())
    }
}

pub fn authorized(req: &str, key: impl Into<PanelKey>) -> bool {
    let mut keys = req
        .lines()
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.eq_ignore_ascii_case("X-Panel-Key"));
    let Some((_, value)) = keys.next() else {
        return false;
    };
    let value = value.trim();
    if value.is_empty() || keys.next().is_some() {
        return false;
    }
    let digest: [u8; 32] = Sha256::digest(value.as_bytes()).into();
    bool::from(digest.ct_eq(&key.into().0))
}

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidAddress;

pub fn parse_log_client(env: Option<&str>) -> Result<Option<[u8; 4]>, InvalidAddress> {
    match env {
        None => Ok(None),
        Some(s) => parse_ipv4(s).map(Some).ok_or(InvalidAddress),
    }
}

pub fn allow_log_peer(remote: Option<[u8; 4]>, ha: [u8; 4], extra: Option<[u8; 4]>) -> bool {
    remote.is_some_and(|r| r == ha || extra == Some(r))
}

pub fn parse_ipv4(s: &str) -> Option<[u8; 4]> {
    let mut ip = [0u8; 4];
    let mut parts = s.split('.');
    for slot in &mut ip {
        let p = parts.next()?;
        if p.is_empty() || p.len() > 3 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let mut v = 0u16;
        for b in p.bytes() {
            v = v * 10 + (b - b'0') as u16;
        }
        if v > 255 {
            return None;
        }
        *slot = v as u8;
    }
    if parts.next().is_some() {
        return None;
    }
    Some(ip)
}

pub fn log_level(target: &str) -> Option<crate::logbuf::Level> {
    if target == "/logs" {
        return Some(crate::logbuf::Level::Debug);
    }
    let query = target.strip_prefix("/logs?")?;
    let mut level = crate::logbuf::Level::Debug;
    for pair in query.split('&') {
        if let Some(value) = pair.strip_prefix("level=") {
            level = crate::logbuf::Level::parse(value)?;
        }
    }
    Some(level)
}

pub fn theme_tap(x: u16, y: u16) -> bool {
    (256..320).contains(&x) && (402..480).contains(&y)
}

#[test]
fn routes_levels_auth_ipv4() {
    assert_eq!(log_level("/logs"), Some(crate::logbuf::Level::Debug));
    assert_eq!(
        log_level("/logs?level=warn"),
        Some(crate::logbuf::Level::Warn)
    );
    assert_eq!(
        log_level("/logs?level=info&x=1"),
        Some(crate::logbuf::Level::Info)
    );
    assert_eq!(log_level("/logs?level="), None);
    assert_eq!(log_level("/logs?level=bogus"), None);
    assert_eq!(log_level("/logsevil"), None);
    assert_eq!(log_level("/logs?"), Some(crate::logbuf::Level::Debug));

    let req = "GET /logs HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n";
    assert!(authorized(req, "k"));
    assert!(!authorized(
        "GET / HTTP/1.1\r\nX-Panel-Key: k\r\nx-panel-key: k\r\n\r\n",
        "k"
    ));
    assert!(!authorized("GET / HTTP/1.1\r\nX-Panel-Key: \r\n\r\n", ""));
    assert!(!authorized(req, "kk"));
    assert!(!authorized("GET /logs HTTP/1.1\r\n\r\n", "k"));
    assert!(!authorized(
        "GET /logs HTTP/1.1\r\nX-Panel-Key: x\r\n\r\n",
        "k"
    ));

    assert_eq!(parse_ipv4("192.0.2.236"), Some([192, 0, 2, 236]));
    assert_eq!(parse_ipv4("0.0.0.0"), Some([0, 0, 0, 0]));
    assert_eq!(parse_ipv4("255.255.255.255"), Some([255; 4]));
    assert_eq!(parse_ipv4("192.0.2"), None);
    assert_eq!(parse_ipv4("192.0.2.236.1"), None);
    assert_eq!(parse_ipv4("192.0.2.256"), None);
    assert_eq!(parse_ipv4("10..0.1"), None);
    assert_eq!(parse_ipv4("192.0.2.1x"), None);
    assert_eq!(parse_ipv4(""), None);

    assert_eq!(parse_log_client(None), Ok(None));
    assert_eq!(parse_log_client(Some("10.0.0.5")), Ok(Some([10, 0, 0, 5])));
    assert_eq!(parse_log_client(Some("")), Err(InvalidAddress));
    assert_eq!(parse_log_client(Some("nope")), Err(InvalidAddress));
    assert_eq!(parse_log_client(Some("10.0.0.256")), Err(InvalidAddress));

    let ha = [192, 0, 2, 236];
    assert!(!allow_log_peer(None, ha, None));
    assert!(allow_log_peer(Some(ha), ha, None));
    assert!(allow_log_peer(Some([10, 0, 0, 5]), ha, Some([10, 0, 0, 5])));
    assert!(!allow_log_peer(
        Some([10, 0, 0, 6]),
        ha,
        Some([10, 0, 0, 5])
    ));
    assert!(!allow_log_peer(Some([10, 0, 0, 5]), ha, None));
    assert!(!allow_log_peer(None, ha, Some([10, 0, 0, 5])));
}
