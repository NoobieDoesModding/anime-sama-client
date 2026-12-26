use std::sync::{LazyLock, RwLock};
use url::Url;

pub const DEFAULT_SITE: &str = "https://anime-sama.tv/";
static SITE: LazyLock<RwLock<Url>> =
    LazyLock::new(|| RwLock::new(Url::parse(DEFAULT_SITE).unwrap()));

pub fn site() -> Url {
    SITE.read().unwrap().clone()
}

/// Accept a DNS name or an HTTPS origin, never a path or a credential.
pub fn parse_site(input: &str) -> Option<Url> {
    let value = input.trim().to_ascii_lowercase();
    let host = value.strip_prefix("https://").unwrap_or(&value);
    let host = host.strip_suffix('/').unwrap_or(host);
    if host.len() > 253
        || !host.contains('.')
        || !host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
    {
        return None;
    }
    let url = Url::parse(&format!("https://{host}/")).ok()?;
    (url.domain()? == host).then_some(url)
}

pub fn set_site(input: &str) -> Option<Url> {
    let url = parse_site(input)?;
    *SITE.write().unwrap() = url.clone();
    Some(url)
}

#[test]
fn accepts_only_site_roots() {
    for s in [" NEW.Example ", "HTTPS://new.example/"] {
        assert_eq!(parse_site(s).unwrap().as_str(), "https://new.example/");
    }
    for s in [
        "",
        "http://a.test",
        "a.test/path",
        "a.test?x",
        "a.test#x",
        "user@a.test",
        "a.test:80",
        "127.0.0.1",
        "a..test",
        "-a.test",
        "a.test//",
        "localhost",
    ] {
        assert!(parse_site(s).is_none(), "{s}");
    }
}
