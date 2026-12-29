# Changelog

All notable changes to `fel-core` will be documented in this file.

This project follows semantic commit messages. The Rust crate is pre-1.0, while
the FEL language semantics are tracked through the ratified specification and
conformance corpus.

## [Unreleased]

### Changed

- `matches()` now uses linear-time `regex-lite` across both native and `wasm32` targets instead of `regex` on native and a JavaScript `RegExp` bridge on `wasm32`, restoring cross-target ReDoS safety and identical ASCII `\d`/`\w` semantics.
- Gated the `wasm32` `Intl.PluralRules` host bridge behind the opt-in `wasm-js-plural` feature (default `cldr-plural`) so plain `wasm32` consumers instantiate with zero JavaScript host imports.

### Fixed

- Upgraded `serde` (`1.0.230`) and `serde_json` (`1.0.157`, `RUSTSEC-2026-0659`) and replaced `exact_json::from_str` with a single-pass RFC 8259 scanner so objects containing `$serde_json::private::RawValue` keys continue parsing cleanly under `serde_json >= 1.0.156`.
- `conformance/cel/check-wasm.sh` now resolves rustup's bundled `llvm-ar` automatically when `llvm-ar` is not on `PATH`.

## [0.4.0] - 2026-11-28

### Added

- The optional `cel-bridge` feature provides the `fel_core::cel` source
  conversion API and the `fel-convert` command. It supports round-trip editing
  between CEL and FEL and native rewrites for compatible expressions.
- `subject(key)` reads a declared subject key. Hosts supply the value through
  `Environment::subject_key`.
- `parser::parse_with_sites` parses an expression and returns a `SourceSite` with
  the UTF-8 byte range and `SiteKind` of each reference-bearing part: `$` field
  paths, context names, string arguments and tails, a function's literal first
  argument, and row-lookup keys and tails. Sites come in source order and never
  overlap. A `$name` bound by an enclosing `let` is a local and yields no site.
  Tools that edit authored text, such as renames, splice these ranges instead of
  parsing FEL again.
- `SiteKind::UnboundName` locates a bare name that no enclosing `let` binds, such
  as `amount` in `amount > 0`. The grammar has no bare field reference, so linters
  report it and suggest `$amount`; evaluation is unchanged.
- `builtin_arity_mismatches(expr)` returns the arity diagnostic for every
  built-in call in an expression that the evaluator would refuse, without
  evaluating it. Hosts use it to report Core §3.10.1 arity mismatches as
  Definition errors before evaluation.

### Fixed

- The built-in catalog and specification now describe `count` as counting
  non-null elements, including zero, false and empty strings. An empty list
  gives zero and a null list gives null.
- The crate declares Rust 1.88 as its minimum toolchain, matching the parser's
  use of stabilized let chains.
- Reference sites cover grouped field access such as `($a).b`. Grouped keyed
  lookups retain their selector and expose the path inside the group separately
  from the editable postfix.
- Aggregates (`sum`, `avg`, `sumWhere`, `avgWhere`, `moneySum`,
  `moneySumWhere`) and `moneyAdd` no longer panic when a total leaves the
  decimal range. Every decimal overflow, from these and from `+`, `-`, `*`,
  `/`, `%` and `power`, now yields `null` with the diagnostic code
  `FEL_ARITHMETIC_OVERFLOW`.
- `dateAdd` no longer panics, wraps, or silently adds zero when the result
  leaves the `Date` year range or the count does not fit an integer; it
  yields `null` with `FEL_ARITHMETIC_OVERFLOW`.
- `ParseError::span`, `Diagnostic::span` and lexer `Span` are documented as
  Unicode scalar (char) indices, which the lexer has always produced. They were
  documented as byte offsets.

### Changed (BREAKING)

- `Dependencies::instance_reads` replaces `instance_refs`. It maps each
  statically named instance to typed `ReadPath` values. A path consists of
  `ReadPathSegment::Key`, `Index`, or `Wildcard` segments. An empty path
  covers the whole instance, including reads with a computed path. Use
  `has_dynamic_instance` to detect lookups with a computed instance name.
  The JavaScript and Python JSON exports use `instanceReads` and
  `instance_reads`, respectively.
- Dependency analysis preserves statically known row origins through keyed
  lookups, predicates, postfix access and computed collections. Use
  `self_reads` for paths relative to the current field and `current_reads`
  for paths relative to the enclosing repeat row. Use `function_calls` or
  `visit_function_calls` to inspect call names and argument counts.

- `types::date_add_days` returns `Option<Date>`: `None` when the result's year
  does not fit a `Date`.
- FEL accepts `rows[key = value]` to select a unique row. Update exhaustive
  Rust matches for `Expr::RowLookup { source, key_path, key }`. For a field
  source, `Dependencies::fields` and the JSON `fields` key include wildcard
  paths for the row key and any fields read after the selector.
  `has_wildcard` (`hasWildcard` in JavaScript JSON and `has_wildcard` in Python
  JSON) also reflects those paths. Multiple matches yield `null` with the
  diagnostic code `FEL_AMBIGUOUS_ROW_LOOKUP` in the diagnostic `code` key.

- Removed the `prepare_host` module and its crate-root exports
  `PrepareHostInput`, `PrepareHostOptions`, `RepeatAliases`,
  `host_options_from_json`, `prepare`, `prepare_for_host`, and
  `prepare_with_aliases`. Pass authored expressions to the evaluator and
  resolve field paths in the host environment.
- `FormspecEnvironment` and `MapEnvironment` resolve repeat subscripts
  against arrays. The evaluator removed the flat-key fallback for indexed
  fields and removed `project_repeat_field` and its flat-key projection.
  Supply repeat data as arrays of row objects.
- `Environment` adds the optional `resolve_context_path` and
  `resolve_repeat_path` hooks for typed context and navigation paths. Return
  `None` to use the default resolution.
- `FormspecEnvironment` gains the public `subject_keys` field for `subject(key)`.
  Downstream struct literals must initialize the field or use `..Default::default()`.
- `Environment::resolve_field` takes the root (`Option<&str>`) and the full typed
  path (`&[PathSegment]`) and returns `Result<Value, FieldError>`. Hosts return
  null for absent values and use the new `FieldError` for invalid access.
  `resolve_value_segments` takes a borrowed `&Value` and applies the path with
  1-based indices. The optional `Environment::precomputed` method can supply
  a function call's value before FEL evaluates its arguments.
- A type error within a host-resolved field projection returns null for the entire reference
  and reports one diagnostic. For numeric `items`, `$items[*].x` previously
  returned `[null, null, null]` with three diagnostics. It now returns null
  with one diagnostic, and `count($items[*].x)` changes from 0 to null.

## [0.3.0] - 2026-09-16

### Changed (BREAKING)
- **Extension functions resolve through a host port.** `EvaluatorOptions::extensions`
  is now `Option<&dyn ExtensionFunctions>` instead of `Option<&ExtensionRegistry>`.
  `ExtensionRegistry` implements the trait, so `Some(&registry)` still compiles;
  a variable or parameter typed `Option<&ExtensionRegistry>` must become
  `Option<&dyn ExtensionFunctions>`. Hosts whose functions are not `Send + Sync`
  closures (JavaScript over WASM, Python callables) implement the trait directly.
  `ExtensionCallOutcome` gains `Failed { name, message }`.

### Added
- **`RepeatAliases` and `prepare_with_aliases`.** `prepare_for_host` inferred repeat
  row aliases (`rows.score` from `rows[0].score`) from every field path on each
  call, O(paths) per expression. A host that evaluates many expressions against one
  field set now builds `RepeatAliases::from_field_paths` once and passes it to
  `prepare_with_aliases`; `prepare_for_host` is unchanged and delegates.
- **`resolve_value_path`.** The nested-value walk `FormspecEnvironment` uses for
  `@current.tail`, `@instance('x').tail`, and `@variable.tail` (projecting over
  arrays) is public, so host environments resolve tails the same way.
- **`ExtensionFunctions`, `call_extension`, `check_extension_name`.** The trait is
  lookup (`arity`) plus fallible `invoke`; `call_extension` keeps the Core §3.12
  contract in the evaluator (arity bounds, null propagation without invoking the
  host, a failed call yielding `null` plus an error diagnostic from
  `Diagnostic::extension_failed`). `check_extension_name` is the reserved-word and
  built-in collision rule `ExtensionRegistry::register` uses, for hosts that
  register elsewhere.

### Fixed
- **dateTime strings without seconds parse.** `parse_datetime_literal` (and so
  `date()`, the `{"$type":"date"}` JSON envelope, and date operand coercion)
  accepts ISO 8601 `YYYY-MM-DDTHH:MM`, as HTML `datetime-local` inputs emit,
  with seconds defaulting to zero. `DateTimeLiteral` tokens still require
  seconds (grammar §3.6).

## [0.2.0] - 2026-05-25

### Changed (BREAKING)
- **Temporal builtins refuse without a timezone context ([ADR 0069 D-6](../thoughts/adr/0069-stack-time-semantics.md), `tk:fs-wbo9`).**
  `Environment::current_date()` and `Environment::current_datetime()` now return
  `Result<Date, MissingTimezoneContextError>` instead of `Option<Date>`. The
  silent-UTC / server-timezone fallback path is gone — hosts MUST supply a
  timezone-equivalent clock or `today()`/`now()` evaluate to `Value::Null` and
  surface a structured `DiagnosticKind::MissingTimezoneContext`. Downstream
  consumers (`formspec-engine`, `formspec-py`, `wos-runtime` guard evaluator)
  need migration: any `Environment` impl overriding these methods must change
  the return type from `Option<_>` to `Result<_, _>`. Test fixtures that
  exercised the no-clock path must either declare a clock or assert the new
  error path (mechanical migration; the trait default returns the error so
  no-op impls work automatically).

### Added
- **Host Context Bindings**: Added FEL grammar §6.3 for closed host-supplied `@name` catalogs, plus `ContextBindingCatalog`, `ContextBinding`, `EmptyCatalog`, and `evaluate_with_catalog`.
- **OSS Readiness**: Finalized public project governance files (LICENSE, SECURITY.md, CONTRIBUTING.md, CODE_OF_CONDUCT.md).
- **Documentation Tooling**: Integrated `cargo-doc-md` to produce the single-file `docs/rustdoc-md/API.md` mirror.
- **`DiagnosticKind::MissingTimezoneContext { fn_name, reason }`** — closed-set append-only variant carrying the builtin name and a `MissingTimezoneContextReason` (`NotConfigured` / `MultiCalendarConflict { calendars }`). New re-exports: `MissingTimezoneContextError`, `MissingTimezoneContextReason`. Wire shape pinned via JSON-styled proptests; reason encodes as a stable string tag so camel/snake parity holds at value level. See [ADR 0069](../thoughts/adr/0069-stack-time-semantics.md).
- **`make fuzz-run`** Makefile target for active fuzzing discovery loop (defaults to `fel_pipeline`, 5-minute time-box; overridable via `TARGET=…` / `DURATION=…`). Plus `fuzz-run-{pipeline,structured,budget,all}` convenience aliases.

### Fixed
- **Panic on non-ASCII input to `parse_datetime_literal`** (libFuzzer): `&s[..19]` byte-slice could land inside a multi-byte UTF-8 codepoint, panicking with "end byte index 19 is not a char boundary". Datetime literals are pure ASCII per spec; added an `is_ascii()` upfront guard. Pinned via `parse_datetime_literal_rejects_non_ascii_without_panic`.
- **Overflow panic in `timeDiff` on out-of-range clock components** (libFuzzer): `parse_time_str` accepted any `i64` for hours/minutes/seconds, so `timeDiff('18888888888888883:00:0', '14:33:0')` then panicked on `h * 3600` i64 overflow. Added clock-time range validation (0–23 / 0–59 / 0–59) in `parse_time_str`; out-of-range components now route to the existing "invalid time strings" diagnostic. Pinned via `time_diff_rejects_out_of_range_components_without_panic`.
- **Budget-exceeded evaluation must null partial values** (libFuzzer): the evaluator emitted a `budget exceeded` diagnostic but could surface a non-null partial subexpression value, attracting hosts into trusting incomplete results. `evaluate_configured` now nulls the final `Value` whenever the evaluator's budget was breached during the run. Pinned via `budget_exceeded_nulls_partial_results`.

## [0.1.0] - 2026-05-17

### Added
- **Locale Ratification**: Ratified `formatNumber()` and `formatDate()` as full FEL 1.0 features with deterministic cross-runtime behavior.
- **Internal Ratification Pass**: Established `scripts/check-ratification.py` and `make ratify` gates to ensure specification, conformance, and implementation stay in lock-step.
- **Implementation Report**: Created `conformance/IMPLEMENTATION-REPORT.md` to track conformance class coverage across Rust, Python, and WASM runtimes.
- **JSON Specification**: Formally specified public/result JSON versus typed wire JSON behavior in `docs/SPEC.md`.

### Changed
- **Precision Tightening**: `fel_to_json` and `fel_to_wire_json` now emit decimal strings for unsafe integers and imprecise fractional values to ensure exact machine interchange.
- **WASM Parity**: Updated WASM differential helper to compare raw JSON, avoiding Node-side precision loss during testing.

## [0.0.3] - 2026-05-08

### Added
- **Multi-lens Review Follow-ups**: Addressed R21–R41 findings from deep-dive architectural review.
- **Evaluator Options**: Introduced `EvaluatorOptions` parameter-object to collapse multiple `evaluate*` entry points into a clean, extensible API.
- **TS/WASM Oracle**: Added a Node-based differential oracle to complement the Python oracle, ensuring parity with the TypeScript engine.
- **Normative SPEC**: Created `docs/SPEC.md` as the authoritative source for FEL evaluation rules and budget contracts.

### Changed
- **Allocation Safety**: Introduced `Evaluator::make_{string,array,object}()` helpers; migrated all heap-producing evaluation sites to prevent budget bypasses.
- **Budget API**: Renamed `EvalBudget::tiny()` to `min_viable()` and added fluent constructors for batch and interactive use cases.

### Fixed
- **Budget Redundancy**: Eliminated duplicate "budget exceeded" diagnostics on recursive evaluation frames (R21).
- **Concat Tracking**: Fixed bypass where string concatenation (`&`) and extension results skipped the allocation budget (R22, R32).
- **Visibility**: Moved internal calendar primitives (`civil_from_days`, etc.) to `pub(crate)` to hide implementation details (R36).

## [0.0.2] - 2026-05-07

### Added
- **Chaos & Pressure Initiative**: Implementation of C1–C10 test hardening strategies.
- **Resource Budgets**: Implemented `EvalBudget` (step count, allocation ceiling, wall-clock deadline).
- **Property Testing**: Introduced generative AST strategies (`arb_expr`, `arb_value`) and validated fixpoint properties.
- **Fuzzing**: Added `cargo-fuzz` targets for pipeline and structured mutation testing; integrated crash replays into CI.
- **Snapshot Tests**: Integrated `insta` for pinning exact parser and evaluator error prose (C10).

### Fixed
- **Stack Safety**: Enforced evaluator recursion depth limit (128 frames) alongside the existing parser limit (C4).
- **Arithmetic Integrity**: Validated all `Decimal` operations against panic-inducing overflow and division by zero.

## [0.0.1] - 2026-05-06

### Added
- **Structured Diagnostics**: Added `DiagnosticKind` enum for machine-readable errors (e.g., `UndefinedFunction`, `TypeMismatch`).
- **Shared Test Harness**: Consolidated duplicated integration-test logic into `tests/common/mod.rs`.
- **Stress Coverage**: Added `tests/stress_tests.rs` for large-array and deep-lookup regressions.

### Changed
- **Modernized Objects**: Switched `Value::Object` from linear `Vec` to `IndexMap` for O(1) lookup with insertion-order preservation.
- **Currency Type**: Refactored `Money.currency` to use a stack-allocated `CurrencyCode` ([u8; 3]) instead of heap `String`.
- **Visibility Sweep**: Tightened 17 modules to `pub(crate)` and narrowed crate-root re-exports to the stable public surface.

### Fixed
- **Negative Lexing**: Fixed bug where unspaced subtraction like `1-2` was incorrectly lexed as a single negative number (Item 1).
- **Extension Fallback**: Wired the `ExtensionRegistry` into the evaluator; corrected dispatcher to fall through for unknown names (Item 2).
- **Currency Safety**: Prevented `sum()` from silently stripping currency from `Money` values (Item 3).
- **Truthy Alignment**: Aligned `boolean(number)` conversion with `is_truthy()` semantics (Item 4).
- **Null Propagation**: Fixed `length(null)`, `empty(null)`, and `present(null)` to correctly propagate null instead of returning default values (Item 5).
- **JSON Precision**: Fixed precision loss in JSON serialization for non-integer Decimals by using strings (Item 9).
- **Regex Boundaries**: Fixed `prepare_host` regex to skip quoted spans when rewriting qualified group refs (Item 12).
- **Parser Normalization**: Refactored `PostfixAccess` to use a flat `FieldRef` representation in the parser (Item 28).

## [0.0.0] - 2026-05-04

- **Repository Extraction**: Extracted `fel-core` from the Formspec monorepo into a standalone repository.
- **Initial Core**: Reference implementation of the lexer, parser, evaluator, and dependency analysis.
- **License**: Adopted Apache-2.0.
