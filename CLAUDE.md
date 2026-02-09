# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Test Commands

- **Build**: `cargo build`
- **Build with serde**: `cargo build --features serde`
- **Test**: `cargo test`
- **Test with serde**: `cargo test --features serde`
- **Run a single test**: `cargo test <test_name>` (e.g., `cargo test test_parse_simple_eq`)

## Architecture

This is a Rust library (`odata-params`) that parses OData v4 `$filter` expressions into an AST (`Expr` enum) and can serialize them back to query strings.

### Core Types (src/filters/mod.rs)

- `Expr` — AST enum: `Or`, `And`, `Not`, `Compare`, `In`, `Function`, `Identifier`, `Value`
- `Value` — Literal types: `Null`, `Bool`, `Number(BigDecimal)`, `Uuid`, `DateTime`, `Date`, `Time`, `String`
- `Type` — Type-level enum for validation (has custom `PartialEq` where `Null` equals any type)
- `CompareOperator` — `Equal`, `NotEqual`, `GreaterThan`, `GreaterOrEqual`, `LessThan`, `LessOrEqual`
- `IdentifiersTypeMap` / `FunctionsTypeMap` — Maps used by the validation system

### Modules under src/filters/

- **parse.rs** — PEG grammar (using `peg` crate) that parses OData filter strings into `Expr`. Entry point: `parse_str()`
- **to_query_string.rs** — Serializes `Expr` back to OData filter string. Entry point: `to_query_string()` / `write_query_string()`
- **validate.rs** — Type validation via `Expr::validate()` and `Expr::are_types_valid()`, checks identifiers and function signatures against user-provided type maps

### Feature Flags

- `serde` — Enables `Serialize`/`Deserialize` derives on `Expr`, `Value`, `CompareOperator` and enables serde on dependency types

### Not Yet Implemented

- Lambda functions (`any`, `all`)
- Parameter aliases (`@something`)
- The `has` operator
