use super::*;

#[test]
fn environment_values_are_validated() {
    assert!(Env::from_values(Some("wyndis_api=invalid"), None, None).is_err());
    let env = Env::from_values(None, None, None).unwrap();
    assert_eq!(env.log_filter.to_string(), "wyndis_api=info");
    let env = Env::from_values(Some("debug"), None, None).unwrap();
    assert_eq!(env.log_filter.to_string(), "debug");
}

#[test]
fn a_blank_ai_route_key_is_no_key() {
    for (value, expected) in [(None, None), (Some(""), None), (Some("key"), Some("key"))] {
        let env = Env::from_values(None, value.map(str::to_owned), None).unwrap();
        assert_eq!(env.ai_route_key.as_deref(), expected);
    }
}

#[test]
fn a_blank_webhook_address_is_none_and_a_wrong_one_is_refused_without_being_shown() {
    let url = |value: &str| Env::from_values(None, None, Some(value.to_owned()));
    assert_eq!(url("").unwrap().discord_webhook_url, None);
    let address = "https://discord.com/api/webhooks/1/token";
    let loaded = url(address).unwrap().discord_webhook_url.unwrap();
    assert_eq!(loaded.as_str(), address);
    let error = format!("{:#}", url("discord.com/token").err().unwrap());
    assert!(error.starts_with("invalid DISCORD_WEBHOOK_URL"), "{error}");
    assert!(!error.contains("token"), "{error}");
}
