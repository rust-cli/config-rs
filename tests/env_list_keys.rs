use config::{Config, Environment};
use serde::Deserialize;

#[test]
fn test_explicit_list_keys_precede_scalar_parsing() {
    #[derive(Deserialize)]
    struct Values {
        items: Vec<String>,
        bool_value: bool,
        int_value: i64,
        float_value: f64,
        text_value: String,
    }

    for (value, expected) in [
        ("42", vec!["42"]),
        ("0042", vec!["0042"]),
        ("TRUE", vec!["TRUE"]),
        ("3.5", vec!["3.5"]),
        ("3.5,0042,TRUE", vec!["3.5", "0042", "TRUE"]),
        ("", vec![""]),
    ] {
        let environment = Environment::with_prefix("LIST")
            .list_separator(",")
            .with_list_parse_key("items")
            .source(Some(
                [
                    ("LIST_ITEMS".into(), value.into()),
                    ("LIST_BOOL_VALUE".into(), "TRUE".into()),
                    ("LIST_INT_VALUE".into(), "42".into()),
                    ("LIST_FLOAT_VALUE".into(), "3.5".into()),
                    ("LIST_TEXT_VALUE".into(), "plain".into()),
                ]
                .into(),
            ))
            .try_parsing(true);
        let config: Values = Config::builder()
            .add_source(environment)
            .build()
            .unwrap()
            .try_deserialize()
            .unwrap();
        assert_eq!(config.items, expected);
        assert!(config.bool_value);
        assert_eq!(config.int_value, 42);
        assert_eq!(config.float_value.to_bits(), 3.5_f64.to_bits());
        assert_eq!(config.text_value, "plain");
    }
}

#[test]
fn test_list_key_without_separator_does_not_change_scalar_parsing() {
    let source = Environment::default()
        .with_list_parse_key("items")
        .source(Some([("ITEMS".into(), "42".into())].into()))
        .try_parsing(true);
    let config = Config::builder().add_source(source).build().unwrap();
    assert_eq!(config.get_int("items").unwrap(), 42);

    let source = Environment::default()
        .list_separator(",")
        .with_list_parse_key("items")
        .source(Some([("ITEMS".into(), "42".into())].into()));
    let config = Config::builder().add_source(source).build().unwrap();
    assert_eq!(config.get_string("items").unwrap(), "42");
}

#[test]
fn test_implicit_lists_only_apply_to_values_that_are_not_scalars() {
    let source = Environment::default()
        .list_separator(",")
        .source(Some([("ITEMS".into(), "42".into())].into()))
        .try_parsing(true);
    let config = Config::builder().add_source(source).build().unwrap();
    assert_eq!(config.get_int("items").unwrap(), 42);
}
