use super::*;

#[test]
fn environment_values_are_validated() {
    assert!(Env::from_values(Some("wyndis_api=invalid"), None).is_err());
    let env = Env::from_values(None, None).unwrap();
    assert_eq!(env.log_filter.to_string(), "wyndis_api=info");
    let env = Env::from_values(Some("debug"), None).unwrap();
    assert_eq!(env.log_filter.to_string(), "debug");
}

#[test]
fn a_blank_ai_route_key_is_no_key() {
    for (value, expected) in [(None, None), (Some(""), None), (Some("key"), Some("key"))] {
        let env = Env::from_values(None, value.map(str::to_owned)).unwrap();
        assert_eq!(env.ai_route_key.as_deref(), expected);
    }
}
