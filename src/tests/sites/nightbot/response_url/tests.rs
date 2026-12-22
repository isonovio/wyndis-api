use super::*;

fn parse(value: &str) -> Result<String, Error> {
    parse_response_url(&HeaderMap::from_iter([(
        "nightbot-response-url".parse().unwrap(),
        value.parse().unwrap(),
    )]))
}

#[test]
fn only_a_nightbot_address_is_a_response_url() {
    let url = "https://api.nightbot.tv/1/channel/send/abc";
    assert_eq!(parse(url).unwrap(), url);
    for other in [
        "https://example.com/1/channel/send/abc",
        "http://api.nightbot.tv/1/channel/send/abc",
        "https://api.nightbot.tv.example.com/1/channel/send/abc",
    ] {
        let invalid = parse(other).unwrap_err();
        assert_eq!(invalid.message, "Invalid Nightbot response URL header");
    }
}
