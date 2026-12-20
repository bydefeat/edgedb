//! End-to-end: query text -> parser -> typed IR -> native execution.

use edgedb_common::{Cardinality, ErrorKind, ScalarType, Value};
use edgedb_engine::run;

fn one(src: &str) -> edgedb_engine::QueryResult {
    let mut results = run(src).unwrap_or_else(|e| panic!("{}", e.render(src)));
    assert_eq!(results.len(), 1);
    results.remove(0)
}

fn shown(src: &str) -> String {
    one(src).to_string()
}

/// EdgeQL sets are unordered: compare as sorted multisets.
fn sorted(src: &str) -> Vec<String> {
    let mut v: Vec<_> = one(src).values.iter().map(Value::to_string).collect();
    v.sort();
    v
}

#[test]
fn scalar_select_returns_typed_result() {
    let r = one("select 1 + 2;");
    assert_eq!(r.values, vec![Value::Int64(3)]);
    assert_eq!(r.ty, ScalarType::Int64);
    assert_eq!(r.card, Cardinality::One);
}

#[test]
fn arithmetic_follows_gel_std_semantics() {
    assert_eq!(shown("select 1 / 2"), "{0.5}");
    assert_eq!(shown("select 6 / 3"), "{2.0}");
    assert_eq!(shown("select 7 // 2"), "{3}");
    assert_eq!(shown("select -7 // 2"), "{-4}");
    assert_eq!(shown("select 7 // -2"), "{-4}");
    assert_eq!(shown("select -7 % 3"), "{2}");
    assert_eq!(shown("select 7 % -3"), "{-2}");
    assert_eq!(shown("select 2 * 3 - 4 * -1"), "{10}");
    assert_eq!(shown("select 1 + 0.5"), "{1.5}");
    assert_eq!(shown("select -7.5 // 2"), "{-4.0}");
}

#[test]
fn strings_booleans_and_comparison() {
    assert_eq!(shown("select 'ab' ++ \"cd\""), "{'abcd'}");
    assert_eq!(shown("select 'it\\'s'"), "{'it\\'s'}");
    assert_eq!(shown("select 1 < 2 and not (2 = 2.0) or false"), "{false}");
    assert_eq!(shown("select 1 = 1.0"), "{true}");
    assert_eq!(shown("select false < true"), "{true}");
}

#[test]
fn sets_are_multisets_with_cartesian_element_wise_ops() {
    assert_eq!(sorted("select {1, 1, 2}"), ["1", "1", "2"]);
    assert_eq!(sorted("select {1, 2} + {10, 20}"), ["11", "12", "21", "22"]);
    let r = one("select {1, 2} * 3");
    assert_eq!(r.card, Cardinality::AtLeastOne);
}

#[test]
fn typed_empty_set_propagates_through_element_wise_ops() {
    let r = one("select 1 + <int64>{}");
    assert!(r.values.is_empty());
    assert_eq!((r.ty, r.card), (ScalarType::Int64, Cardinality::Empty));
    assert_eq!(shown("select {1, <int64>{}}"), "{1}");
}

#[test]
fn multiple_statements() {
    let out: Vec<_> = run("select 1; select 'x';")
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(out, ["{1}", "{'x'}"]);
}

#[test]
fn errors_are_structured_not_panics() {
    for (src, kind) in [
        ("select 1 +;", ErrorKind::Syntax),
        ("select 1 + 'a';", ErrorKind::Type),
        ("select User;", ErrorKind::InvalidReference),
        ("select 1 / 0;", ErrorKind::DivisionByZero),
        ("select 1 % 0;", ErrorKind::DivisionByZero),
        ("select 1.0 / 0.0;", ErrorKind::DivisionByZero),
        (
            "select 9223372036854775807 + 1;",
            ErrorKind::NumericOutOfRange,
        ),
        (
            "select (-9223372036854775807 - 1) // -1;",
            ErrorKind::NumericOutOfRange,
        ),
        ("select 1e308 * 10;", ErrorKind::NumericOutOfRange),
        (
            "select {1,2,3,4,5,6,7,8,9,10} * {1,2,3,4,5,6,7,8,9,10} * {1,2,3,4,5,6,7,8,9,10} * {1,2,3,4,5,6,7,8,9,10} * {1,2,3,4,5,6,7,8,9,10} * {1,2,3,4,5,6,7,8,9,10} * {1,2,3,4,5,6,7,8,9,10};",
            ErrorKind::ResourceLimit,
        ),
    ] {
        let e = run(src).unwrap_err();
        assert_eq!(e.kind, kind, "{src}: {e}");
    }
}

#[test]
fn runtime_error_is_reported_before_later_statements_run() {
    assert_eq!(
        run("select 1; select 1 / 0; select 2;").unwrap_err().kind,
        ErrorKind::DivisionByZero
    );
}
