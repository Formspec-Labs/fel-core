# fel-core — generated API (Markdown)

> Do not edit by hand; regenerate via npm script / cargo doc-md + this bundler.

Bundled from [cargo-doc-md](https://github.com/Crazytieguy/cargo-doc-md). Nested module paths are preserved in headings. Relative links may not resolve; search by heading.

---

## doc-md index

# Documentation Index

Generated markdown documentation for this project.

## Dependencies (1)

- [`fel-core`](fel_core/index.md)

---

Generated with [cargo-doc-md](https://github.com/Crazytieguy/cargo-doc-md)

---

## Source: fel_core/index.md

# fel_core

FEL parser, evaluator, and dependency analysis with base-10 decimal arithmetic.

Uses `rust_decimal` for base-10 arithmetic per spec S3.4.1 (minimum 18 significant digits).

## Docs

- Human overview: crate `README.md` (architecture, pipeline, module map).
- API reference: `cargo doc --no-deps --open`.
- Markdown API export: `docs/rustdoc-md/API.md` (see crate README).

## Modules

### [`fel_core`](fel_core.md)

*1 macro, 12 modules*

### [`ast`](ast.md)

*4 enums*

### [`context_json`](context_json.md)

*2 functions*

### [`convert`](convert.md)

*6 functions*

### [`dependencies`](dependencies.md)

*1 enum, 2 structs, 3 functions*

### [`dependencies::ReadPath`](dependencies/ReadPath.md)

*2 functions*

### [`environment`](environment.md)

*1 function, 3 structs*

### [`error`](error.md)

*3 structs, 4 enums, 5 functions*

### [`error::MissingTimezoneContextError`](error/MissingTimezoneContextError.md)

*1 function*

### [`evaluator`](evaluator.md)

*1 function*

### [`evaluator::budget`](evaluator/budget.md)

*1 enum, 1 struct*

### [`evaluator::core`](evaluator/core.md)

*1 constant, 1 enum, 2 traits, 4 functions, 7 structs*

### [`evaluator::core::MapEnvironment`](evaluator/core/MapEnvironment.md)

*3 functions*

### [`exact_json`](exact_json.md)

*1 enum, 1 struct, 1 trait, 1 type alias, 7 functions*

### [`extensions::catalog`](extensions/catalog.md)

*5 functions*

### [`extensions::registry`](extensions/registry.md)

*1 struct, 1 trait, 2 enums, 2 functions*

### [`extensions::registry::ExtensionRegistry`](extensions/registry/ExtensionRegistry.md)

*2 functions*

### [`extensions::schema`](extensions/schema.md)

*3 functions*

### [`extensions::types`](extensions/types.md)

*1 type alias, 2 enums, 4 structs*

### [`interpolation`](interpolation.md)

*2 functions*

### [`iso_duration`](iso_duration.md)

*1 enum, 2 functions*

### [`lexer`](lexer.md)

*1 enum, 4 structs, 5 functions*

### [`lexer::Lexer`](lexer/Lexer.md)

*1 function*

### [`parser`](parser.md)

*1 enum, 2 functions, 2 structs*

### [`printer`](printer.md)

*1 function*

### [`trace`](trace.md)

*1 enum, 1 struct*

### [`types`](types.md)

*2 enums, 2 structs, 5 functions*

### [`types::CurrencyCode`](types/CurrencyCode.md)

*1 function*

### [`types::Value`](types/Value.md)

*1 function*

### [`wire_style`](wire_style.md)

*1 enum*

---

## Source: fel_core/fel_core.md

**fel_core**

# Module: fel_core

## Contents

**Modules**

- [`ast`](#ast) - FEL abstract syntax tree node definitions and operators.
- [`convert`](#convert) - Canonical conversion between serde_json::Value and TypeValue.
- [`dependencies`](#dependencies) - Static dependency extraction — field refs, context refs, and MIP dependencies.
- [`environment`](#environment) - FEL evaluation environment with field resolution, repeats, MIP state, and instances.
- [`error`](#error) - FEL error types and diagnostic messages.
- [`evaluator`](#evaluator) - FEL tree-walking evaluator with base-10 decimal arithmetic and null propagation.
- [`exact_json`](#exact_json) - JSON values with exact numeric tokens and no object-shaped numeric markers.
- [`extensions`](#extensions) - FEL extension function registry with null propagation and conflict detection.
- [`lexer`](#lexer) - FEL hand-rolled lexer — tokenization with spans and decimal numbers.
- [`parser`](#parser) - FEL hand-rolled recursive descent parser with operator precedence.
- [`printer`](#printer) - FEL AST to string serializer for expression rewriting and debugging.
- [`types`](#types) - FEL runtime value types with base-10 decimal arithmetic.

**Macros**

- [`native_json`](#native_json) - Build exact JSON from ordinary Rust JSON literals.

---

## Module: ast

FEL abstract syntax tree node definitions and operators.



## Module: convert

Canonical conversion between serde_json::Value and TypeValue.

These are the single source of truth for JSON↔FEL value conversion.
All crates should use these instead of rolling their own.



## Module: dependencies

Static dependency extraction — field refs, context refs, and MIP dependencies.

Walks the AST without evaluation to find field references,
context references, MIP dependencies, and structural flags.

The `walk` helper and related functions recurse the AST to populate [`Dependencies`].



## Module: environment

FEL evaluation environment with field resolution, repeats, MIP state, and instances.

Provides `FormspecEnvironment`, a concrete `Environment` impl backed by
nested data dicts, repeat context, MIP states, named instances, and variables.




## Module: error

FEL error types and diagnostic messages.



## Module: evaluator

FEL tree-walking evaluator with base-10 decimal arithmetic and null propagation.

Non-fatal errors produce a Diagnostic + FelNull (never panic).
Null propagation follows spec §3: most ops propagate, equality does NOT.

The [`Evaluator`] owns `let` scopes and builtins; private `eval` / `fn_*` methods implement the tree walk.



## Module: exact_json

JSON values with exact numeric tokens and no object-shaped numeric markers.

Serde owns JSON syntax and escaping. This type keeps validated numeric text
until decimal arithmetic or serialization, without changing serde_json's
feature behavior for other crates. Use text input to retain original digits;
conversion from an already parsed serde_json value cannot recover lost digits.



## Module: extensions

FEL extension function registry with null propagation and conflict detection.

Extensions cannot shadow reserved words or built-in function names.
All extension functions are null-propagating: if any argument is null, the result is null.

Registration, dispatch, and `BUILTIN_FUNCTIONS` back the catalog / WASM surfaces.

## Design note (spec: core/spec.md §3.12, registry/extension-registry.md §7)

`ExtensionRegistry` is intentionally isolated from the evaluator's built-in
function dispatch. The spec says extensions "MAY supplement but MUST NOT
override" built-ins. This is enforced structurally: the evaluator matches
built-in names first in `eval_function`, and only falls through to the
extension registry for unknown names. The registry itself independently
rejects registration of names that collide with built-ins or reserved words.

This two-layer defense is by design, not accident. The evaluator's match
arms guarantee built-in semantics can never be replaced at runtime, while
the registry's registration-time check gives early feedback to extension
authors. Neither layer alone would be sufficient: without the evaluator
guard, a bug in the registry could allow shadowing; without the registry
guard, extensions would silently be ignored instead of rejected.



## Module: lexer

FEL hand-rolled lexer — tokenization with spans and decimal numbers.

Internal scanning uses a char buffer and cursor; [`Lexer::tokenize`] is the public entry point.



## fel_core::native_json

*Declarative Macro*

Build exact JSON from ordinary Rust JSON literals.

Numeric Rust literals have already been interpreted by Rust. Use `from_str`
for source JSON and `to_value` for values containing exact numeric leaves.

```rust
macro_rules! native_json {
    ($($token:tt)+) => { ... };
}
```



## Module: parser

FEL hand-rolled recursive descent parser with operator precedence.

Chaining multiple `==` / `!=` or multiple comparison operators is a **parse error**; write
explicit conjunction (e.g. `0 <= $x and $x <= 10`).

Private `parse_*` / `current` / `advance` implement the precedence ladder listed below.

`peek().clone()` clones token payloads when inspecting or taking ownership; unavoidable
for heap-backed tokens until the lexer borrows source text directly.



## Module: printer

FEL AST to string serializer for expression rewriting and debugging.

Used by the assembler to rewrite FEL expressions after AST transformations
(e.g., field path prefixing during $ref resolution).

`write_expr` and helpers serialize each [`Expr`] variant; parentheses only when needed.



## Module: types

FEL runtime value types with base-10 decimal arithmetic.

---

## Source: fel_core/ast.md

**fel_core > ast**

# Module: ast

## Contents

**Enums**

- [`BinaryOp`](#binaryop) - Binary and logical operators (precedence enforced in the parser).
- [`Expr`](#expr) - Expression AST for Formspec Expression Language (FEL).
- [`PathSegment`](#pathsegment) - A path segment for field references and postfix access (`$a.b`, `$a[1]`, `$a[*]`).
- [`UnaryOp`](#unaryop) - Unary operators (`not`, unary `-`).

---

## fel_core::ast::BinaryOp

*Enum*

Binary and logical operators (precedence enforced in the parser).

**Variants:**
- `Add` - `+`
- `Sub` - `-`
- `Mul` - `*`
- `Div` - `/`
- `Mod` - `%`
- `Concat` - `&` string concatenation.
- `Eq` - `=` or `==`
- `NotEq` - `!=`
- `Lt` - `<`
- `Gt` - `>`
- `LtEq` - `<=`
- `GtEq` - `>=`
- `And` - `and`
- `Or` - `or`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::ast::Expr

*Enum*

Expression AST for Formspec Expression Language (FEL).

Covers literals, operators, `let`/`if`, function calls, `$` field refs, and `@` context refs.
Shape follows `specs/fel/fel-grammar.llm.md` in the Formspec repo.

**Variants:**
- `Null`
- `Boolean(bool)`
- `Number(rust_decimal::Decimal)`
- `String(String)`
- `DateLiteral(String)`
- `DateTimeLiteral(String)`
- `Array(Vec<Expr>)`
- `Object(Vec<(String, Expr)>)`
- `FieldRef{ name: Option<String>, path: Vec<PathSegment> }` - `$` field reference (optional name for bare `$`).
- `VarRef{ name: String, path: Vec<PathSegment> }` - Bare identifier path (`x`, `x.a`) — no leading `$` in source.
- `ContextRef{ name: String, called: bool, arg: Option<String>, tail: Vec<String> }`
- `UnaryOp{ op: UnaryOp, operand: Box<Expr>, bang: bool }`
- `BinaryOp{ op: BinaryOp, left: Box<Expr>, right: Box<Expr> }`
- `Ternary{ condition: Box<Expr>, then_branch: Box<Expr>, else_branch: Box<Expr> }` - Symbol-form conditional (`cond ? then : else`).
- `IfThenElse{ condition: Box<Expr>, then_branch: Box<Expr>, else_branch: Box<Expr> }` - Keyword-form conditional (`if cond then then_branch else else_branch`).
- `Membership{ value: Box<Expr>, container: Box<Expr>, negated: bool }`
- `NullCoalesce{ left: Box<Expr>, right: Box<Expr> }`
- `LetBinding{ name: String, value: Box<Expr>, body: Box<Expr> }`
- `FunctionCall{ name: String, args: Vec<Expr> }`
- `PostfixAccess{ expr: Box<Expr>, path: Vec<PathSegment> }`
- `RowLookup{ source: Box<Expr>, key_path: Vec<String>, key: Box<Expr> }` - Selects the unique row whose field equals an ambient FEL value.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::ast::PathSegment

*Enum*

A path segment for field references and postfix access (`$a.b`, `$a[1]`, `$a[*]`).

**Variants:**
- `Dot(String)` - Property after a dot (identifier name).
- `Index(usize)` - Numeric index inside `[` `]`.
- `Wildcard` - Repeat wildcard `[*]`.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::ast::UnaryOp

*Enum*

Unary operators (`not`, unary `-`).

**Variants:**
- `Not` - Logical not.
- `Neg` - Arithmetic negation.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`

---

## Source: fel_core/context_json.md

**fel_core > context_json**

# Module: context_json

## Contents

**Functions**

- [`formspec_environment_from_exact_json_map`](#formspec_environment_from_exact_json_map) - Populate a [`FormspecEnvironment`] from a JSON object (e.g. WASM `evalFelWithContext` payload).
- [`formspec_environment_from_json_map`](#formspec_environment_from_json_map) - Convert a previously parsed context; original number digits cannot be recovered here.

---

## fel_core::context_json::formspec_environment_from_exact_json_map

*Function*

Populate a [`FormspecEnvironment`] from a JSON object (e.g. WASM `evalFelWithContext` payload).

Recognized keys: `nowIso` / `now_iso`, `fields`, `variables`, `mipStates` / `mip_states`,
`repeatContext` / `repeat_context`, `instances`, `locale`, `meta`.

```rust
fn formspec_environment_from_exact_json_map(ctx: &crate::exact_json::Map<String, crate::exact_json::Value>) -> crate::FormspecEnvironment
```



## fel_core::context_json::formspec_environment_from_json_map

*Function*

Convert a previously parsed context; original number digits cannot be recovered here.

```rust
fn formspec_environment_from_json_map(ctx: &serde_json::Map<String, serde_json::Value>) -> crate::FormspecEnvironment
```

---

## Source: fel_core/convert.md

**fel_core > convert**

# Module: convert

## Contents

**Functions**

- [`fel_to_json`](#fel_to_json) - Backward-compatible alias for UI-friendly encoding (`fel_to_ui_json`).
- [`fel_to_ui_json`](#fel_to_ui_json) - Convert a `TypeValue` into UI-friendly JSON.
- [`fel_to_wire_json`](#fel_to_wire_json) - Convert a `TypeValue` to a `serde_json::Value`.
- [`field_map_from_json_str`](#field_map_from_json_str) - Parse a JSON object string into a field map (empty or `"{}"` → empty map).
- [`json_object_to_field_map`](#json_object_to_field_map) - JSON object → flat field map for FEL `MapEnvironment` (`{}` / empty → empty map).
- [`json_to_fel`](#json_to_fel) - Convert a `serde_json::Value` to a `TypeValue`.

---

## fel_core::convert::fel_to_json

*Function*

Backward-compatible alias for UI-friendly encoding (`fel_to_ui_json`).

```rust
fn fel_to_json(val: &crate::types::Value) -> serde_json::Value
```



## fel_core::convert::fel_to_ui_json

*Function*

Convert a `TypeValue` into UI-friendly JSON.

Intended for display surfaces and host APIs that do not feed values back into
FEL evaluation. Decimal values are emitted as JSON numbers only when the
serialized JSON number text round-trips exactly to the same Decimal.

```rust
fn fel_to_ui_json(val: &crate::types::Value) -> serde_json::Value
```



## fel_core::convert::fel_to_wire_json

*Function*

Convert a `TypeValue` to a `serde_json::Value`.

Conversion rules:
- `Null` → `Value::Null`
- `Boolean(b)` → `Value::Bool(b)`
- `Number(n)` → `{"$type": "number", "value": <number|string>}`. The `value`
  member is a JSON integer only when whole and within JavaScript's safe integer range;
  otherwise it is a normalized decimal string.
- `String(s)` → `Value::String(s)`
- `Date(d)` → `{"$type": "date", "value": <iso-string>}`
- `Money { amount, currency }` → `{"$type": "money", "amount": <decimal-string>, "currency": <string>}`
- `Array(arr)` → `Value::Array` (recursive)
- `Object(entries)` → `Value::Object` (recursive)

```rust
fn fel_to_wire_json(val: &crate::types::Value) -> serde_json::Value
```



## fel_core::convert::field_map_from_json_str

*Function*

Parse a JSON object string into a field map (empty or `"{}"` → empty map).

```rust
fn field_map_from_json_str(fields_json: &str) -> Result<std::collections::HashMap<String, crate::types::Value>, String>
```



## fel_core::convert::json_object_to_field_map

*Function*

JSON object → flat field map for FEL `MapEnvironment` (`{}` / empty → empty map).

```rust
fn json_object_to_field_map(val: &serde_json::Value) -> std::collections::HashMap<String, crate::types::Value>
```



## fel_core::convert::json_to_fel

*Function*

Convert a `serde_json::Value` to a `TypeValue`.

Conversion rules:
- `Null` → `TypeValue::Null`
- `Bool(b)` → `TypeValue::Boolean(b)`
- `Number(n)` → `TypeValue::Number` (tries i64, then u64, then f64)
- `String(s)` → `TypeValue::String(s)` — no silent date coercion
- `Array(arr)` → `TypeValue::Array` (recursive)
- `Object` with `"$type": "money"` + `"amount"` + `"currency"` → `TypeValue::Money`
- `Object` otherwise → `TypeValue::Object` (recursive)

Money detection requires an explicit `"$type": "money"` marker. Objects that
happen to have `amount` and `currency` fields but lack the marker are treated
as regular objects — no heuristic guessing.

The `amount` field accepts either a JSON number or a JSON string that parses
as a Decimal.

```rust
fn json_to_fel(val: &serde_json::Value) -> crate::types::Value
```

---

## Source: fel_core/dependencies.md

**fel_core > dependencies**

# Module: dependencies

## Contents

**Structs**

- [`Dependencies`](#dependencies) - Dependencies extracted from a FEL expression.
- [`ReadPath`](#readpath) - A sequence of typed read path segments.

**Enums**

- [`ReadPathSegment`](#readpathsegment) - One typed step in a statically resolved dependency read path.

**Functions**

- [`dependencies_to_json_value`](#dependencies_to_json_value) - Serialize [`Dependencies`] for WASM / JSON FFI (camelCase keys).
- [`dependencies_to_json_value_styled`](#dependencies_to_json_value_styled) - Serialize [`Dependencies`] with explicit host key style.
- [`extract_dependencies`](#extract_dependencies) - Extract dependencies from an AST expression.

---

## fel_core::dependencies::Dependencies

*Struct*

Dependencies extracted from a FEL expression.

**Fields:**
- `fields: std::collections::HashSet<String>` - Field paths referenced (e.g., `["firstName", "address.city"]`).
- `context_refs: std::collections::HashSet<String>` - Context references (e.g., `["@current", "@index"]`).
- `instance_reads: std::collections::BTreeMap<String, std::collections::BTreeSet<ReadPath>>` - Typed paths read per statically named instance. An empty [`ReadPath`] covers the whole
- `function_calls: Vec<(String, usize)>` - Function calls in traversal order, including their argument counts.
- `has_dynamic_instance: bool` - An instance lookup computes its source name at evaluation time.
- `self_reads: std::collections::BTreeSet<ReadPath>` - Typed paths relative to the current field, excluding dollars rebound by predicates.
- `current_reads: std::collections::BTreeSet<ReadPath>` - Typed paths relative to `@current` (the enclosing repeat row), retaining postfix
- `mip_deps: std::collections::HashSet<String>` - MIP dependencies: fields used in valid/relevant/readonly/required.
- `has_self_ref: bool` - Whether bare `$` (self-reference) appears.
- `has_wildcard: bool` - Whether any `[*]` wildcard appears.
- `uses_prev_next: bool` - Whether prev() or next() is called.

**Methods:**

- `fn functions(self: &Self) -> impl Trait` - Iterate over the functions called in this expression.
- `fn context_names(self: &Self) -> impl Trait` - Iterate over context names without their call arguments or property paths.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## fel_core::dependencies::ReadPath

*Struct*

A sequence of typed read path segments.

An empty segment list represents the whole root value (for example, a whole instance or
an instance read whose path depends on runtime data).

Canonical serialization ([`ReadPath::to_canonical_string`]) is strictly injective and
round-trips via [`ReadPath::parse_canonical`]:
- Empty path → `""`
- Bare [`ReadPathSegment::Key`] matching `[A-Za-z0-9_-]+` → `key` (or `.key` after a segment)
- Any other [`ReadPathSegment::Key`] → `["<json-escaped-key>"]` (no leading `.`)
- [`ReadPathSegment::Index`] → `[N]` (no leading `.`)
- [`ReadPathSegment::Wildcard`] → `[*]` (no leading `.`)

**Methods:**

- `fn new(segments: Vec<ReadPathSegment>) -> Self` - Construct a typed read path from segments.
- `fn from_dotted_literal_keys(path: &str) -> Self` - Parse a two-argument `instance(name, path)` literal path string into typed literal keys.
- `fn segments(self: &Self) -> &[ReadPathSegment]` - Borrow the typed segments in this read path.
- `fn into_segments(self: Self) -> Vec<ReadPathSegment>` - Consume this read path into its typed segments.
- `fn is_empty(self: &Self) -> bool` - Whether this path represents the whole root value (no child segments).
- `fn push(self: & mut Self, segment: ReadPathSegment)` - Append a typed segment to this read path.
- `fn extend_segments<impl IntoIterator<Item = ReadPathSegment>>(self: & mut Self, segments: impl Trait)` - Append all segments from an iterator to this read path.
- `fn to_canonical_string(self: &Self) -> String` - Serialize to the unambiguous, injective canonical path string.
- `fn parse_canonical(input: &str) -> Result<Self, String>` - Parse a canonical read path string back into typed segments.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(segments: Vec<ReadPathSegment>) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## fel_core::dependencies::ReadPathSegment

*Enum*

One typed step in a statically resolved dependency read path.

Keeps literal object keys (such as `instance('source', 'rows[1].code')`, which reads the
literal property key `"rows[1]"` followed by `"code"`) distinct from 1-based FEL array
subscripts (`@instance('source').rows[1].code`) and wildcard element projections (`[*]`).

**Variants:**
- `Key(String)` - A literal object property key (never re-parsed as bracket syntax).
- `Index(usize)` - A 1-based FEL array subscript (`[1]`, `[2]`, ...).
- `Wildcard` - A wildcard element projection (`[*]`).

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::dependencies::dependencies_to_json_value

*Function*

Serialize [`Dependencies`] for WASM / JSON FFI (camelCase keys).

```rust
fn dependencies_to_json_value(deps: &Dependencies) -> serde_json::Value
```



## fel_core::dependencies::dependencies_to_json_value_styled

*Function*

Serialize [`Dependencies`] with explicit host key style.

```rust
fn dependencies_to_json_value_styled(deps: &Dependencies, style: crate::wire_style::JsonWireStyle) -> serde_json::Value
```



## fel_core::dependencies::extract_dependencies

*Function*

Extract dependencies from an AST expression.

```rust
fn extract_dependencies(expr: &crate::ast::Expr) -> Dependencies
```

---

## Source: fel_core/dependencies/ReadPath.md

**fel_core > dependencies > ReadPath**

# Module: dependencies::ReadPath

## Contents

**Functions**

- [`parse_canonical`](#parse_canonical) - Parse a canonical read path string back into typed segments.
- [`to_canonical_string`](#to_canonical_string) - Serialize to the unambiguous, injective canonical path string.

---

## fel_core::dependencies::ReadPath::parse_canonical

*Function*

Parse a canonical read path string back into typed segments.

# Errors

Returns an error description if `input` is not a valid canonical encoding produced by
[`ReadPath::to_canonical_string`].

```rust
fn parse_canonical(input: &str) -> Result<Self, String>
```



## fel_core::dependencies::ReadPath::to_canonical_string

*Function*

Serialize to the unambiguous, injective canonical path string.

```rust
fn to_canonical_string(self: &Self) -> String
```

---

## Source: fel_core/environment.md

**fel_core > environment**

# Module: environment

## Contents

**Structs**

- [`FormspecEnvironment`](#formspecenvironment) - A full-featured environment for FEL evaluation within a Formspec engine.
- [`MipState`](#mipstate) - XForms Model Item Properties for a single field path.
- [`RepeatContext`](#repeatcontext) - Repeat-group iteration context (§4.3).

**Functions**

- [`resolve_value_path`](#resolve_value_path) - Walks a nested value by string path segments; on an array, projects each element (`rows.score`).

---

## fel_core::environment::FormspecEnvironment

*Struct*

A full-featured environment for FEL evaluation within a Formspec engine.

Supports:
- Field resolution via `$field.path` (walks nested data dict)
- Named instances via `@instance('name')`
- Repeat context via `@current`, `@index`, `@count`
- MIP state queries via `valid()`, `relevant()`, etc.
- Environment variables via `@variableName` when no host catalog is active
- Mapping-style context via host-specific `Environment` implementations
- Locale via `locale()` and `pluralCategory()`
- Runtime metadata via `runtimeMeta(key)`
- Response identity keys via `subject(key)`

**Fields:**
- `data: std::collections::HashMap<String, crate::types::Value>` - Primary data dict — backs `$field` references.
- `instances: std::collections::HashMap<String, crate::types::Value>` - Named secondary instances — backs `@instance('name')`.
- `mip_states: std::collections::HashMap<String, MipState>` - MIP states per dotted field path.
- `variables: std::collections::HashMap<String, crate::types::Value>` - Environment variables — backs `@variableName` when no host catalog is active.
- `repeat_context: Option<RepeatContext>` - Current repeat context (if inside a repeat iteration).
- `current_datetime: Option<crate::types::Date>` - Current runtime date for today()/now().
- `locale: Option<String>` - Active locale code (BCP 47) — backs `locale()` and default for `pluralCategory()`.
- `date_formats: std::collections::HashMap<String, String>` - The active Locale document's `formats.date` — a pattern per `formatDate` style name
- `meta: std::collections::HashMap<String, crate::types::Value>` - Runtime metadata bag — backs `runtimeMeta(key)`.
- `subject_keys: std::collections::HashMap<String, crate::types::Value>` - Current Response identity keys for `subject(key)`.

**Methods:**

- `fn new() -> Self` - Empty environment (no data, instances, or repeat context).
- `fn set_field(self: & mut Self, path: &str, value: TypeValue)` - Set a field value by dotted path (e.g., "address.city").
- `fn set_instance(self: & mut Self, name: &str, value: TypeValue)` - Set a named instance.
- `fn set_mip(self: & mut Self, path: &str, state: MipState)` - Set MIP state for a field path.
- `fn set_variable(self: & mut Self, name: &str, value: TypeValue)` - Set a variable value.
- `fn set_locale(self: & mut Self, code: &str)` - Set the active locale code (BCP 47).
- `fn set_date_format(self: & mut Self, style: &str, pattern: &str)` - Set the pattern a `formatDate` style renders with (Locale `formats.date.<style>`).
- `fn set_meta(self: & mut Self, key: &str, value: TypeValue)` - Set a runtime metadata value.
- `fn set_now_from_iso(self: & mut Self, iso: &str)` - Set the current runtime datetime from an ISO string.
- `fn push_repeat(self: & mut Self, current: TypeValue, index: usize, count: usize, collection: Vec<TypeValue>)` - Enter a repeat context.
- `fn pop_repeat(self: & mut Self)` - Leave the current repeat context, restoring the parent.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Environment**
  - `fn resolve_field(self: &Self, root: Option<&str>, path: &[PathSegment]) -> Result<TypeValue, FieldError>`
  - `fn resolve_context(self: &Self, name: &str, arg: Option<&str>, tail: &[String]) -> TypeValue`
  - `fn mip_valid(self: &Self, path: &[String]) -> TypeValue`
  - `fn mip_relevant(self: &Self, path: &[String]) -> TypeValue`
  - `fn mip_readonly(self: &Self, path: &[String]) -> TypeValue`
  - `fn mip_required(self: &Self, path: &[String]) -> TypeValue`
  - `fn repeat_prev(self: &Self) -> TypeValue`
  - `fn repeat_next(self: &Self) -> TypeValue`
  - `fn repeat_parent(self: &Self) -> TypeValue`
  - `fn current_date(self: &Self) -> Result<TypeDate, MissingTimezoneContextError>`
  - `fn current_datetime(self: &Self) -> Result<TypeDate, MissingTimezoneContextError>`
  - `fn locale(self: &Self) -> Option<&str>`
  - `fn date_format(self: &Self, style: &str) -> Option<&str>`
  - `fn runtime_meta(self: &Self, key: &str) -> TypeValue`
  - `fn subject_key(self: &Self, key: &str) -> TypeValue`



## fel_core::environment::MipState

*Struct*

XForms Model Item Properties for a single field path.

**Fields:**
- `valid: bool` - `valid($path)` result when set for this path.
- `relevant: bool` - `relevant($path)`.
- `readonly: bool` - `readonly($path)`.
- `required: bool` - `required($path)`.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## fel_core::environment::RepeatContext

*Struct*

Repeat-group iteration context (§4.3).

**Fields:**
- `current: crate::types::Value` - The current row value.
- `index: usize` - 1-based index within the repeat group.
- `count: usize` - Total instance count.
- `parent: Option<Box<RepeatContext>>` - Parent repeat context (for nested repeats).
- `collection: Vec<crate::types::Value>` - All rows in the collection (for prev/next navigation).

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## fel_core::environment::resolve_value_path

*Function*

Walks a nested value by string path segments; on an array, projects each element (`rows.score`).

A missing key or a scalar in the middle of the path resolves to `Null`.

```rust
fn resolve_value_path(val: &crate::types::Value, segments: &[String]) -> crate::types::Value
```

---

## Source: fel_core/error.md

**fel_core > error**

# Module: error

## Contents

**Structs**

- [`Diagnostic`](#diagnostic) - A non-fatal diagnostic recorded during evaluation.
- [`MissingTimezoneContextError`](#missingtimezonecontexterror) - Typed error returned by [`crate::evaluator::Environment::current_date`] and
- [`ParseError`](#parseerror) - Lex or parse failure with optional source span (Unicode scalar indices into the expression).

**Enums**

- [`DiagnosticKind`](#diagnostickind) - Machine-readable diagnostic categories.
- [`Error`](#error) - Failure from [`crate::parse`] or fatal-style evaluation errors surfaced as `Err`.
- [`MissingTimezoneContextReason`](#missingtimezonecontextreason) - Why a host failed to supply a timezone context to a FEL temporal builtin.
- [`Severity`](#severity) - Diagnostic severity for tooling and JSON wire format.

**Functions**

- [`fel_diagnostics_to_json_value`](#fel_diagnostics_to_json_value) - Evaluation diagnostics as JSON objects (default `camelCase`).
- [`fel_diagnostics_to_json_value_styled`](#fel_diagnostics_to_json_value_styled) - Evaluation diagnostics as JSON objects with configurable key style.
- [`has_error_diagnostics`](#has_error_diagnostics) - Returns `true` if any diagnostic has error severity.
- [`reject_undefined_functions`](#reject_undefined_functions) - Returns `Err` when any undefined-function diagnostic is present (WASM / strict hosts).
- [`undefined_function_names_from_diagnostics`](#undefined_function_names_from_diagnostics) - Names from `undefined function: …` diagnostics (host bindings reject these as unsupported).

---

## fel_core::error::Diagnostic

*Struct*

A non-fatal diagnostic recorded during evaluation.

**Fields:**
- `severity: Severity` - Severity for hosts and JSON wire encoding.
- `message: String` - Human-readable explanation.
- `code: Option<String>` - Stable machine-readable code for lint/UI (e.g. `FEL_SUM_REJECTS_MONEY`).
- `kind: Option<DiagnosticKind>` - Machine-readable category for robust downstream handling.
- `span: Option<std::ops::Range<usize>>` - Unicode scalar (char) index range in the source expression, when known (same unit as [`ParseError::span`]).

**Methods:**

- `fn error<impl Into<String>>(msg: impl Trait) -> Self` - Build an error-severity diagnostic.
- `fn error_coded<impl Into<String>, impl Into<String>>(code: impl Trait, msg: impl Trait) -> Self` - Build an error-severity diagnostic with a stable [`Diagnostic::code`].
- `fn warning<impl Into<String>>(msg: impl Trait) -> Self` - Build a warning-severity diagnostic.
- `fn undefined_function<impl Into<String>>(name: impl Trait) -> Self` - Build a structured undefined-function diagnostic.
- `fn arity_mismatch<impl Into<String>>(name: impl Trait, min_args: usize, max_args: Option<usize>, got: usize) -> Self` - Build a structured arity-mismatch diagnostic (builtin or extension).
- `fn extension_failed<impl Into<String>, impl Into<String>>(name: impl Trait, message: impl Trait) -> Self` - Build the error diagnostic for a failed host extension call (Core §3.12 totality).
- `fn type_mismatch<impl Into<String>, impl Into<String>, impl Into<String>>(fn_name: impl Trait, expected: impl Trait, got_type: impl Trait) -> Self` - Build a structured type-mismatch diagnostic (same message shape as runtime type errors).
- `fn missing_timezone_context<impl Into<String>>(fn_name: impl Trait, err: MissingTimezoneContextError) -> Self` - Build a structured missing-timezone-context diagnostic (ADR 0069 D-6).
- `fn with_span(self: Self, span: Range<usize>) -> Self` - Attaches a source span (Unicode scalar indices into the FEL source string).

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## fel_core::error::DiagnosticKind

*Enum*

Machine-readable diagnostic categories.

Closed-set append-only per `README.md` (FEL 1.0 commitment): consumers may
match exhaustively. Adding a variant is a non-breaking minor revision; removing
or renaming is a breaking change.

**Variants:**
- `UndefinedFunction{ name: String }` - Function name could not be resolved in builtins or extension registry.
- `TypeMismatch{ fn_name: String, expected: String, got: String }` - Builtin or expression context expected a different runtime type.
- `ArityMismatch{ name: String, min_args: usize, max_args: Option<usize>, got: usize }` - Extension or builtin invoked with the wrong number of arguments.
- `MissingTimezoneContext{ fn_name: String, reason: MissingTimezoneContextReason }` - A FEL temporal builtin (`today()` / `now()`) was evaluated while the host

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::error::Error

*Enum*

Failure from [`crate::parse`] or fatal-style evaluation errors surfaced as `Err`.

**Variants:**
- `Parse(ParseError)` - Lex/parse failure (message from lexer or parser).

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## fel_core::error::MissingTimezoneContextError

*Struct*

Typed error returned by [`crate::evaluator::Environment::current_date`] and
[`crate::evaluator::Environment::current_datetime`] when the host has no
timezone context configured.

Per ADR 0069 D-6, this is the ONLY permissible failure mode — silent UTC
fallback is forbidden. The evaluator translates this error into a structured
[`DiagnosticKind::MissingTimezoneContext`] diagnostic so callers can detect
the refusal without parsing message strings.

**Fields:**
- `reason: MissingTimezoneContextReason` - Why the timezone context is missing.

**Methods:**

- `fn not_configured() -> Self` - Constructs the common `NotConfigured` case.
- `fn multi_calendar_conflict(calendars: Vec<String>) -> Self` - Constructs a `MultiCalendarConflict` case carrying the calendars whose

**Traits:** Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::error::MissingTimezoneContextReason

*Enum*

Why a host failed to supply a timezone context to a FEL temporal builtin.

Closed-set per ADR 0069 D-6. The default case is `NotConfigured` (host never
set a clock); `MultiCalendarConflict` carries the conflicting calendar
identifiers when business-calendar resolution (per
`work-spec/specs/sidecars/business-calendar.md` §7.1) cannot pick a single
timezone. Hosts surface their own variant from
[`crate::evaluator::Environment::current_date`] /
[`crate::evaluator::Environment::current_datetime`].

**Variants:**
- `NotConfigured` - No clock was configured on the [`crate::evaluator::Environment`].
- `MultiCalendarConflict{ calendars: Vec<String> }` - Multiple applicable business calendars disagreed on which timezone

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::error::ParseError

*Struct*

Lex or parse failure with optional source span (Unicode scalar indices into the expression).

[`Error`]'s [`std::fmt::Display`] output uses the `message` field.

**Fields:**
- `message: String` - Human-readable explanation.
- `span: Option<std::ops::Range<usize>>` - Unicode scalar (char) index range in the source, when known; hosts count characters, not UTF-8 bytes.

**Methods:**

- `fn new<impl Into<String>>(message: impl Trait) -> Self` - Parse failure with no associated span.
- `fn with_span<impl Into<String>>(span: Range<usize>, message: impl Trait) -> Self` - Parse failure with a source span.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::error::Severity

*Enum*

Diagnostic severity for tooling and JSON wire format.

**Variants:**
- `Error` - Blocking / error-level.
- `Warning` - Warning-level.
- `Info` - Informational.

**Methods:**

- `fn as_wire_str(self: Self) -> &'static str` - Wire string used in JSON diagnostics (`error` / `warning` / `info`).

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::error::fel_diagnostics_to_json_value

*Function*

Evaluation diagnostics as JSON objects (default `camelCase`).

```rust
fn fel_diagnostics_to_json_value(diagnostics: &[Diagnostic]) -> serde_json::Value
```



## fel_core::error::fel_diagnostics_to_json_value_styled

*Function*

Evaluation diagnostics as JSON objects with configurable key style.

```rust
fn fel_diagnostics_to_json_value_styled(diagnostics: &[Diagnostic], style: crate::wire_style::JsonWireStyle) -> serde_json::Value
```



## fel_core::error::has_error_diagnostics

*Function*

Returns `true` if any diagnostic has error severity.

```rust
fn has_error_diagnostics(diagnostics: &[Diagnostic]) -> bool
```



## fel_core::error::reject_undefined_functions

*Function*

Returns `Err` when any undefined-function diagnostic is present (WASM / strict hosts).

```rust
fn reject_undefined_functions(diagnostics: &[Diagnostic]) -> Result<(), String>
```



## fel_core::error::undefined_function_names_from_diagnostics

*Function*

Names from `undefined function: …` diagnostics (host bindings reject these as unsupported).

```rust
fn undefined_function_names_from_diagnostics(diagnostics: &[Diagnostic]) -> Vec<String>
```

---

## Source: fel_core/error/MissingTimezoneContextError.md

**fel_core > error > MissingTimezoneContextError**

# Module: error::MissingTimezoneContextError

## Contents

**Functions**

- [`not_configured`](#not_configured) - Constructs the common `NotConfigured` case.

---

## fel_core::error::MissingTimezoneContextError::not_configured

*Function*

Constructs the common `NotConfigured` case.

```rust
fn not_configured() -> Self
```

---

## Source: fel_core/evaluator.md

**fel_core > evaluator**

# Module: evaluator

## Contents

**Functions**

- [`eval_with_fields`](#eval_with_fields) - Parses and evaluates FEL with a flat field map.

---

## fel_core::evaluator::eval_with_fields

*Function*

Parses and evaluates FEL with a flat field map.

```rust
fn eval_with_fields(input: &str, fields: std::collections::HashMap<String, crate::types::Value>) -> Result<EvalResult, crate::error::Error>
```

---

## Source: fel_core/evaluator/budget.md

**fel_core > evaluator > budget**

# Module: evaluator::budget

## Contents

**Structs**

- [`EvalBudget`](#evalbudget) - Hard cap on evaluation resource consumption. Exceeding any limit returns `Err(BudgetExceededKind)`.

**Enums**

- [`BudgetExceededKind`](#budgetexceededkind) - Which resource limit was hit.

---

## fel_core::evaluator::budget::BudgetExceededKind

*Enum*

Which resource limit was hit.

**Variants:**
- `Steps` - Step count exceeded [`EvalBudget::max_steps`].
- `Alloc` - Allocation exceeded [`EvalBudget::max_alloc_bytes`].
- `Deadline` - Wall-clock deadline expired.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::evaluator::budget::EvalBudget

*Struct*

Hard cap on evaluation resource consumption. Exceeding any limit returns `Err(BudgetExceededKind)`.

**Fields:**
- `max_steps: u64` - Maximum number of node evaluations before returning `BudgetExceeded { kind: Steps }`.
- `max_alloc_bytes: u64` - Approximate allocation ceiling (bytes) before returning `BudgetExceeded { kind: Alloc }`.
- `deadline: Option<std::time::Instant>` - Wall-clock deadline for interactive/UI use (clock-bound).

**Methods:**

- `fn unlimited() -> Self` - Sentinel value that never triggers a limit — used by existing `evaluate*` entry points.
- `fn min_viable() -> Self` - Smallest budget guaranteed to allow at least one evaluation step.
- `fn for_batch(steps: u64, alloc: u64) -> Self` - Batch / projection use — no deadline, limited steps and allocation.
- `fn for_interactive(deadline: Instant) -> Self` - Interactive / UI use — unlimited steps and allocation, clock-bound.
- `fn check(self: &Self, steps: u64, alloc_bytes: u64) -> Result<(), BudgetExceededKind>` - Check whether any limit has been exceeded.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`

---

## Source: fel_core/evaluator/core.md

**fel_core > evaluator > core**

# Module: evaluator::core

## Contents

**Structs**

- [`ContextBinding`](#contextbinding) - Materialized host context binding returned by a catalog.
- [`EmptyCatalog`](#emptycatalog) - No-op host context binding catalog.
- [`EvalResult`](#evalresult) - Result of evaluation: a value plus any accumulated diagnostics.
- [`Evaluator`](#evaluator) - Tree-walking evaluator with `let` scopes and diagnostic collection.
- [`EvaluatorOptions`](#evaluatoroptions) - Configuration for an evaluation run.
- [`FieldError`](#fielderror) - A field reference the host could not resolve.
- [`MapEnvironment`](#mapenvironment) - Flat `HashMap` environment for tests and simple hosts (no `@` context; fixed clock in default impl).

**Enums**

- [`ContextBindingKind`](#contextbindingkind) - Classifies a host context binding root.

**Functions**

- [`evaluate`](#evaluate) - Evaluate an expression against an environment (no budget, no trace, no extensions).
- [`evaluate_with`](#evaluate_with) - Evaluate with full configuration via [`EvaluatorOptions`].
- [`evaluate_with_catalog`](#evaluate_with_catalog) - Evaluate with a host-supplied context binding catalog.
- [`resolve_value_segments`](#resolve_value_segments) - Read a resolved value with 1-based indices and wildcard projection.

**Traits**

- [`ContextBindingCatalog`](#contextbindingcatalog) - Resolves host-supplied `@name` context bindings.
- [`Environment`](#environment) - Resolves `$` field paths, `@` context, MIP queries, repeat navigation, and clock for FEL builtins.

**Constants**

- [`UNBOUND_CONTEXT_REF_CODE`](#unbound_context_ref_code) - Diagnostic code for unregistered host context references.

---

## fel_core::evaluator::core::ContextBinding

*Struct*

Materialized host context binding returned by a catalog.

**Fields:**
- `kind: ContextBindingKind` - Binding kind declared by the host catalog.
- `value: Value` - Root FEL value supplied by the host catalog.

**Methods:**

- `fn value(value: Value) -> Self` - Creates a value-kind host binding.
- `fn object(value: Value) -> Self` - Creates an object-kind host binding.
- `fn function(value: Value) -> Self` - Creates a function-kind host binding result.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::evaluator::core::ContextBindingCatalog

*Trait*

Resolves host-supplied `@name` context bindings.

The catalog returns the binding root only. Dot-segment traversal is performed
by the evaluator so every host receives the same path behavior.

**Methods:**

- `binding_kind`: Returns the declared kind for `name`, or `None` when unregistered.
- `resolve`: Resolves the binding root for `name`.



## fel_core::evaluator::core::ContextBindingKind

*Enum*

Classifies a host context binding root.

**Variants:**
- `Value` - Scalar or otherwise indivisible value; dot traversal is rejected.
- `Object` - Object-like root; the evaluator owns dot-segment traversal.
- `Function` - Callable context binding; the catalog materializes its return value.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::evaluator::core::EmptyCatalog

*Struct*

No-op host context binding catalog.

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ContextBindingCatalog**
  - `fn binding_kind(self: &Self, _name: &str) -> Option<ContextBindingKind>`
  - `fn resolve(self: &Self, _name: &str, _arg: Option<&str>) -> Option<Value>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## fel_core::evaluator::core::Environment

*Trait*

Resolves `$` field paths, `@` context, MIP queries, repeat navigation, and clock for FEL builtins.

**Methods:**

- `resolve_field`: Resolve the whole authored field reference from the current site.
- `precomputed`: Return a precomputed result for this function call, if available at the site.
- `resolve_context`: Resolve `@name`, `@name('arg')`, `@name.tail`.
- `resolve_context_path`: Resolve a typed context path directly when the host knows the collection.
- `mip_valid`: `valid($path)` — default `true` when not overridden.
- `mip_relevant`: `relevant($path)` — default `true`.
- `mip_readonly`: `readonly($path)` — default `false`.
- `mip_required`: `required($path)` — default `false`.
- `repeat_prev`: `prev()` in repeat scope — default null.
- `repeat_next`: `next()` in repeat scope — default null.
- `repeat_parent`: `parent()` in repeat scope — default null.
- `resolve_repeat_path`: Read a postfix path from a navigation result without materializing the row.
- `current_date`: Calendar date for `today()` per ADR 0069 D-6 — hosts MUST configure a
- `current_datetime`: Date-time for `now()` per ADR 0069 D-6 — see [`Self::current_date`] for
- `locale`: Active locale code for `locale()` — default none (returns null).
- `date_format`: The Locale document's pattern for a `formatDate` style (`short` … `full`), when the
- `runtime_meta`: Runtime metadata value for `runtimeMeta(key)` — default null.
- `subject_key`: Response identity value for `subject(key)` or null when absent.



## fel_core::evaluator::core::EvalResult

*Struct*

Result of evaluation: a value plus any accumulated diagnostics.

**Fields:**
- `value: Value` - Computed value (may be null after errors).
- `diagnostics: Vec<crate::error::Diagnostic>` - Non-fatal issues (undefined functions, type errors, etc.).

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## fel_core::evaluator::core::Evaluator

*Struct*

Tree-walking evaluator with `let` scopes and diagnostic collection.

**Generic Parameters:**
- 'a



## fel_core::evaluator::core::EvaluatorOptions

*Struct*

Configuration for an evaluation run.

**Generic Parameters:**
- 'a

**Fields:**
- `trace: Option<&'a  mut crate::trace::Trace>` - Optional trace sink — when `Some`, the evaluator records structured steps into this trace.
- `extensions: Option<&'a dyn ExtensionFunctions>` - Optional host extension functions (Core §3.12) for resolving unknown function names.
- `budget: super::budget::EvalBudget` - Resource budget for this evaluation run.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## fel_core::evaluator::core::FieldError

*Struct*

A field reference the host could not resolve.

**Tuple Struct**: `()`

**Methods:**

- `fn new<impl Into<String>>(message: impl Trait) -> Self` - Describe the invalid field access.

**Traits:** Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::evaluator::core::MapEnvironment

*Struct*

Flat `HashMap` environment for tests and simple hosts (no `@` context; fixed clock in default impl).

**Fields:**
- `fields: std::collections::HashMap<String, Value>` - Top-level and nested values (nested via object values); keys may be dotted.
- `current_datetime: Option<Date>` - Clock source for `today()` / `now()` lookups.

**Methods:**

- `fn new() -> Self` - Empty field map.
- `fn with_fields(fields: HashMap<String, Value>) -> Self` - Pre-populated field map.
- `fn with_current_datetime(self: Self, current_datetime: Option<Date>) -> Self` - Override the environment clock used by `today()` and `now()`.
- `fn without_clock(self: Self) -> Self` - Remove the environment clock so `today()` / `now()` produce the

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Environment**
  - `fn resolve_field(self: &Self, root: Option<&str>, path: &[PathSegment]) -> Result<Value, FieldError>`
  - `fn resolve_context(self: &Self, _name: &str, _arg: Option<&str>, _tail: &[String]) -> Value`
  - `fn current_date(self: &Self) -> Result<Date, MissingTimezoneContextError>`
  - `fn current_datetime(self: &Self) -> Result<Date, MissingTimezoneContextError>`



## fel_core::evaluator::core::UNBOUND_CONTEXT_REF_CODE

*Constant*: `&str`

Diagnostic code for unregistered host context references.



## fel_core::evaluator::core::evaluate

*Function*

Evaluate an expression against an environment (no budget, no trace, no extensions).

```rust
fn evaluate(expr: &Expr, env: &dyn Environment) -> EvalResult
```



## fel_core::evaluator::core::evaluate_with

*Function*

Evaluate with full configuration via [`EvaluatorOptions`].

```rust
fn evaluate_with(expr: &Expr, env: &dyn Environment, options: EvaluatorOptions) -> EvalResult
```



## fel_core::evaluator::core::evaluate_with_catalog

*Function*

Evaluate with a host-supplied context binding catalog.

This sibling entry point preserves the [`EvaluatorOptions`] struct shape for
existing callers while enabling FEL §6.3 catalog-aware evaluation.

```rust
fn evaluate_with_catalog<'a>(expr: &Expr, env: &dyn Environment, options: EvaluatorOptions<'a>, catalog: &'a dyn ContextBindingCatalog) -> EvalResult
```



## fel_core::evaluator::core::resolve_value_segments

*Function*

Read a resolved value with 1-based indices and wildcard projection.

Borrows the input and copies only the returned value or projected elements.

# Errors

Returns the first invalid access in the path. Missing values yield null.

```rust
fn resolve_value_segments(value: &Value, path: &[PathSegment]) -> Result<Value, FieldError>
```

---

## Source: fel_core/evaluator/core/MapEnvironment.md

**fel_core > evaluator > core > MapEnvironment**

# Module: evaluator::core::MapEnvironment

## Contents

**Functions**

- [`new`](#new) - Empty field map.
- [`with_current_datetime`](#with_current_datetime) - Override the environment clock used by `today()` and `now()`.
- [`without_clock`](#without_clock) - Remove the environment clock so `today()` / `now()` produce the

---

## fel_core::evaluator::core::MapEnvironment::new

*Function*

Empty field map.

```rust
fn new() -> Self
```



## fel_core::evaluator::core::MapEnvironment::with_current_datetime

*Function*

Override the environment clock used by `today()` and `now()`.

Passing `None` removes the clock so calls to `today()` / `now()`
surface `MissingTimezoneContextError::NotConfigured`. Prefer the
readable [`MapEnvironment::without_clock`] constructor at call
sites that intend to exercise the no-clock contract.

```rust
fn with_current_datetime(self: Self, current_datetime: Option<Date>) -> Self
```



## fel_core::evaluator::core::MapEnvironment::without_clock

*Function*

Remove the environment clock so `today()` / `now()` produce the
`MissingTimezoneContext` diagnostic. Read-aloud companion to
[`MapEnvironment::with_current_datetime`] for the `None` case.

```rust
fn without_clock(self: Self) -> Self
```

---

## Source: fel_core/exact_json.md

**fel_core > exact_json**

# Module: exact_json

## Contents

**Structs**

- [`Number`](#number) - A validated JSON number, retaining its original decimal digits.

**Enums**

- [`Value`](#value) - JSON's six value kinds; a number is never an ordinary object or string.

**Functions**

- [`check_decimal_range`](#check_decimal_range) - Check arithmetic range without allocating a second tree of FEL values.
- [`from_fel`](#from_fel) - Encode FEL values as schema-compliant JSON, with exact numbers and string money amounts.
- [`from_str`](#from_str) - Parse JSON, preserving exact number tokens and ordinary object identity.
- [`from_value`](#from_value) - Deserialize an exact tree into a typed value, preserving exact nested [`Value`]s.
- [`to_fel`](#to_fel) - Decode ordinary JSON without interpreting any object as a typed wire marker.
- [`to_fel_wire`](#to_fel_wire) - Adapt exact tokens to FEL's explicitly tagged host protocol.
- [`to_value`](#to_value) - Serialize a value directly into an exact JSON tree.

**Traits**

- [`JsonTree`](#jsontree) - Structural JSON access shared by definition walkers and bind merging.

**Type Aliases**

- [`Map`](#map) - An insertion-ordered JSON object.

---

## fel_core::exact_json::JsonTree

*Trait*

Structural JSON access shared by definition walkers and bind merging.

This keeps those algorithms independent of numeric storage. The exact and
serde_json trees share traversal, without converting their numeric leaves.

**Methods:**

- `Object`: The object's mutable collection type.
- `get`: A named member of an object.
- `as_str`: A string's contents.
- `as_array`: An array's elements.
- `is_object`: Whether this value is an object.
- `members`: Object members in document order; empty for other kinds.



## fel_core::exact_json::Map

*Type Alias*: `indexmap::IndexMap<K, V>`

An insertion-ordered JSON object.



## fel_core::exact_json::Number

*Struct*

A validated JSON number, retaining its original decimal digits.

**Tuple Struct**: `()`

**Methods:**

- `fn as_str(self: &Self) -> &str` - The original JSON number token.
- `fn as_decimal(self: &Self) -> Option<Decimal>` - An exact decimal, or `None` outside the evaluator's precision and range.
- `fn as_i64(self: &Self) -> Option<i64>` - An exact signed integer when it fits in i64.
- `fn as_u64(self: &Self) -> Option<u64>` - An exact unsigned integer when it fits in u64.
- `fn as_f64(self: &Self) -> Option<f64>` - A finite binary floating-point approximation for display or legacy callers.
- `fn is_i64(self: &Self) -> bool` - Whether this number is an i64.
- `fn is_u64(self: &Self) -> bool` - Whether this number is a u64.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(value: Decimal) -> Self`
- **FromStr**
  - `fn from_str(text: &str) -> Result<Self, <Self as >::Err>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## fel_core::exact_json::Value

*Enum*

JSON's six value kinds; a number is never an ordinary object or string.

**Variants:**
- `Null` - JSON null.
- `Bool(bool)` - JSON boolean.
- `Number(Number)` - An exact JSON number.
- `String(String)` - JSON string.
- `Array(Vec<Value>)` - JSON array.
- `Object(Map<String, Value>)` - JSON object, including objects that resemble implementation markers.

**Methods:**

- `fn get(self: &Self, key: &str) -> Option<&Value>` - A named object member.
- `fn get_mut(self: & mut Self, key: &str) -> Option<& mut Value>` - A mutable named object member.
- `fn as_object(self: &Self) -> Option<&Map<String, Value>>` - The object members, if this is an object.
- `fn as_object_mut(self: & mut Self) -> Option<& mut Map<String, Value>>` - The mutable object members, if this is an object.
- `fn as_array(self: &Self) -> Option<&Vec<Value>>` - The array elements, if this is an array.
- `fn as_array_mut(self: & mut Self) -> Option<& mut Vec<Value>>` - The mutable array elements, if this is an array.
- `fn as_str(self: &Self) -> Option<&str>` - The string contents, if this is a string.
- `fn as_bool(self: &Self) -> Option<bool>` - The boolean, if this is a boolean.
- `fn as_decimal(self: &Self) -> Option<Decimal>` - The exact decimal, if supported by the evaluator.
- `fn as_i64(self: &Self) -> Option<i64>` - An exact signed integer, if available.
- `fn as_u64(self: &Self) -> Option<u64>` - An exact unsigned integer, if available.
- `fn as_f64(self: &Self) -> Option<f64>` - A finite binary approximation, if this is a number.
- `fn is_null(self: &Self) -> bool` - Whether this is null.
- `fn is_object(self: &Self) -> bool` - Whether this is an object.
- `fn is_array(self: &Self) -> bool` - Whether this is an array.
- `fn is_string(self: &Self) -> bool` - Whether this is a string.
- `fn is_number(self: &Self) -> bool` - Whether this is a number.
- `fn is_i64(self: &Self) -> bool` - Whether this value fits a signed integer.
- `fn is_u64(self: &Self) -> bool` - Whether this value fits an unsigned integer.
- `fn is_boolean(self: &Self) -> bool` - Whether this is a boolean.
- `fn pointer_mut(self: & mut Self, pointer: &str) -> Option<& mut Self>` - Find a mutable value by RFC 6901 JSON Pointer.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(value: serde_json::Value) -> Self`
- **Index**
  - `fn index(self: &Self, key: &String) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: &str) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: usize) -> &<Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: &str) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: usize) -> & mut <Self as >::Output`
- **JsonTree**
  - `fn get(self: &Self, key: &str) -> Option<&Self>`
  - `fn as_str(self: &Self) -> Option<&str>`
  - `fn as_array(self: &Self) -> Option<&Vec<Self>>`
  - `fn is_object(self: &Self) -> bool`
  - `fn members(self: &Self) -> impl Trait`
- **PartialEq**
  - `fn eq(self: &Self, other: &&str) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &serde_json::Value) -> bool`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## fel_core::exact_json::check_decimal_range

*Function*

Check arithmetic range without allocating a second tree of FEL values.

# Errors
Rejects any numeric token outside FEL's decimal precision or range.

```rust
fn check_decimal_range(value: &Value) -> Result<(), String>
```



## fel_core::exact_json::from_fel

*Function*

Encode FEL values as schema-compliant JSON, with exact numbers and string money amounts.

```rust
fn from_fel(value: &crate::Value) -> Value
```



## fel_core::exact_json::from_str

*Function*

Parse JSON, preserving exact number tokens and ordinary object identity.

Uses a single-pass RFC 8259 scanner that delegates leaf strings and numbers to
`serde_json` so object keys resembling internal `serde_json` raw-value markers
remain ordinary JSON objects even under `serde_json >= 1.0.156`.

# Errors
Rejects malformed JSON and container nesting reaching `serde_json`'s 128-level
recursion limit (accepts up to 127 nested arrays/objects, rejects 128+).

```rust
fn from_str(text: &str) -> Result<Value, serde_json::Error>
```



## fel_core::exact_json::from_value

*Function*

Deserialize an exact tree into a typed value, preserving exact nested [`Value`]s.

Drives serde directly from the [`Value`] tree so nested [`Value`] fields keep
both exact numeric tokens and literal `"$serde_json::private::RawValue"` keys
under `serde_json >= 1.0.156`.

# Errors
Returns errors when the target cannot represent the JSON value.

```rust
fn from_value<T, impl Into<Value>>(value: impl Trait) -> Result<T, serde_json::Error>
```



## fel_core::exact_json::to_fel

*Function*

Decode ordinary JSON without interpreting any object as a typed wire marker.

# Errors
Rejects numbers outside the evaluator's decimal precision or range.

```rust
fn to_fel(value: &Value) -> Result<crate::Value, String>
```



## fel_core::exact_json::to_fel_wire

*Function*

Adapt exact tokens to FEL's explicitly tagged host protocol.

Ordinary response data must use [`to_fel`] instead: this protocol deliberately
recognizes FEL number, date, and money markers supplied by a host.

```rust
fn to_fel_wire(value: &Value) -> crate::Value
```



## fel_core::exact_json::to_value

*Function*

Serialize a value directly into an exact JSON tree.

# Errors
Returns serialization errors, including unsupported map keys.

```rust
fn to_value<T>(value: &T) -> Result<Value, serde_json::Error>
```

---

## Source: fel_core/extensions/catalog.md

**fel_core > extensions > catalog**

# Module: extensions::catalog

## Contents

**Functions**

- [`builtin_arity`](#builtin_arity) - Look up the catalog-declared arity for `name` as `(min_args, max_args)`.
- [`builtin_arity_mismatches`](#builtin_arity_mismatches) - Arity diagnostics for every built-in call in `expr` the evaluator would refuse, in source order.
- [`builtin_function_catalog`](#builtin_function_catalog) - Slice of all built-in functions.
- [`builtin_function_catalog_for`](#builtin_function_catalog_for) - Catalog filtered to entries reachable from `package`.
- [`visit_function_calls`](#visit_function_calls) - Call `visit` with the name and argument count of every function call in `expr`.

---

## fel_core::extensions::catalog::builtin_arity

*Function*

Look up the catalog-declared arity for `name` as `(min_args, max_args)`.

Returns `None` when `name` is not a built-in. The evaluator's pre-dispatch gate and
[`builtin_arity_mismatches`] both apply these bounds, so every catalog-declared
signature is enforced the same way.

```rust
fn builtin_arity(name: &str) -> Option<(usize, Option<usize>)>
```



## fel_core::extensions::catalog::builtin_arity_mismatches

*Function*

Arity diagnostics for every built-in call in `expr` the evaluator would refuse, in source order.

Core §3.10.1 makes an arity mismatch a Definition error, so hosts that check a Definition
before evaluating it report these up front. Extension calls are checked by their registry.

```rust
fn builtin_arity_mismatches(expr: &crate::ast::Expr) -> Vec<crate::error::Diagnostic>
```



## fel_core::extensions::catalog::builtin_function_catalog

*Function*

Slice of all built-in functions.

Names in this catalog are reserved for
[`ExtensionRegistry::register`](crate::extensions::ExtensionRegistry::register).

```rust
fn builtin_function_catalog() -> &'static [BuiltinFunctionCatalogEntry]
```



## fel_core::extensions::catalog::builtin_function_catalog_for

*Function*

Catalog filtered to entries reachable from `package`.

`Package::Formspec` returns the union of `Universal` and `Formspec` entries
(formspec hosts can call everything). `Package::Universal` returns only
`Universal` entries - appropriate for hosts that use [`crate::MapEnvironment`] or
any non-formspec [`crate::Environment`] implementation.

```rust
fn builtin_function_catalog_for(package: Package) -> impl Trait
```



## fel_core::extensions::catalog::visit_function_calls

*Function*

Call `visit` with the name and argument count of every function call in `expr`.

```rust
fn visit_function_calls<impl FnMut(&str, usize)>(expr: &crate::ast::Expr, visit: & mut impl Trait)
```

---

## Source: fel_core/extensions/registry.md

**fel_core > extensions > registry**

# Module: extensions::registry

## Contents

**Structs**

- [`ExtensionRegistry`](#extensionregistry) - Registry of extension functions backed by Rust closures.

**Enums**

- [`ExtensionCallOutcome`](#extensioncalloutcome) - Result of [`ExtensionRegistry::call`].
- [`ExtensionError`](#extensionerror) - Error type for extension registration failures.

**Functions**

- [`call_extension`](#call_extension) - Calls extension `name` under Core §3.12: arity bounds, null propagation, totality.
- [`check_extension_name`](#check_extension_name) - Checks that `name` may be registered: neither a reserved word nor a built-in (Core §3.12).

**Traits**

- [`ExtensionFunctions`](#extensionfunctions) - Host-supplied FEL extension functions (Core §3.12), consulted for non-builtin names.

---

## fel_core::extensions::registry::ExtensionCallOutcome

*Enum*

Result of [`ExtensionRegistry::call`].

**Variants:**
- `NotFound` - No extension registered under this name.
- `Ok(crate::types::Value)` - Extension invoked (or null-propagated without invoking).
- `ArityMismatch{ name: String, min_args: usize, max_args: Option<usize>, got: usize }` - Argument count outside registered bounds; host should record a diagnostic and yield null.
- `Failed{ name: String, message: String }` - The host implementation failed; host should record a diagnostic and yield null.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::extensions::registry::ExtensionError

*Enum*

Error type for extension registration failures.

**Variants:**
- `NameConflict(String)` - Registration rejected: name matches a reserved word or built-in function.

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## fel_core::extensions::registry::ExtensionFunctions

*Trait*

Host-supplied FEL extension functions (Core §3.12), consulted for non-builtin names.

The port lets a host back extensions with what its runtime has: Rust closures
([`ExtensionRegistry`]), JavaScript functions across WASM, or Python callables.
Implementations need not be `Send` or `Sync`. The evaluator owns the call contract
through [`call_extension`] (arity bounds, null propagation, a failed call becoming
a diagnostic), so an implementation only looks up and invokes.

**Methods:**

- `arity`: Arity bounds `(min_args, max_args)` when `name` is registered; `None` otherwise.
- `invoke`: Invokes extension `name` with arity-checked, non-null `args`.



## fel_core::extensions::registry::ExtensionRegistry

*Struct*

Registry of extension functions backed by Rust closures.

**Methods:**

- `fn new() -> Self` - Empty registry (no custom extensions).
- `fn register<impl Into<String>, impl Fn(&[TypeValue]) -> TypeValue + Send + Sync + 'static>(self: & mut Self, name: impl Trait, min_args: usize, max_args: Option<usize>, func: impl Trait) -> Result<(), ExtensionError>` - Register an extension function.
- `fn get(self: &Self, name: &str) -> Option<&ExtensionFunc>` - Look up an extension function by name.
- `fn contains(self: &Self, name: &str) -> bool` - True if `name` is registered.
- `fn call(self: &Self, name: &str, args: &[TypeValue]) -> ExtensionCallOutcome` - Call an extension function with null propagation.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **ExtensionFunctions**
  - `fn arity(self: &Self, name: &str) -> Option<(usize, Option<usize>)>`
  - `fn invoke(self: &Self, name: &str, args: &[TypeValue]) -> Result<TypeValue, String>`



## fel_core::extensions::registry::call_extension

*Function*

Calls extension `name` under Core §3.12: arity bounds, null propagation, totality.

A `null` argument short-circuits to `null` without invoking the host; a host
failure becomes [`ExtensionCallOutcome::Failed`], never a panic.

```rust
fn call_extension(functions: &dyn ExtensionFunctions, name: &str, args: &[crate::types::Value]) -> ExtensionCallOutcome
```



## fel_core::extensions::registry::check_extension_name

*Function*

Checks that `name` may be registered: neither a reserved word nor a built-in (Core §3.12).

# Errors

[`ExtensionError::NameConflict`] when `name` collides.

```rust
fn check_extension_name(name: &str) -> Result<(), ExtensionError>
```

---

## Source: fel_core/extensions/registry/ExtensionRegistry.md

**fel_core > extensions > registry > ExtensionRegistry**

# Module: extensions::registry::ExtensionRegistry

## Contents

**Functions**

- [`call`](#call) - Call an extension function with null propagation.
- [`register`](#register) - Register an extension function.

---

## fel_core::extensions::registry::ExtensionRegistry::call

*Function*

Call an extension function with null propagation.

Returns [`ExtensionCallOutcome::NotFound`] if the extension is not registered.
Returns [`ExtensionCallOutcome::ArityMismatch`] when `args.len()` is outside
the bounds recorded at registration (caller should emit the message and yield null).

```rust
fn call(self: &Self, name: &str, args: &[TypeValue]) -> ExtensionCallOutcome
```



## fel_core::extensions::registry::ExtensionRegistry::register

*Function*

Register an extension function.

Returns an error if the name conflicts with a reserved word or built-in.

```rust
fn register<impl Into<String>, impl Fn(&[TypeValue]) -> TypeValue + Send + Sync + 'static>(self: & mut Self, name: impl Trait, min_args: usize, max_args: Option<usize>, func: impl Trait) -> Result<(), ExtensionError>
```

---

## Source: fel_core/extensions/schema.md

**fel_core > extensions > schema**

# Module: extensions::schema

## Contents

**Functions**

- [`builtin_function_catalog_json_value`](#builtin_function_catalog_json_value) - Returns a JSON array of all builtin function entries (compact form, suitable for tooling that
- [`builtin_function_catalog_json_value_for`](#builtin_function_catalog_json_value_for) - `builtin_function_catalog_for(package)` rendered as a JSON array of function entries.
- [`emit_schema_json`](#emit_schema_json) - Emit the FEL function catalog as a `serde_json::Value` matching the schema at

---

## fel_core::extensions::schema::builtin_function_catalog_json_value

*Function*

Returns a JSON array of all builtin function entries (compact form, suitable for tooling that
iterates the catalog). Each entry includes a synthesized `"signature"` string for UI display.
For the full normative schema document, use [`emit_schema_json`].

```rust
fn builtin_function_catalog_json_value() -> serde_json::Value
```



## fel_core::extensions::schema::builtin_function_catalog_json_value_for

*Function*

`builtin_function_catalog_for(package)` rendered as a JSON array of function entries.
Each entry includes a synthesized `"signature"` string for UI display.

```rust
fn builtin_function_catalog_json_value_for(package: Package) -> serde_json::Value
```



## fel_core::extensions::schema::emit_schema_json

*Function*

Emit the FEL function catalog as a `serde_json::Value` matching the schema at
`formspec/schemas/fel-functions.schema.json`.

The emitted value is byte-identical (up to JSON semantic equivalence — key order in
objects doesn't matter) to the canonical schema file. The round-trip test in
`tests/schema_round_trip.rs` enforces this invariant.

```rust
fn emit_schema_json() -> serde_json::Value
```

---

## Source: fel_core/extensions/types.md

**fel_core > extensions > types**

# Module: extensions::types

## Contents

**Structs**

- [`BuiltinFunctionCatalogEntry`](#builtinfunctioncatalogentry) - Structured metadata for a built-in FEL function.
- [`Example`](#example) - One worked example attached to a built-in function.
- [`ExtensionFunc`](#extensionfunc) - A registered extension function.
- [`Parameter`](#parameter) - One parameter in a built-in function signature.

**Enums**

- [`FelType`](#feltype) - FEL type identifier used in structured catalog entries.
- [`Package`](#package) - Host-package classification for a built-in.

**Type Aliases**

- [`ExtensionFn`](#extensionfn) - Type alias for extension function implementations.

---

## fel_core::extensions::types::BuiltinFunctionCatalogEntry

*Struct*

Structured metadata for a built-in FEL function.

This is the canonical source of truth for the FEL function catalog.
Emit [`crate::extensions::emit_schema_json`] to regenerate
`formspec/schemas/fel-functions.schema.json`.

**Fields:**
- `name: &'static str` - Function name as used in FEL source.
- `category: &'static str` - Functional category. Closed enum from schema:
- `parameters: &'static [Parameter]` - Ordered parameter list. Variadic parameters must be last.
- `returns: FelType` - Return type of the function.
- `return_description: Option<&'static str>` - Clarification of the return value when `returns` alone is insufficient.
- `description: &'static str` - What the function does — behavior, edge cases, and constraints.
- `null_handling: Option<&'static str>` - How the function behaves when one or more arguments are null.
- `deterministic: bool` - False if the function can return different results for the same arguments.
- `emit_deterministic_explicitly: bool` - True if `deterministic` should be emitted explicitly in the catalog JSON even when the
- `short_circuit: bool` - True if the function evaluates arguments lazily.
- `examples: &'static [Example]` - Worked examples.
- `since_version: &'static str` - Spec version in which the function was introduced (default `"1.0"`).
- `package: Package` - Host-package classification for filtering by tooling.

**Methods:**

- `fn arity(self: &Self) -> (usize, Option<usize>)` - Catalog-declared arity bounds: `(min_args, max_args)`.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## fel_core::extensions::types::Example

*Struct*

One worked example attached to a built-in function.

**Fields:**
- `expression: &'static str` - FEL expression demonstrating the function.
- `result_json: &'static str` - JSON literal for the example result, as a `&str`. Parsed to `serde_json::Value` at
- `note: Option<&'static str>` - Optional clarifying note.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## fel_core::extensions::types::ExtensionFn

*Type Alias*: `Box<dyn Fn>`

Type alias for extension function implementations.



## fel_core::extensions::types::ExtensionFunc

*Struct*

A registered extension function.

**Fields:**
- `name: String` - Human-readable name for diagnostics.
- `min_args: usize` - Minimum number of arguments.
- `max_args: Option<usize>` - Maximum number of arguments (None = unbounded).
- `func: ExtensionFn` - The implementation: receives pre-evaluated args, returns a value.



## fel_core::extensions::types::FelType

*Enum*

FEL type identifier used in structured catalog entries.

**Variants:**
- `String` - String type.
- `Number` - Number type.
- `Boolean` - Boolean type.
- `Date` - Date type (ISO 8601 date).
- `DateTime` - DateTime type (ISO 8601 dateTime).
- `Time` - Time type (HH:MM:SS).
- `Money` - Money type ({amount, currency}).
- `Array` - Array type (`array<T>`).
- `Any` - Any type (accepts or returns multiple types).
- `Null` - Null type.

**Methods:**

- `fn as_str(self: Self) -> &'static str` - Wire name used in the JSON schema.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::extensions::types::Package

*Enum*

Host-package classification for a built-in.

Used by tooling (linters, IDE autocomplete) to filter the visible builtin
set per host. `Universal` builtins are reachable from any host;
`Formspec` builtins require formspec-shaped data (MIP queries, repeat
groups, instances, locale) and are no-ops against [`crate::MapEnvironment`].

**Variants:**
- `Universal` - Available to every host — pure language semantics.
- `Formspec` - Requires formspec-shaped data: MIP queries, repeat groups, instances, locale.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::extensions::types::Parameter

*Struct*

One parameter in a built-in function signature.

**Fields:**
- `name: &'static str` - Parameter name.
- `fel_type: FelType` - FEL type of the parameter.
- `description: Option<&'static str>` - Human-readable description of the parameter.
- `required: bool` - Whether the parameter is required (default true).
- `variadic: bool` - Whether the parameter is variadic — must be last (default false).
- `allowed_values: Option<&'static [&'static str]>` - Closed set of allowed literal values (schema `enum` field).

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`

---

## Source: fel_core/interpolation.md

**fel_core > interpolation**

# Module: interpolation

## Contents

**Functions**

- [`expr_is_interpolation_static_literal`](#expr_is_interpolation_static_literal) - True when the AST is only literals and unary `not`/`!`/`-` on such (locale §3.3.1).
- [`expr_references_instance_data`](#expr_references_instance_data) - True when the AST reads instance data: a `$field`, an `@context`, or a repeat navigation call

---

## fel_core::interpolation::expr_is_interpolation_static_literal

*Function*

True when the AST is only literals and unary `not`/`!`/`-` on such (locale §3.3.1).

```rust
fn expr_is_interpolation_static_literal(expr: &crate::ast::Expr) -> bool
```



## fel_core::interpolation::expr_references_instance_data

*Function*

True when the AST reads instance data: a `$field`, an `@context`, or a repeat navigation call
(locale §3.3.1 rule 3a).

The rule keeps a `null` result literal only for an expression that reads none — an author's typo or a
broken operator sequence — so that a missing `$field` still renders as empty text. Navigation across
rows belongs on the reading side: `{{prev().total}}` is null on the first row for a good reason, and a
respondent should read an empty space there, not the template.

```rust
fn expr_references_instance_data(expr: &crate::ast::Expr) -> bool
```

---

## Source: fel_core/iso_duration.md

**fel_core > iso_duration**

# Module: iso_duration

## Contents

**Enums**

- [`IsoDurationParse`](#isodurationparse) - Outcome of parsing an ISO 8601 duration for FEL.

**Functions**

- [`parse_iso8601_duration`](#parse_iso8601_duration) - Parse an ISO 8601 duration; distinguishes invalid input from out-of-range totals.
- [`parse_iso8601_duration_ms`](#parse_iso8601_duration_ms) - Parse an ISO 8601 duration to whole milliseconds.

---

## fel_core::iso_duration::IsoDurationParse

*Enum*

Outcome of parsing an ISO 8601 duration for FEL.

**Variants:**
- `Milliseconds(i64)` - Whole milliseconds (FEL `number`).
- `Invalid` - Empty input, missing `P`, unsupported shape, or a numeric component that does not fit `i128`.
- `OutOfRange` - Total milliseconds do not fit in `i64`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::iso_duration::parse_iso8601_duration

*Function*

Parse an ISO 8601 duration; distinguishes invalid input from out-of-range totals.

```rust
fn parse_iso8601_duration(input: &str) -> IsoDurationParse
```



## fel_core::iso_duration::parse_iso8601_duration_ms

*Function*

Parse an ISO 8601 duration to whole milliseconds.

Returns `None` on invalid input or if the result does not fit `i64`.

```rust
fn parse_iso8601_duration_ms(input: &str) -> Option<i64>
```

---

## Source: fel_core/lexer.md

**fel_core > lexer**

# Module: lexer

## Contents

**Structs**

- [`Lexer`](#lexer) - Character-based lexer over a FEL expression string.
- [`PositionedToken`](#positionedtoken) - One lexeme from [`tokenize`] for host bindings and tooling (stable type names + source span).
- [`Span`](#span) - Span in the original source, in Unicode scalar (char) indices: inclusive start, exclusive end.
- [`SpannedToken`](#spannedtoken) - A [`Token`] with its [`Span`].

**Enums**

- [`Token`](#token) - Lexical token for FEL source (literals, keywords, operators, punctuation).

**Functions**

- [`is_valid_fel_identifier`](#is_valid_fel_identifier) - Returns `true` if `s` is a valid FEL identifier: `[a-zA-Z_][a-zA-Z0-9_]*` and not a reserved keyword.
- [`sanitize_fel_identifier`](#sanitize_fel_identifier) - Sanitizes a string into a valid FEL identifier.
- [`tokenize`](#tokenize) - Tokenizes FEL source into [`PositionedToken`]s (lexical analysis only; no parse).
- [`tokenize_to_json_value`](#tokenize_to_json_value) - FEL lexer tokens as JSON for host bindings (default `camelCase`).
- [`tokenize_to_json_value_styled`](#tokenize_to_json_value_styled) - FEL lexer tokens as JSON with configurable key style.

---

## fel_core::lexer::Lexer

*Struct*

Character-based lexer over a FEL expression string.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(input: &'a str) -> Self` - Create a lexer for `input` (no allocation beyond char buffer).
- `fn tokenize(self: & mut Self) -> Result<Vec<SpannedToken>, ParseError>` - Consume the entire input and return all tokens, ending with [`Token::Eof`].



## fel_core::lexer::PositionedToken

*Struct*

One lexeme from [`tokenize`] for host bindings and tooling (stable type names + source span).

**Fields:**
- `token_type: String` - Logical token kind (e.g. `NumberLiteral`, `Identifier`).
- `text: String` - Lexeme text from the source.
- `start: usize` - Start offset in Unicode scalar indices.
- `end: usize` - End offset (exclusive) in Unicode scalar indices.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::lexer::Span

*Struct*

Span in the original source, in Unicode scalar (char) indices: inclusive start, exclusive end.

**Fields:**
- `start: usize` - Start offset.
- `end: usize` - End offset (exclusive).

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## fel_core::lexer::SpannedToken

*Struct*

A [`Token`] with its [`Span`].

**Fields:**
- `token: Token` - Classified token.
- `span: Span` - Position in source.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## fel_core::lexer::Token

*Enum*

Lexical token for FEL source (literals, keywords, operators, punctuation).

**Variants:**
- `Number(rust_decimal::Decimal)` - Decimal number literal.
- `StringLit(String)` - String literal (content without surrounding quotes).
- `True` - Boolean `true`.
- `False` - Boolean `false`.
- `Null` - `null` literal.
- `DateLiteral(String)` - Date literal (`@YYYY-MM-DD`).
- `DateTimeLiteral(String)` - Date-time literal (`@YYYY-MM-DDTHH:MM:SS`).
- `Identifier(String)` - Unclassified name or function identifier.
- `Let` - `let` keyword.
- `In` - `in` keyword (let binding body delimiter).
- `If` - `if` keyword.
- `Then` - `then` keyword.
- `Else` - `else` keyword.
- `And` - `and` keyword.
- `Or` - `or` keyword.
- `Not` - `not` keyword.
- `Bang` - `!` prefix (not followed by `=`). Semantically identical to `Not`
- `Plus` - `+` addition.
- `Minus` - `-` subtraction / negation.
- `Star` - `*` multiplication.
- `Slash` - `/` division.
- `Percent` - `%` modulo.
- `Ampersand` - `&` string concatenation.
- `Eq` - `=` or `==` equality.
- `NotEq` - `!=` inequality.
- `Lt` - `<` less-than.
- `Gt` - `>` greater-than.
- `LtEq` - `<=` less-than-or-equal.
- `GtEq` - `>=` greater-than-or-equal.
- `DoubleQuestion` - `??` null-coalescing operator.
- `Question` - `?` conditional (ternary) operator.
- `LParen` - `(` open parenthesis.
- `RParen` - `)` close parenthesis.
- `LBracket` - `[` open bracket.
- `RBracket` - `]` close bracket.
- `LBrace` - `{` open brace.
- `RBrace` - `}` close brace.
- `Comma` - `,` comma separator.
- `Dot` - `.` member-access dot.
- `Colon` - `:` key-value colon.
- `Dollar` - `$` field reference prefix.
- `At` - `@` context reference prefix.
- `Eof` - End-of-input sentinel.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::lexer::is_valid_fel_identifier

*Function*

Returns `true` if `s` is a valid FEL identifier: `[a-zA-Z_][a-zA-Z0-9_]*` and not a reserved keyword.

```rust
fn is_valid_fel_identifier(s: &str) -> bool
```



## fel_core::lexer::sanitize_fel_identifier

*Function*

Sanitizes a string into a valid FEL identifier.

- Strips characters that aren't ASCII alphanumeric or underscore.
- Prepends `_` if the result starts with a digit.
- Appends `_` if the result is a reserved keyword.
- Returns `"_"` for an empty or all-invalid input.

```rust
fn sanitize_fel_identifier(s: &str) -> String
```



## fel_core::lexer::tokenize

*Function*

Tokenizes FEL source into [`PositionedToken`]s (lexical analysis only; no parse).

```rust
fn tokenize(input: &str) -> Result<Vec<PositionedToken>, String>
```



## fel_core::lexer::tokenize_to_json_value

*Function*

FEL lexer tokens as JSON for host bindings (default `camelCase`).

```rust
fn tokenize_to_json_value(input: &str) -> Result<serde_json::Value, String>
```



## fel_core::lexer::tokenize_to_json_value_styled

*Function*

FEL lexer tokens as JSON with configurable key style.

```rust
fn tokenize_to_json_value_styled(input: &str, style: crate::wire_style::JsonWireStyle) -> Result<serde_json::Value, String>
```

---

## Source: fel_core/lexer/Lexer.md

**fel_core > lexer > Lexer**

# Module: lexer::Lexer

## Contents

**Functions**

- [`tokenize`](#tokenize) - Consume the entire input and return all tokens, ending with [`Token::Eof`].

---

## fel_core::lexer::Lexer::tokenize

*Function*

Consume the entire input and return all tokens, ending with [`Token::Eof`].

```rust
fn tokenize(self: & mut Self) -> Result<Vec<SpannedToken>, ParseError>
```

---

## Source: fel_core/parser.md

**fel_core > parser**

# Module: parser

## Contents

**Structs**

- [`Parser`](#parser) - Recursive-descent parser over a [`SpannedToken`] stream (use [`parse`] to build from source).
- [`SourceSite`](#sourcesite) - A reference-bearing part of a parsed expression, with its UTF-8 byte range.

**Enums**

- [`SiteKind`](#sitekind) - Reference syntax the FEL parser located. Consumers decide which sites to act on.

**Functions**

- [`parse`](#parse) - Parse a FEL expression string into an AST.
- [`parse_with_sites`](#parse_with_sites) - Parse an expression and locate its reference-bearing syntax in the original text.

---

## fel_core::parser::Parser

*Struct*

Recursive-descent parser over a [`SpannedToken`] stream (use [`parse`] to build from source).



## fel_core::parser::SiteKind

*Enum*

Reference syntax the FEL parser located. Consumers decide which sites to act on.

**Variants:**
- `Field{ path: String }` - `$name.path` or `($name).path`: the range covers the entire reference.
- `ContextName{ name: String }` - The name after `@` in a context reference that has no string argument.
- `ContextArgument{ context: String, value: String }` - The quoted argument of `@name('value')`; the range covers the quotes.
- `ContextTail{ context: String, path: String }` - The dotted tail after a context reference, as in `@current.a.b`.
- `FirstStringArgument{ function: String, value: String }` - A string literal that is a function's whole first argument; the range covers the quotes.
- `RowKey{ rows: String, key: String }` - The key path of a keyed row lookup `$rows[key = value]`.
- `RowTail{ rows: String, prefix: String, tail: String }` - The postfix path on a selected row, as in `$rows[id = 1].name`.
- `UnboundName{ name: String }` - A bare name no enclosing `let` binds, as in `amount > 0`; the field read is `$amount`.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::parser::SourceSite

*Struct*

A reference-bearing part of a parsed expression, with its UTF-8 byte range.

**Fields:**
- `bytes: std::ops::Range<usize>` - Half-open range into the original input, excluding surrounding trivia.
- `kind: SiteKind` - Syntax and decoded value at this location.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::parser::parse

*Function*

Parse a FEL expression string into an AST.

```rust
fn parse(input: &str) -> Result<Expr, crate::error::Error>
```



## fel_core::parser::parse_with_sites

*Function*

Parse an expression and locate its reference-bearing syntax in the original text.

Ranges are UTF-8 byte offsets into `input`; sites come in source order and never overlap.
A `$name` or bare name bound by an enclosing `let` is a local, not a field, and yields no
site; any other bare name is a [`SiteKind::UnboundName`]. A parse error returns no sites.

# Errors

Returns the same lexer or parser error as [`parse`].

```rust
fn parse_with_sites(input: &str) -> Result<(Expr, Vec<SourceSite>), crate::error::Error>
```

---

## Source: fel_core/printer.md

**fel_core > printer**

# Module: printer

## Contents

**Functions**

- [`print_expr`](#print_expr) - Print a FEL expression AST back to a source string.

---

## fel_core::printer::print_expr

*Function*

Print a FEL expression AST back to a source string.

```rust
fn print_expr(expr: &Expr) -> String
```

---

## Source: fel_core/trace.md

**fel_core > trace**

# Module: trace

## Contents

**Structs**

- [`Trace`](#trace) - An ordered record of everything the evaluator emitted during one run.

**Enums**

- [`TraceStep`](#tracestep) - A single recorded event during FEL evaluation.

---

## fel_core::trace::Trace

*Struct*

An ordered record of everything the evaluator emitted during one run.

Steps are appended in evaluation order. A consumer (linter, MCP tool,
error-explainer) can render the sequence top-to-bottom to reconstruct
*why* the expression produced its result.

**Fields:**
- `steps: Vec<TraceStep>` - Steps in evaluation order.

**Methods:**

- `fn new() -> Self` - Create an empty trace.
- `fn push(self: & mut Self, step: TraceStep)` - Append a step.
- `fn len(self: &Self) -> usize` - Number of recorded steps.
- `fn is_empty(self: &Self) -> bool` - True when no steps have been recorded.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private230::Result<<__S as >::Ok, <__S as >::Error>`



## fel_core::trace::TraceStep

*Enum*

A single recorded event during FEL evaluation.

The variant set is intentionally narrow: only events that help explain
*why* an expression produced its result. Non-covered AST nodes omit steps
rather than emitting noise — correctness over completeness.

**Variants:**
- `FieldResolved{ path: String, value: serde_json::Value }` - A `$field` reference was resolved against the environment.
- `FunctionCalled{ name: String, args: Vec<serde_json::Value>, result: serde_json::Value }` - A function call completed and returned a value.
- `BinaryOp{ op: String, lhs: serde_json::Value, rhs: serde_json::Value, result: serde_json::Value }` - A binary operator produced a result from two operand values.
- `IfBranch{ condition_value: serde_json::Value, branch_taken: &'static str }` - A conditional (`if(...)` call or `if-then-else` / ternary) selected a branch.
- `ShortCircuit{ op: String, reason: String }` - A logical operator short-circuited; the right-hand side was not evaluated.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private230::Result<<__S as >::Ok, <__S as >::Error>`

---

## Source: fel_core/types.md

**fel_core > types**

# Module: types

## Contents

**Structs**

- [`CurrencyCode`](#currencycode) - ISO 4217 alphabetic currency code (three ASCII letters), normalized to uppercase.
- [`Money`](#money) - Monetary value with ISO currency code.

**Enums**

- [`Date`](#date) - Calendar date or date-time (no timezone model; used by date functions).
- [`Value`](#value) - Runtime value for FEL evaluation (mirrors JSON + dates + money).

**Functions**

- [`date_add_days`](#date_add_days) - Add days to a date; `None` when the result's year does not fit a [`Date`].
- [`format_number`](#format_number) - Format a Decimal: strip trailing zeros, show as integer when possible.
- [`parse_date_literal`](#parse_date_literal) - Parse "@YYYY-MM-DD" into Date.
- [`parse_datetime_literal`](#parse_datetime_literal) - Parse "@YYYY-MM-DDTHH:MM\[:SS\]..." into Date.
- [`value_size_estimate`](#value_size_estimate) - Best-effort estimate of the heap footprint of a [`Value`] in bytes.

---

## fel_core::types::CurrencyCode

*Struct*

ISO 4217 alphabetic currency code (three ASCII letters), normalized to uppercase.

**Tuple Struct**: `()`

**Methods:**

- `fn parse(s: &str) -> Option<Self>` - Parses a three-letter ISO code; accepts any casing.
- `fn as_str(self: &Self) -> &str` - Uppercase ISO code slice (e.g. `USD`).

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::types::Date

*Enum*

Calendar date or date-time (no timezone model; used by date functions).

**Variants:**
- `Date{ year: i32, month: u32, day: u32 }` - Calendar date (year, month, day).
- `DateTime{ year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32 }` - Date with time of day (no timezone).

**Methods:**

- `fn year(self: &Self) -> i32` - Calendar year component.
- `fn month(self: &Self) -> u32` - Month 1–12.
- `fn day(self: &Self) -> u32` - Day of month.
- `fn to_naive_date(self: &Self) -> (i32, u32, u32)` - `(year, month, day)` tuple.
- `fn ordinal_days(self: &Self) -> i64` - Days since epoch (1970-01-01) for ordering.
- `fn ordinal(self: &Self) -> i64` - Full ordinal including time (seconds from epoch) for DateTime ordering.
- `fn format_iso(self: &Self) -> String` - `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SS` (no timezone suffix).

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::types::Money

*Struct*

Monetary value with ISO currency code.

**Fields:**
- `amount: rust_decimal::Decimal` - Decimal amount (base-10).
- `currency: CurrencyCode` - ISO 4217 currency code (e.g. `USD`).

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::types::Value

*Enum*

Runtime value for FEL evaluation (mirrors JSON + dates + money).

**Variants:**
- `Null` - Null / absent value.
- `Boolean(bool)` - Boolean (`true` or `false`).
- `Number(rust_decimal::Decimal)` - Numeric value (high-precision decimal, rust_decimal 96-bit mantissa).
- `String(String)` - UTF-8 string value.
- `Date(Date)` - Calendar date or date-time value.
- `Array(Vec<Value>)` - Ordered list of values.
- `Object(indexmap::IndexMap<String, Value>)` - Key-value map (insertion order preserved; efficient keyed lookup).
- `Money(Money)` - Monetary amount with ISO currency code.

**Methods:**

- `fn type_name(self: &Self) -> &'static str` - Lowercase FEL type name for error messages.
- `fn is_null(self: &Self) -> bool` - True only for [`Value::Null`].
- `fn is_truthy(self: &Self) -> bool` - Loose truth test (not FEL `and`/`or` typing — used by some builtins).
- `fn as_number(self: &Self) -> Option<Decimal>` - Extract number or `None`.
- `fn as_string(self: &Self) -> Option<&str>` - Borrow string or `None`.
- `fn as_bool(self: &Self) -> Option<bool>` - Extract boolean or `None`.
- `fn as_date(self: &Self) -> Option<&Date>` - Borrow date/datetime or `None`.
- `fn as_array(self: &Self) -> Option<&Vec<Value>>` - Borrow array or `None`.
- `fn as_money(self: &Self) -> Option<&Money>` - Borrow money or `None`.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fel_core::types::date_add_days

*Function*

Add days to a date; `None` when the result's year does not fit a [`Date`].

```rust
fn date_add_days(d: &Date, n: i64) -> Option<Date>
```



## fel_core::types::format_number

*Function*

Format a Decimal: strip trailing zeros, show as integer when possible.

```rust
fn format_number(n: rust_decimal::Decimal) -> String
```



## fel_core::types::parse_date_literal

*Function*

Parse "@YYYY-MM-DD" into Date.

Stable public API — consumed by `formspec-py` and `formspec-eval`.

```rust
fn parse_date_literal(s: &str) -> Option<Date>
```



## fel_core::types::parse_datetime_literal

*Function*

Parse "@YYYY-MM-DDTHH:MM\[:SS\]..." into Date.

Seconds are optional (ISO 8601 `HH:MM`, as HTML `datetime-local` inputs
emit) and default to zero. A trailing UTC offset or fraction is ignored:
[`Date`] has no timezone model.

Stable public API — consumed by `formspec-py` and `formspec-eval`.

```rust
fn parse_datetime_literal(s: &str) -> Option<Date>
```



## fel_core::types::value_size_estimate

*Function*

Best-effort estimate of the heap footprint of a [`Value`] in bytes.

Returns an approximation intended for allocation-budget tracking, not exact
memory accounting. The estimate accounts for the value's direct heap payload
(string length, array element counts, object entry counts) plus a small
per-element overhead estimate.

```rust
fn value_size_estimate(val: &Value) -> u64
```

---

## Source: fel_core/types/CurrencyCode.md

**fel_core > types > CurrencyCode**

# Module: types::CurrencyCode

## Contents

**Functions**

- [`parse`](#parse) - Parses a three-letter ISO code; accepts any casing.

---

## fel_core::types::CurrencyCode::parse

*Function*

Parses a three-letter ISO code; accepts any casing.

```rust
fn parse(s: &str) -> Option<Self>
```

---

## Source: fel_core/types/Value.md

**fel_core > types > Value**

# Module: types::Value

## Contents

**Functions**

- [`type_name`](#type_name) - Lowercase FEL type name for error messages.

---

## fel_core::types::Value::type_name

*Function*

Lowercase FEL type name for error messages.

```rust
fn type_name(self: &Self) -> &'static str
```

---

## Source: fel_core/wire_style.md

**fel_core > wire_style**

# Module: wire_style

## Contents

**Enums**

- [`JsonWireStyle`](#jsonwirestyle) - JSON object key style for WASM (`camelCase`) vs Python (`snake_case`) bindings.

---

## fel_core::wire_style::JsonWireStyle

*Enum*

JSON object key style for WASM (`camelCase`) vs Python (`snake_case`) bindings.

**Variants:**
- `JsCamel` - JavaScript / `wasm-bindgen` (camelCase keys).
- `PythonSnake` - Python `formspec_rust` surface (snake_case keys).

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`

---
