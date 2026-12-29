// Rust guideline compliant 2026-02-21
#![allow(clippy::missing_docs_in_private_items)]
#[cfg(all(
    feature = "cldr-plural",
    not(all(target_arch = "wasm32", feature = "wasm-js-plural"))
))]
use intl_pluralrules::{PluralCategory, PluralRuleType, PluralRules};
use rust_decimal::Decimal;
#[cfg(all(
    feature = "cldr-plural",
    not(all(target_arch = "wasm32", feature = "wasm-js-plural"))
))]
use unic_langid::{LanguageIdentifier, langid};

use crate::ast::*;

// Decimal constants
pub(super) fn dec(n: i64) -> Decimal {
    Decimal::from(n)
}

/// Functions whose arguments are all eagerly evaluated and trace as
/// `FunctionCalled { args, result }` steps.
///
/// Each name here must denote a **pure** builtin (no observable side effects and no environment
/// mutation). Tracing memoizes evaluated arguments for one eager builtin call; impure functions
/// must never be whitelisted without revisiting trace semantics.
///
/// Lazy / short-circuiting functions (`if`,
/// `coalesce`, `countWhere`, `every`, `some`, `sumWhere`, `avgWhere`, etc.)
/// are deliberately absent — they explain themselves via [`TraceStep::IfBranch`]
/// or future dedicated step kinds.
pub(super) fn is_eager_traceable_function(name: &str) -> bool {
    matches!(
        name,
        "sum"
            | "count"
            | "avg"
            | "min"
            | "max"
            | "length"
            | "contains"
            | "startsWith"
            | "endsWith"
            | "substring"
            | "replace"
            | "upper"
            | "lower"
            | "trim"
            | "matches"
            | "format"
            | "round"
            | "floor"
            | "ceil"
            | "abs"
            | "power"
            | "empty"
            | "present"
            | "selected"
            | "isNumber"
            | "isString"
    )
}

/// Source-style symbol for a binary operator, used in trace output.
pub(super) fn binary_op_symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::Mod => "%",
        BinaryOp::Concat => "&",
        BinaryOp::Eq => "==",
        BinaryOp::NotEq => "!=",
        BinaryOp::Lt => "<",
        BinaryOp::Gt => ">",
        BinaryOp::LtEq => "<=",
        BinaryOp::GtEq => ">=",
        BinaryOp::And => "and",
        BinaryOp::Or => "or",
    }
}

/// Render a `$foo.bar[2].baz` style path (sans leading `$`) for trace output.
///
/// Static dependency paths use [`crate::ast::PathSegment::append_to_path`] instead; keep rules aligned.
pub(super) fn render_field_path(name: Option<&str>, path: &[PathSegment]) -> String {
    let mut out = String::new();
    if let Some(n) = name {
        out.push_str(n);
    }
    for seg in path {
        match seg {
            PathSegment::Dot(part) => {
                if !out.is_empty() {
                    out.push('.');
                }
                out.push_str(part);
            }
            PathSegment::Index(idx) => {
                out.push_str(&format!("[{idx}]"));
            }
            PathSegment::Wildcard => {
                out.push_str("[*]");
            }
        }
    }
    out
}

fn append_field_path_segments(segs: &mut Vec<String>, path: &[PathSegment]) {
    for seg in path {
        match seg {
            PathSegment::Dot(n) => segs.push(n.clone()),
            PathSegment::Index(idx) => {
                if let Some(last) = segs.last_mut() {
                    last.push_str(&format!("[{idx}]"));
                }
            }
            PathSegment::Wildcard => {
                if let Some(last) = segs.last_mut() {
                    last.push_str("[*]");
                }
            }
        }
    }
}

pub(super) fn extract_field_path(expr: &Expr) -> Vec<String> {
    match expr {
        Expr::FieldRef { name, path } => {
            let mut segs = Vec::new();
            if let Some(n) = name {
                segs.push(n.clone());
            }
            append_field_path_segments(&mut segs, path);
            segs
        }
        Expr::VarRef { name, path } => {
            let mut segs = vec![name.clone()];
            append_field_path_segments(&mut segs, path);
            segs
        }
        _ => Vec::new(),
    }
}

pub(super) fn parse_time_str(s: &str) -> Option<(i64, i64, i64)> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let h: i64 = parts[0].parse().ok()?;
    let m: i64 = parts[1].parse().ok()?;
    let s: i64 = parts[2].parse().ok()?;
    // Clock-time range validation per spec: 0–23 hours, 0–59 minutes,
    // 0–59 seconds. Without this guard, callers (e.g. fn_time_diff)
    // perform `h * 3600 + m * 60 + s` arithmetic that overflows i64
    // for huge inputs (regression: fuzz/artifacts/fel_pipeline/
    // crash-d1e6a104ac22b01be566ce9b1ab70bcf6b9f296d —
    // `timeDiff('18888888888888883:00:-0', '14:330:0')` panicked on
    // `18888888888888883 * 3600` overflow).
    if !(0..24).contains(&h) || !(0..60).contains(&m) || !(0..60).contains(&s) {
        return None;
    }
    Some((h, m, s))
}

#[cfg(all(
    feature = "cldr-plural",
    not(all(target_arch = "wasm32", feature = "wasm-js-plural"))
))]
#[inline]
fn en_plural_rules_langid() -> LanguageIdentifier {
    langid!("en")
}

/// BCP 47 tag for plural rules: empty host locale behaves like `en` (prior hand-rolled default).
#[cfg(all(
    feature = "cldr-plural",
    not(all(target_arch = "wasm32", feature = "wasm-js-plural"))
))]
fn language_id_for_plural_rules(locale_str: &str) -> LanguageIdentifier {
    let s = locale_str.trim();
    if s.is_empty() {
        return en_plural_rules_langid();
    }
    s.parse().unwrap_or_else(|_| en_plural_rules_langid())
}

/// Cardinal plural category string for FEL, using CLDR data from `intl_pluralrules`.
///
/// Unknown or unsupported locales fall back to English cardinal rules.
#[cfg(all(
    feature = "cldr-plural",
    not(all(target_arch = "wasm32", feature = "wasm-js-plural"))
))]
pub(super) fn fel_cardinal_plural_category(locale_str: &str, n: i64) -> Option<&'static str> {
    let langid = language_id_for_plural_rules(locale_str);
    let rules = PluralRules::create(langid, PluralRuleType::CARDINAL)
        .or_else(|_| PluralRules::create(en_plural_rules_langid(), PluralRuleType::CARDINAL));
    let pr = rules.ok()?;
    let cat = pr.select(n).ok()?;
    Some(plural_category_fel_name(cat))
}

#[cfg(all(
    feature = "cldr-plural",
    not(all(target_arch = "wasm32", feature = "wasm-js-plural"))
))]
fn plural_category_fel_name(cat: PluralCategory) -> &'static str {
    match cat {
        PluralCategory::ZERO => "zero",
        PluralCategory::ONE => "one",
        PluralCategory::TWO => "two",
        PluralCategory::FEW => "few",
        PluralCategory::MANY => "many",
        PluralCategory::OTHER => "other",
    }
}

/// Fallback English cardinal rules when neither `cldr-plural` nor `wasm-js-plural` is enabled.
#[cfg(all(
    not(feature = "cldr-plural"),
    not(all(target_arch = "wasm32", feature = "wasm-js-plural"))
))]
pub(super) fn fel_cardinal_plural_category(_locale_str: &str, n: i64) -> Option<&'static str> {
    Some(if n.unsigned_abs() == 1 {
        "one"
    } else {
        "other"
    })
}

/// Cardinal plural category string for FEL on `wasm32`, delegating to host `Intl.PluralRules`.
///
/// Preserves exact-tag matching parity with native `intl_pluralrules`: when `Intl.PluralRules`
/// falls back to a different tag (e.g., stripping a region subtag not carrying distinct CLDR
/// plural rules) or rejects an invalid tag, English cardinal rules apply.
#[cfg(all(target_arch = "wasm32", feature = "wasm-js-plural"))]
pub(super) fn fel_cardinal_plural_category(locale_str: &str, n: i64) -> Option<&'static str> {
    wasm_plural::select_cardinal(locale_str, n)
}

#[cfg(all(target_arch = "wasm32", feature = "wasm-js-plural"))]
mod wasm_plural {
    use wasm_bindgen::prelude::*;

    /// Maximum integer represented exactly in IEEE-754 `f64` (`2^53`).
    const MAX_EXACT_F64_INT: u64 = 1u64 << 53;

    /// Modulo preserving CLDR cardinal integer rules (`n % 100` and `n % 1_000_000`) for values above `2^53`.
    const CLDR_CARDINAL_MODULUS: i64 = 1_000_000;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = Intl, js_name = PluralRules)]
        type JsPluralRules;

        #[wasm_bindgen(catch, constructor, js_namespace = Intl, js_class = "PluralRules")]
        fn new(locale: &str) -> Result<JsPluralRules, JsValue>;

        #[wasm_bindgen(method)]
        fn select(this: &JsPluralRules, value: f64) -> String;

        #[wasm_bindgen(method, js_name = resolvedOptions)]
        fn resolved_options(this: &JsPluralRules) -> JsPluralRulesResolvedOptions;

        type JsPluralRulesResolvedOptions;

        #[wasm_bindgen(method, getter)]
        fn locale(this: &JsPluralRulesResolvedOptions) -> String;
    }

    fn english_cardinal(n: i64) -> &'static str {
        if n.unsigned_abs() == 1 {
            "one"
        } else {
            "other"
        }
    }

    fn plural_select_number(n: i64) -> f64 {
        if n.unsigned_abs() <= MAX_EXACT_F64_INT {
            n as f64
        } else {
            let reduced = n % CLDR_CARDINAL_MODULUS;
            if reduced == 0 {
                CLDR_CARDINAL_MODULUS as f64
            } else {
                reduced as f64
            }
        }
    }

    pub(super) fn select_cardinal(locale_str: &str, n: i64) -> Option<&'static str> {
        let trimmed = locale_str.trim();
        if trimmed.is_empty() {
            return Some(english_cardinal(n));
        }
        let normalized = if trimmed.contains('_') {
            std::borrow::Cow::Owned(trimmed.replace('_', "-"))
        } else {
            std::borrow::Cow::Borrowed(trimmed)
        };
        let Ok(pr) = JsPluralRules::new(&normalized) else {
            return Some(english_cardinal(n));
        };
        if !pr
            .resolved_options()
            .locale()
            .eq_ignore_ascii_case(&normalized)
        {
            return Some(english_cardinal(n));
        }
        let category = match pr.select(plural_select_number(n)).as_str() {
            "zero" => "zero",
            "one" => "one",
            "two" => "two",
            "few" => "few",
            "many" => "many",
            _ => "other",
        };
        Some(category)
    }
}
