//! Exact JSON transport preserves numeric tokens and distinguishes ordinary objects.
use fel_core::exact_json::{self, Value};

#[test]
fn numeric_tokens_round_trip_without_float_conversion() {
    for token in [
        "0.3333333333333333333333333333",
        "-0.1234567890123456789012345678",
        "1152921504606846976",
        "1e-28",
        "7.9228162514264337593543950335e28",
    ] {
        let value = exact_json::from_str(token).unwrap();
        assert!(value.is_number());
        assert_eq!(value.to_string(), token);
        let fel = exact_json::to_fel(&value).unwrap();
        assert_eq!(exact_json::from_fel(&fel).as_decimal(), value.as_decimal());
    }
}

#[test]
fn strings_and_marker_objects_remain_their_original_json_kinds() {
    for text in [
        r#""0.3333333333333333333333333333""#,
        r#"{"$type":"number","value":"1.2"}"#,
        r#"{"rawJSON":"1.2"}"#,
        r#"{"$serde_json::private::Number":"1.2"}"#,
        r#"{"$serde_json::private::RawValue":"1.2"}"#,
    ] {
        let value = exact_json::from_str(text).unwrap();
        assert!(!value.is_number());
        assert_eq!(value.to_string(), text);
        assert!(!matches!(
            exact_json::to_fel(&value).unwrap(),
            fel_core::Value::Number(_)
        ));
    }
}

#[test]
fn unsupported_decimal_arithmetic_is_explicit_and_never_rounded() {
    for token in [
        "1e100",
        "1e-100",
        "0.123456789012345678901234567891",
        "1.123456789012345678901234567891e0",
    ] {
        let value = exact_json::from_str(token).unwrap();
        assert_eq!(value.to_string(), token);
        assert!(
            exact_json::check_decimal_range(&value)
                .unwrap_err()
                .contains("precision or range")
        );
        assert!(exact_json::to_fel(&value).is_err());
    }
    for invalid in ["NaN", "Infinity", "01", "1.", "+1", "[", "true false"] {
        assert!(exact_json::from_str(invalid).is_err());
    }
}

#[test]
fn exact_values_serialize_inside_typed_serde_structs() {
    #[derive(serde::Serialize)]
    struct Response {
        data: Value,
    }
    let response = Response {
        data: exact_json::from_str(r#"{"ratio":0.3333333333333333333333333333}"#).unwrap(),
    };
    assert_eq!(
        serde_json::to_string(&response).unwrap(),
        r#"{"data":{"ratio":0.3333333333333333333333333333}}"#
    );
}

#[test]
fn exponent_notation_is_admitted_by_its_exact_value() {
    for (token, canonical) in [
        ("100000000000000000000000000000e-1", "1e28"),
        ("0.00000000000000000000000000001e1", "1e-28"),
        ("10e-29", "1e-28"),
        ("1.2300e2", "123"),
        ("-0e9999999999999999999999999", "0"),
        ("1e000000000000000000000000001", "10"),
    ] {
        let value = exact_json::from_str(token).unwrap();
        let expected = exact_json::from_str(canonical)
            .unwrap()
            .as_decimal()
            .unwrap();
        assert_eq!(value.as_decimal(), Some(expected), "{token}");
    }
    assert!(
        exact_json::from_str("79228162514264337593543950336")
            .unwrap()
            .as_decimal()
            .is_none()
    );
}

#[test]
fn nesting_depth_matches_serde_json_limit_for_empty_and_leaf_containers() {
    for depth in [126usize, 127, 128, 129] {
        let arr_empty = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        let arr_leaf = format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
        let obj_empty = format!(
            "{}{{}}{}",
            r#"{"a":"#.repeat(depth - 1),
            "}".repeat(depth - 1)
        );
        let obj_leaf = format!("{}1{}", r#"{"a":"#.repeat(depth), "}".repeat(depth));

        for (label, json) in [
            ("arr_empty", arr_empty),
            ("arr_leaf", arr_leaf),
            ("obj_empty", obj_empty),
            ("obj_leaf", obj_leaf),
        ] {
            let serde_ok = serde_json::from_str::<serde_json::Value>(&json).is_ok();
            let exact_ok = exact_json::from_str(&json).is_ok();
            assert_eq!(
                exact_ok, serde_ok,
                "depth parity mismatch for {label} at depth={depth}"
            );
            assert_eq!(
                exact_ok,
                depth < 128,
                "expected depth<128 acceptance for {label} at depth={depth}"
            );
        }
    }
}

#[test]
fn from_value_preserves_exact_numbers_and_raw_value_marker_keys_inside_structs() {
    #[derive(Debug, PartialEq, serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    enum AnswerState {
        Answered,
        Tagged(Value),
    }

    #[derive(Debug, PartialEq, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Entry {
        value: Value,
        optional: Option<Value>,
        state: AnswerState,
        score: Option<f64>,
        raw_serde: serde_json::Value,
    }

    let payload = exact_json::from_str(
        r#"{
            "value": {"$serde_json::private::RawValue": "1.2", "ratio": 0.3333333333333333333333333333},
            "optional": {"$serde_json::private::RawValue": "not-json-plain"},
            "state": "answered",
            "score": 0.5,
            "raw_serde": {"plain": "ok", "count": 2}
        }"#,
    )
    .unwrap();

    let decoded: Entry = exact_json::from_value(payload).unwrap();
    assert_eq!(
        decoded.value.get("$serde_json::private::RawValue"),
        Some(&Value::String("1.2".to_string()))
    );
    assert_eq!(
        decoded.value.get("ratio").unwrap().to_string(),
        "0.3333333333333333333333333333"
    );
    assert_eq!(
        decoded
            .optional
            .as_ref()
            .and_then(|v| v.get("$serde_json::private::RawValue")),
        Some(&Value::String("not-json-plain".to_string()))
    );
    assert_eq!(decoded.state, AnswerState::Answered);
    assert_eq!(decoded.score, Some(0.5));
    assert_eq!(decoded.raw_serde["plain"], "ok");
    assert_eq!(decoded.raw_serde["count"], 2);

    let tagged_payload =
        exact_json::from_str(r#"{"tagged": {"$serde_json::private::RawValue": "enum"}}"#).unwrap();
    let tagged: AnswerState = exact_json::from_value(tagged_payload).unwrap();
    assert_eq!(
        tagged,
        AnswerState::Tagged(
            exact_json::from_str(r#"{"$serde_json::private::RawValue":"enum"}"#).unwrap()
        )
    );
}

#[test]
fn rfc8259_edge_cases_match_serde_json() {
    for valid in [
        r#""\uD83D\uDE00""#,
        r#""quote\"backslash\\slash\/ctrl\b\f\n\r\t""#,
        r#"{"a":1,"a":2}"#,
        "-0",
        "0.0",
        "1e0",
        "[]",
        "{}",
    ] {
        let exact = exact_json::from_str(valid).unwrap_or_else(|e| panic!("valid {valid}: {e}"));
        let serde_val: serde_json::Value = serde_json::from_str(valid).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&exact.to_string()).unwrap(),
            serde_val,
            "value mismatch for {valid}"
        );
    }

    for invalid in [
        r#""\uD800""#,
        r#""\uDC00""#,
        "\"raw\nnewline\"",
        "\"raw\tcontrol\"",
        "[1,]",
        r#"{"a":1,}"#,
        "\u{FEFF}{}",
        "1e",
        "1e+",
        "00",
        "-01",
        "\"unterminated\\",
        "{} {}",
    ] {
        assert!(
            exact_json::from_str(invalid).is_err(),
            "expected error for invalid JSON {invalid:?}"
        );
        assert!(
            serde_json::from_str::<serde_json::Value>(invalid).is_err(),
            "serde_json sanity check for {invalid:?}"
        );
    }
}
