use super::*;

fn parse(value: &str) -> Result<TwitchUser, Error> {
    parse_user(&HeaderMap::from_iter([(
        "nightbot-user".parse().unwrap(),
        value.parse().unwrap(),
    )]))
}

#[test]
fn user_is_a_twitch_account_with_its_display_name() {
    let user = "name=viewer_one&displayName=%E8%A6%B3%E5%AE%A2&provider=twitch&providerId=1001&userLevel=everyone";
    assert_eq!(
        parse(user).unwrap(),
        TwitchUser {
            id: "1001".into(),
            name: "viewer_one".into(),
            display_name: "観客".into(),
        }
    );
}

#[test]
fn missing_and_invalid_users_are_told_apart() {
    let missing = parse_user(&HeaderMap::new()).unwrap_err();
    assert_eq!(missing.message, "Missing Nightbot user header");
    for value in [
        "name=viewer&displayName=Viewer&provider=youtube&providerId=1001",
        "name=viewer&displayName=Viewer&provider=twitch",
        "name=viewer&provider=twitch&providerId=1001",
        "displayName=Viewer&provider=twitch&providerId=1001",
        "invalid",
    ] {
        let invalid = parse(value).unwrap_err();
        assert_eq!(invalid.message, "Invalid Nightbot user header");
    }
}
