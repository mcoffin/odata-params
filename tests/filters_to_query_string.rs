use odata_params::bigdecimal::BigDecimal;
use odata_params::chrono::{NaiveDate, NaiveTime, TimeZone, Utc};
use odata_params::filters::{to_query_string, CompareOperator, Expr, Value};

#[test]
fn or_grouping() {
    let expr = Expr::Or(
        Box::new(Expr::Compare(
            Box::new(Expr::Identifier("name".into())),
            CompareOperator::Equal,
            Box::new(Expr::Value(Value::String("John".into()))),
        )),
        Box::new(Expr::Compare(
            Box::new(Expr::Identifier("age".into())),
            CompareOperator::LessThan,
            Box::new(Expr::Value(Value::Number(BigDecimal::from(25)))),
        )),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "name eq 'John' or age lt 25");
}

#[test]
fn and_grouping() {
    let expr = Expr::And(
        Box::new(Expr::Compare(
            Box::new(Expr::Identifier("age".into())),
            CompareOperator::GreaterThan,
            Box::new(Expr::Value(Value::Number(BigDecimal::from(30)))),
        )),
        Box::new(Expr::Compare(
            Box::new(Expr::Identifier("isActive".into())),
            CompareOperator::Equal,
            Box::new(Expr::Value(Value::Bool(true))),
        )),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "age gt 30 and isActive eq true");
}

#[test]
fn not_grouping() {
    let expr = Expr::Not(Box::new(Expr::Compare(
        Box::new(Expr::Identifier("name".into())),
        CompareOperator::Equal,
        Box::new(Expr::Value(Value::String("John".into()))),
    )));

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "not name eq 'John'");
}

#[test]
fn complex_and_or_grouping() {
    let expr = Expr::Or(
        Box::new(Expr::And(
            Box::new(Expr::Compare(
                Box::new(Expr::Identifier("name".into())),
                CompareOperator::Equal,
                Box::new(Expr::Value(Value::String("John".into()))),
            )),
            Box::new(Expr::Compare(
                Box::new(Expr::Identifier("isActive".into())),
                CompareOperator::Equal,
                Box::new(Expr::Value(Value::Bool(true))),
            )),
        )),
        Box::new(Expr::And(
            Box::new(Expr::Compare(
                Box::new(Expr::Identifier("age".into())),
                CompareOperator::GreaterThan,
                Box::new(Expr::Value(Value::Number(BigDecimal::from(30)))),
            )),
            Box::new(Expr::Compare(
                Box::new(Expr::Identifier("age".into())),
                CompareOperator::LessThan,
                Box::new(Expr::Value(Value::Number(BigDecimal::from(50)))),
            )),
        )),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(
        result,
        "(name eq 'John' and isActive eq true) or (age gt 30 and age lt 50)"
    );
}

#[test]
fn simple_comparison() {
    let expr = Expr::Compare(
        Box::new(Expr::Identifier("age".into())),
        CompareOperator::GreaterThan,
        Box::new(Expr::Value(Value::Number(BigDecimal::from(30)))),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "age gt 30");
}

#[test]
fn nested_grouping() {
    let expr = Expr::And(
        Box::new(Expr::Or(
            Box::new(Expr::Function(
                "startswith".into(),
                vec![
                    Expr::Identifier("name".into()),
                    Expr::Value(Value::String("J".into())),
                ],
            )),
            Box::new(Expr::Compare(
                Box::new(Expr::Identifier("age".into())),
                CompareOperator::LessThan,
                Box::new(Expr::Value(Value::Number(BigDecimal::from(25)))),
            )),
        )),
        Box::new(Expr::Compare(
            Box::new(Expr::Identifier("isActive".into())),
            CompareOperator::Equal,
            Box::new(Expr::Value(Value::Bool(true))),
        )),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(
        result,
        "(startswith(name, 'J') or age lt 25) and isActive eq true"
    );
}

#[test]
fn function_call_startswith() {
    let expr = Expr::Function(
        "startswith".into(),
        vec![
            Expr::Identifier("name".into()),
            Expr::Value(Value::String("J".into())),
        ],
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "startswith(name, 'J')");
}

#[test]
fn multiple_functions() {
    let expr = Expr::Compare(
        Box::new(Expr::Function(
            "concat".into(),
            vec![
                Expr::Function(
                    "concat".into(),
                    vec![
                        Expr::Identifier("City".into()),
                        Expr::Value(Value::String(", ".into())),
                    ],
                ),
                Expr::Identifier("Country".into()),
            ],
        )),
        CompareOperator::Equal,
        Box::new(Expr::Value(Value::String("Berlin, Germany".into()))),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(
        result,
        "concat(concat(City, ', '), Country) eq 'Berlin, Germany'"
    );
}

#[test]
fn function_with_and_or() {
    let expr = Expr::And(
        Box::new(Expr::Function(
            "startswith".into(),
            vec![
                Expr::Identifier("name".into()),
                Expr::Value(Value::String("J".into())),
            ],
        )),
        Box::new(Expr::Or(
            Box::new(Expr::Compare(
                Box::new(Expr::Identifier("age".into())),
                CompareOperator::LessThan,
                Box::new(Expr::Value(Value::Number(BigDecimal::from(25)))),
            )),
            Box::new(Expr::Compare(
                Box::new(Expr::Identifier("isActive".into())),
                CompareOperator::Equal,
                Box::new(Expr::Value(Value::Bool(true))),
            )),
        )),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(
        result,
        "startswith(name, 'J') and (age lt 25 or isActive eq true)"
    );
}

#[test]
fn in_operator() {
    let expr = Expr::In(
        Box::new(Expr::Identifier("name".into())),
        vec![
            Expr::Value(Value::String("Milk".into())),
            Expr::Value(Value::String("Cheese".into())),
        ],
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "name in ('Milk', 'Cheese')");
}

#[test]
fn boolean() {
    let expr = Expr::Compare(
        Box::new(Expr::Identifier("isValid".into())),
        CompareOperator::Equal,
        Box::new(Expr::Value(Value::Bool(true))),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "isValid eq true");
}

#[test]
fn number() {
    let expr = Expr::Compare(
        Box::new(Expr::Identifier("age".into())),
        CompareOperator::NotEqual,
        Box::new(Expr::Value(Value::Number(BigDecimal::from(42)))),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "age ne 42");
}

#[test]
fn nested_not() {
    let expr = Expr::Not(Box::new(Expr::Not(Box::new(Expr::Compare(
        Box::new(Expr::Identifier("isActive".into())),
        CompareOperator::Equal,
        Box::new(Expr::Value(Value::Bool(true))),
    )))));

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "not not isActive eq true");
}

#[test]
fn datetime() {
    let datetime = Utc.with_ymd_and_hms(2023, 6, 25, 13, 0, 0).unwrap();
    let expr = Expr::Compare(
        Box::new(Expr::Identifier("created".into())),
        CompareOperator::Equal,
        Box::new(Expr::Value(Value::DateTime(datetime))),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "created eq 2023-06-25T13:00:00.000Z");
}

#[test]
fn date() {
    let date = NaiveDate::from_ymd_opt(2023, 6, 25).expect("valid date");
    let expr = Expr::Compare(
        Box::new(Expr::Identifier("birthdate".into())),
        CompareOperator::Equal,
        Box::new(Expr::Value(Value::Date(date))),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "birthdate eq 2023-06-25");
}

#[test]
fn time() {
    let time = NaiveTime::from_hms_opt(13, 0, 0).expect("valid time");
    let expr = Expr::Compare(
        Box::new(Expr::Identifier("startTime".into())),
        CompareOperator::Equal,
        Box::new(Expr::Value(Value::Time(time))),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "startTime eq 13:00:00");
}

#[test]
fn null_value() {
    let expr = Expr::Compare(
        Box::new(Expr::Identifier("description".into())),
        CompareOperator::Equal,
        Box::new(Expr::Value(Value::Null)),
    );

    let result = to_query_string(&expr).expect("valid filter");
    assert_eq!(result, "description eq null");
}
