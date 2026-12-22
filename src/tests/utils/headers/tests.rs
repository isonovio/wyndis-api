use axum::http::HeaderValue;
use serde::Deserialize;

use super::*;

#[derive(Debug, Deserialize, Eq, PartialEq)]
struct Fields {
    name: String,
    id: u32,
}

fn headers(value: &[u8]) -> HeaderMap {
    HeaderMap::from_iter([(
        "x-test".parse().unwrap(),
        HeaderValue::from_bytes(value).unwrap(),
    )])
}

#[test]
fn a_missing_header_is_told_from_one_that_is_not_plain_text() {
    assert_eq!(text(&headers(b"plain"), "x-test"), Ok("plain"));
    assert_eq!(
        text(&headers(b"plain"), "x-other"),
        Err(HeaderError::Missing)
    );
    assert_eq!(text(&headers(b"\xff"), "x-test"), Err(HeaderError::Invalid));
}

#[test]
fn fields_are_decoded_and_must_all_be_there() {
    let decoded = fields(&headers(b"name=a%20b&id=7&more=1"), "x-test");
    assert_eq!(
        decoded,
        Ok(Fields {
            name: "a b".into(),
            id: 7,
        })
    );
    for (value, name, error) in [
        (&b"name=a"[..], "x-test", HeaderError::Invalid),
        (b"name=a&id=x", "x-test", HeaderError::Invalid),
        (b"name=a&id=7", "x-other", HeaderError::Missing),
    ] {
        assert_eq!(fields::<Fields>(&headers(value), name), Err(error));
    }
}
