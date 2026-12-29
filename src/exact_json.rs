//! JSON values with exact numeric tokens and no object-shaped numeric markers.
//!
//! Serde owns JSON syntax and escaping. This type keeps validated numeric text
//! until decimal arithmetic or serialization, without changing serde_json's
//! feature behavior for other crates. Use text input to retain original digits;
//! conversion from an already parsed serde_json value cannot recover lost digits.

use rust_decimal::{Decimal, prelude::ToPrimitive};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;
use std::{fmt, ops, str::FromStr};

/// An insertion-ordered JSON object.
pub type Map<K, V> = indexmap::IndexMap<K, V>;

/// A validated JSON number, retaining its original decimal digits.
#[derive(Clone, Debug)]
pub struct Number(Box<RawValue>);

impl Number {
    /// The original JSON number token.
    pub fn as_str(&self) -> &str {
        self.0.get()
    }

    /// An exact decimal, or `None` outside the evaluator's precision and range.
    pub fn as_decimal(&self) -> Option<Decimal> {
        let text = self.as_str();
        let (base, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
        let negative = base.starts_with('-');
        let fractional = base
            .split_once('.')
            .map_or(0, |(_, fraction)| fraction.len());
        let digits: String = base.chars().filter(char::is_ascii_digit).collect();
        let significant = digits.trim_start_matches('0');
        // Zero is representable regardless of its exponent spelling.
        if significant.is_empty() {
            return Some(Decimal::ZERO);
        }
        let coefficient = significant.trim_end_matches('0');
        if coefficient.len() > 29 {
            return None;
        }
        let power = exponent
            .parse::<i64>()
            .ok()?
            .checked_sub(i64::try_from(fractional).ok()?)?
            .checked_add(i64::try_from(significant.len() - coefficient.len()).ok()?)?;
        // Bound expansion before allocating. Decimal supports 96-bit coefficients and scale <= 28.
        let normalized = if power >= 0 {
            if power > 29 || coefficient.len() + power as usize > 29 {
                return None;
            }
            format!("{}{}", coefficient, "0".repeat(power as usize))
        } else {
            let scale = power.checked_neg()?;
            if scale > 28 {
                return None;
            }
            let scale = scale as usize;
            if scale >= coefficient.len() {
                format!("0.{}{}", "0".repeat(scale - coefficient.len()), coefficient)
            } else {
                let split = coefficient.len() - scale;
                format!("{}.{}", &coefficient[..split], &coefficient[split..])
            }
        };
        let signed = if negative {
            format!("-{normalized}")
        } else {
            normalized
        };
        Decimal::from_str_exact(&signed).ok()
    }

    /// An exact signed integer when it fits in i64.
    pub fn as_i64(&self) -> Option<i64> {
        self.as_decimal().filter(|v| v.fract().is_zero())?.to_i64()
    }
    /// An exact unsigned integer when it fits in u64.
    pub fn as_u64(&self) -> Option<u64> {
        self.as_decimal().filter(|v| v.fract().is_zero())?.to_u64()
    }
    /// A finite binary floating-point approximation for display or legacy callers.
    pub fn as_f64(&self) -> Option<f64> {
        self.as_str().parse::<f64>().ok().filter(|v| v.is_finite())
    }
    /// Whether this number is an i64.
    pub fn is_i64(&self) -> bool {
        self.as_i64().is_some()
    }
    /// Whether this number is a u64.
    pub fn is_u64(&self) -> bool {
        self.as_u64().is_some()
    }
}

impl FromStr for Number {
    type Err = serde_json::Error;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let raw: Box<RawValue> = serde_json::from_str(text)?;
        if !matches!(raw.get().as_bytes().first(), Some(b'-' | b'0'..=b'9')) {
            return Err(<serde_json::Error as serde::de::Error>::custom(
                "expected a JSON number",
            ));
        }
        Ok(Self(raw))
    }
}
impl From<Decimal> for Number {
    fn from(value: Decimal) -> Self {
        value
            .normalize()
            .to_string()
            .parse()
            .expect("Decimal emits a valid JSON number")
    }
}
impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        match (self.as_decimal(), other.as_decimal()) {
            (Some(a), Some(b)) => a == b,
            _ => self.as_str() == other.as_str(),
        }
    }
}
impl Eq for Number {}
impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
impl Serialize for Number {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

/// JSON's six value kinds; a number is never an ordinary object or string.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Value {
    /// JSON null.
    #[default]
    Null,
    /// JSON boolean.
    Bool(bool),
    /// An exact JSON number.
    Number(Number),
    /// JSON string.
    String(String),
    /// JSON array.
    Array(Vec<Value>),
    /// JSON object, including objects that resemble implementation markers.
    Object(Map<String, Value>),
}

impl Value {
    /// A named object member.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_object()?.get(key)
    }
    /// A mutable named object member.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.as_object_mut()?.get_mut(key)
    }
    /// The object members, if this is an object.
    pub fn as_object(&self) -> Option<&Map<String, Value>> {
        if let Self::Object(v) = self {
            Some(v)
        } else {
            None
        }
    }
    /// The mutable object members, if this is an object.
    pub fn as_object_mut(&mut self) -> Option<&mut Map<String, Value>> {
        if let Self::Object(v) = self {
            Some(v)
        } else {
            None
        }
    }
    /// The array elements, if this is an array.
    pub fn as_array(&self) -> Option<&Vec<Value>> {
        if let Self::Array(v) = self {
            Some(v)
        } else {
            None
        }
    }
    /// The mutable array elements, if this is an array.
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Value>> {
        if let Self::Array(v) = self {
            Some(v)
        } else {
            None
        }
    }
    /// The string contents, if this is a string.
    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(v) = self {
            Some(v)
        } else {
            None
        }
    }
    /// The boolean, if this is a boolean.
    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    /// The exact decimal, if supported by the evaluator.
    pub fn as_decimal(&self) -> Option<Decimal> {
        if let Self::Number(v) = self {
            v.as_decimal()
        } else {
            None
        }
    }
    /// An exact signed integer, if available.
    pub fn as_i64(&self) -> Option<i64> {
        if let Self::Number(v) = self {
            v.as_i64()
        } else {
            None
        }
    }
    /// An exact unsigned integer, if available.
    pub fn as_u64(&self) -> Option<u64> {
        if let Self::Number(v) = self {
            v.as_u64()
        } else {
            None
        }
    }
    /// A finite binary approximation, if this is a number.
    pub fn as_f64(&self) -> Option<f64> {
        if let Self::Number(v) = self {
            v.as_f64()
        } else {
            None
        }
    }
    /// Whether this is null.
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }
    /// Whether this is an object.
    pub fn is_object(&self) -> bool {
        matches!(self, Self::Object(_))
    }
    /// Whether this is an array.
    pub fn is_array(&self) -> bool {
        matches!(self, Self::Array(_))
    }
    /// Whether this is a string.
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }
    /// Whether this is a number.
    pub fn is_number(&self) -> bool {
        matches!(self, Self::Number(_))
    }
    /// Whether this value fits a signed integer.
    pub fn is_i64(&self) -> bool {
        self.as_i64().is_some()
    }
    /// Whether this value fits an unsigned integer.
    pub fn is_u64(&self) -> bool {
        self.as_u64().is_some()
    }
    /// Whether this is a boolean.
    pub fn is_boolean(&self) -> bool {
        matches!(self, Self::Bool(_))
    }
    /// Find a mutable value by RFC 6901 JSON Pointer.
    pub fn pointer_mut(&mut self, pointer: &str) -> Option<&mut Self> {
        if pointer.is_empty() {
            return Some(self);
        }
        if !pointer.starts_with('/') {
            return None;
        }
        pointer.split('/').skip(1).try_fold(self, |value, token| {
            let key = token.replace("~1", "/").replace("~0", "~");
            match value {
                Self::Object(map) => map.get_mut(&key),
                Self::Array(array)
                    if !key.starts_with('+') && (key == "0" || !key.starts_with('0')) =>
                {
                    array.get_mut(key.parse::<usize>().ok()?)
                }
                _ => None,
            }
        })
    }
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Null => serializer.serialize_unit(),
            Self::Bool(v) => v.serialize(serializer),
            Self::Number(v) => v.serialize(serializer),
            Self::String(v) => v.serialize(serializer),
            Self::Array(v) => v.serialize(serializer),
            Self::Object(v) => {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(Some(v.len()))?;
                for (key, value) in v {
                    map.serialize_entry(key, value)?;
                }
                map.end()
            }
        }
    }
}

/// Internal newtype-struct marker allowing [`from_value`] to deserialize
/// nested [`Value`] fields directly without round-tripping through
/// `serde_json::value::RawValue`.
const EXACT_VALUE_TOKEN: &str = "$fel_core::exact_json::Value";

/// Deserialize a [`Value`] while preserving exact numeric tokens.
///
/// When called through [`from_value`], deserialization uses an internal fast
/// path that accepts all RFC 8259 JSON objects (including objects whose first
/// key is `"$serde_json::private::RawValue"`). When called directly through
/// `serde_json::from_str`, deserialization delegates to `serde_json::value::RawValue`
/// to preserve exact digits without enabling `serde_json/arbitrary_precision`;
/// under `serde_json >= 1.0.156`, callers needing literal
/// `"$serde_json::private::RawValue"` keys inside typed structs should parse
/// with [`from_str`] and convert with [`from_value`].
impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ExactValueVisitor;

        impl<'de> serde::de::Visitor<'de> for ExactValueVisitor {
            type Value = Value;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any valid JSON value")
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Value, E> {
                from_str(text).map_err(E::custom)
            }

            fn visit_newtype_struct<D: Deserializer<'de>>(
                self,
                deserializer: D,
            ) -> Result<Value, D::Error> {
                let raw = Box::<RawValue>::deserialize(deserializer)?;
                from_str(raw.get()).map_err(serde::de::Error::custom)
            }
        }

        deserializer.deserialize_newtype_struct(EXACT_VALUE_TOKEN, ExactValueVisitor)
    }
}

/// Parse JSON, preserving exact number tokens and ordinary object identity.
///
/// Uses a single-pass RFC 8259 scanner that delegates leaf strings and numbers to
/// `serde_json` so object keys resembling internal `serde_json` raw-value markers
/// remain ordinary JSON objects even under `serde_json >= 1.0.156`.
///
/// # Errors
/// Rejects malformed JSON and container nesting reaching `serde_json`'s 128-level
/// recursion limit (accepts up to 127 nested arrays/objects, rejects 128+).
pub fn from_str(text: &str) -> Result<Value, serde_json::Error> {
    let mut parser = ExactJsonParser::new(text);
    let value = parser.parse_value(0)?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(json_err("trailing characters"));
    }
    Ok(value)
}

/// Matches `serde_json`'s default recursion limit (127 nested containers allowed;
/// the 128th nested array or object is rejected).
const MAX_JSON_DEPTH: usize = 128;

/// Construct a custom `serde_json::Error` from a static message.
fn json_err(message: &str) -> serde_json::Error {
    <serde_json::Error as serde::de::Error>::custom(message)
}

/// Single-pass RFC 8259 scanner preserving exact numeric tokens.
struct ExactJsonParser<'a> {
    /// Original UTF-8 JSON source text.
    text: &'a str,
    /// Raw byte view of `text`.
    bytes: &'a [u8],
    /// Current byte cursor into `bytes`.
    pos: usize,
}

impl<'a> ExactJsonParser<'a> {
    /// Create a parser positioned at the start of `text`.
    fn new(text: &'a str) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    /// Advance past RFC 8259 insignificant whitespace bytes.
    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    /// Inspect the next unread byte without consuming it.
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    /// Parse one JSON value at container nesting `depth`.
    fn parse_value(&mut self, depth: usize) -> Result<Value, serde_json::Error> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'"') => self.parse_string().map(Value::String),
            Some(b't') => self.expect_literal(b"true", Value::Bool(true)),
            Some(b'f') => self.expect_literal(b"false", Value::Bool(false)),
            Some(b'n') => self.expect_literal(b"null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.parse_number().map(Value::Number),
            _ => Err(json_err("expected a JSON value")),
        }
    }

    /// Match an exact keyword literal (`true`, `false`, or `null`).
    fn expect_literal(&mut self, literal: &[u8], value: Value) -> Result<Value, serde_json::Error> {
        if self.bytes[self.pos..].starts_with(literal) {
            self.pos += literal.len();
            Ok(value)
        } else {
            Err(json_err("invalid JSON literal"))
        }
    }

    /// Scan and unescape a JSON string literal via `serde_json`.
    fn parse_string(&mut self) -> Result<String, serde_json::Error> {
        let start = self.pos;
        if self.peek() != Some(b'"') {
            return Err(json_err("expected a JSON string"));
        }
        self.pos += 1;
        while let Some(&b) = self.bytes.get(self.pos) {
            match b {
                b'\\' => {
                    self.pos += 2;
                    if self.pos > self.bytes.len() {
                        return Err(json_err("unterminated JSON string escape"));
                    }
                }
                b'"' => {
                    self.pos += 1;
                    return serde_json::from_str(&self.text[start..self.pos]);
                }
                _ => self.pos += 1,
            }
        }
        Err(json_err("unterminated JSON string"))
    }

    /// Scan and validate an exact JSON number token.
    fn parse_number(&mut self) -> Result<Number, serde_json::Error> {
        let start = self.pos;
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
                self.pos += 1;
            } else {
                break;
            }
        }
        self.text[start..self.pos].parse()
    }

    /// Parse a JSON array at container nesting `next_depth`.
    fn parse_array(&mut self, next_depth: usize) -> Result<Value, serde_json::Error> {
        if next_depth >= MAX_JSON_DEPTH {
            return Err(json_err("JSON nesting limit exceeded"));
        }
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.parse_value(next_depth)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(json_err("expected ',' or ']' in JSON array")),
            }
        }
    }

    /// Parse a JSON object at container nesting `next_depth`.
    fn parse_object(&mut self, next_depth: usize) -> Result<Value, serde_json::Error> {
        if next_depth >= MAX_JSON_DEPTH {
            return Err(json_err("JSON nesting limit exceeded"));
        }
        self.pos += 1;
        let mut members = Map::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Value::Object(members));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(json_err("expected ':' after JSON object key"));
            }
            self.pos += 1;
            let value = self.parse_value(next_depth)?;
            members.insert(key, value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Value::Object(members));
                }
                _ => return Err(json_err("expected ',' or '}' in JSON object")),
            }
        }
    }
}

/// Convert an already parsed value, preserving only the digits it still contains.
impl From<serde_json::Value> for Value {
    fn from(value: serde_json::Value) -> Self {
        match value {
            serde_json::Value::Null => Self::Null,
            serde_json::Value::Bool(v) => Self::Bool(v),
            serde_json::Value::Number(v) => {
                Self::Number(v.to_string().parse().expect("serde emits valid numbers"))
            }
            serde_json::Value::String(v) => Self::String(v),
            serde_json::Value::Array(v) => Self::Array(v.into_iter().map(Self::from).collect()),
            serde_json::Value::Object(v) => {
                Self::Object(v.into_iter().map(|(k, v)| (k, Self::from(v))).collect())
            }
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&serde_json::to_string(self).map_err(|_| fmt::Error)?)
    }
}
impl ops::Index<&str> for Value {
    type Output = Value;
    fn index(&self, key: &str) -> &Self::Output {
        self.get(key).unwrap_or(&Value::Null)
    }
}
impl ops::Index<usize> for Value {
    type Output = Value;
    fn index(&self, key: usize) -> &Self::Output {
        self.as_array()
            .and_then(|v| v.get(key))
            .unwrap_or(&Value::Null)
    }
}
impl ops::Index<&String> for Value {
    type Output = Value;
    fn index(&self, key: &String) -> &Self::Output {
        &self[key.as_str()]
    }
}
impl ops::IndexMut<&str> for Value {
    fn index_mut(&mut self, key: &str) -> &mut Self::Output {
        if self.is_null() {
            *self = Value::Object(Map::new());
        }
        self.as_object_mut()
            .expect("indexed value must be an object")
            .entry(key.to_string())
            .or_default()
    }
}
impl ops::IndexMut<usize> for Value {
    fn index_mut(&mut self, key: usize) -> &mut Self::Output {
        &mut self.as_array_mut().expect("indexed value must be an array")[key]
    }
}
impl PartialEq<serde_json::Value> for Value {
    fn eq(&self, other: &serde_json::Value) -> bool {
        self == &Self::from(other.clone())
    }
}
impl PartialEq<&str> for Value {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == Some(*other)
    }
}
impl PartialEq<Value> for serde_json::Value {
    fn eq(&self, other: &Value) -> bool {
        other == self
    }
}

/// Serialize a value directly into an exact JSON tree.
///
/// # Errors
/// Returns serialization errors, including unsupported map keys.
pub fn to_value<T: Serialize + ?Sized>(value: &T) -> Result<Value, serde_json::Error> {
    from_str(&serde_json::to_string(value)?)
}

/// Deserialize an exact tree into a typed value, preserving exact nested [`Value`]s.
///
/// Drives serde directly from the [`Value`] tree so nested [`Value`] fields keep
/// both exact numeric tokens and literal `"$serde_json::private::RawValue"` keys
/// under `serde_json >= 1.0.156`.
///
/// # Errors
/// Returns errors when the target cannot represent the JSON value.
pub fn from_value<T: serde::de::DeserializeOwned>(
    value: impl Into<Value>,
) -> Result<T, serde_json::Error> {
    T::deserialize(ValueDeserializer(value.into()))
}

/// Serde deserializer walking an owned [`Value`] tree directly.
struct ValueDeserializer(Value);

impl<'de> Deserializer<'de> for ValueDeserializer {
    type Error = serde_json::Error;

    fn deserialize_any<V: serde::de::Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        match self.0 {
            Value::Null => visitor.visit_unit(),
            Value::Bool(v) => visitor.visit_bool(v),
            Value::Number(n) => {
                let text = n.as_str();
                if !text.contains(['.', 'e', 'E']) {
                    if let Ok(u) = text.parse::<u64>() {
                        return visitor.visit_u64(u);
                    }
                    if let Ok(i) = text.parse::<i64>() {
                        return visitor.visit_i64(i);
                    }
                }
                let f = n
                    .as_f64()
                    .ok_or_else(|| json_err("number out of f64 range"))?;
                visitor.visit_f64(f)
            }
            Value::String(s) => visitor.visit_string(s),
            Value::Array(items) => visitor.visit_seq(ValueSeqAccess(items.into_iter())),
            Value::Object(map) => visitor.visit_map(ValueMapAccess {
                iter: map.into_iter(),
                value: None,
            }),
        }
    }

    fn deserialize_i128<V: serde::de::Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        if let Value::Number(ref n) = self.0
            && !n.as_str().contains(['.', 'e', 'E'])
            && let Ok(v) = n.as_str().parse::<i128>()
        {
            return visitor.visit_i128(v);
        }
        self.deserialize_any(visitor)
    }

    fn deserialize_u128<V: serde::de::Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        if let Value::Number(ref n) = self.0
            && !n.as_str().contains(['.', 'e', 'E'])
            && let Ok(v) = n.as_str().parse::<u128>()
        {
            return visitor.visit_u128(v);
        }
        self.deserialize_any(visitor)
    }

    fn deserialize_option<V: serde::de::Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        match self.0 {
            Value::Null => visitor.visit_none(),
            other => visitor.visit_some(ValueDeserializer(other)),
        }
    }

    fn deserialize_newtype_struct<V: serde::de::Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        if name == EXACT_VALUE_TOKEN {
            visitor.visit_string(self.0.to_string())
        } else {
            visitor.visit_newtype_struct(self)
        }
    }

    fn deserialize_enum<V: serde::de::Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        match self.0 {
            Value::String(variant) => visitor.visit_enum(serde::de::value::StringDeserializer::<
                serde_json::Error,
            >::new(variant)),
            Value::Object(map) => {
                let mut iter = map.into_iter();
                let Some((variant, value)) = iter.next() else {
                    return Err(json_err("expected a non-empty object for enum"));
                };
                if iter.next().is_some() {
                    return Err(json_err("expected a single-entry object for enum"));
                }
                visitor.visit_enum(ValueEnumAccess { variant, value })
            }
            _ => Err(json_err("expected a string or object for enum")),
        }
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes byte_buf
        unit unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

/// Sequence accessor over owned [`Value`] array elements.
struct ValueSeqAccess(std::vec::IntoIter<Value>);

impl<'de> serde::de::SeqAccess<'de> for ValueSeqAccess {
    type Error = serde_json::Error;

    fn next_element_seed<T: serde::de::DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Self::Error> {
        self.0
            .next()
            .map(|v| seed.deserialize(ValueDeserializer(v)))
            .transpose()
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.0.len())
    }
}

/// Map accessor over owned [`Value`] object entries.
struct ValueMapAccess {
    /// Remaining key-value pairs in insertion order.
    iter: indexmap::map::IntoIter<String, Value>,
    /// Value paired with the most recently yielded key.
    value: Option<Value>,
}

impl<'de> serde::de::MapAccess<'de> for ValueMapAccess {
    type Error = serde_json::Error;

    fn next_key_seed<K: serde::de::DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        match self.iter.next() {
            Some((key, value)) => {
                self.value = Some(value);
                seed.deserialize(
                    serde::de::value::StringDeserializer::<serde_json::Error>::new(key),
                )
                .map(Some)
            }
            None => Ok(None),
        }
    }

    fn next_value_seed<V: serde::de::DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let value = self
            .value
            .take()
            .ok_or_else(|| json_err("value requested before key"))?;
        seed.deserialize(ValueDeserializer(value))
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.iter.len())
    }
}

/// Externally tagged enum accessor backed by a single-entry [`Value::Object`].
struct ValueEnumAccess {
    /// Variant name key.
    variant: String,
    /// Variant payload value.
    value: Value,
}

impl<'de> serde::de::EnumAccess<'de> for ValueEnumAccess {
    type Error = serde_json::Error;
    type Variant = ValueVariantAccess;

    fn variant_seed<V: serde::de::DeserializeSeed<'de>>(
        self,
        seed: V,
    ) -> Result<(V::Value, Self::Variant), Self::Error> {
        let variant = seed.deserialize(
            serde::de::value::StringDeserializer::<serde_json::Error>::new(self.variant),
        )?;
        Ok((variant, ValueVariantAccess(self.value)))
    }
}

/// Variant payload accessor for [`ValueEnumAccess`].
struct ValueVariantAccess(Value);

impl<'de> serde::de::VariantAccess<'de> for ValueVariantAccess {
    type Error = serde_json::Error;

    fn unit_variant(self) -> Result<(), Self::Error> {
        match self.0 {
            Value::Null => Ok(()),
            _ => Err(json_err("expected null for unit variant")),
        }
    }

    fn newtype_variant_seed<T: serde::de::DeserializeSeed<'de>>(
        self,
        seed: T,
    ) -> Result<T::Value, Self::Error> {
        seed.deserialize(ValueDeserializer(self.0))
    }

    fn tuple_variant<V: serde::de::Visitor<'de>>(
        self,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        ValueDeserializer(self.0).deserialize_seq(visitor)
    }

    fn struct_variant<V: serde::de::Visitor<'de>>(
        self,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        ValueDeserializer(self.0).deserialize_map(visitor)
    }
}

/// Build exact JSON from ordinary Rust JSON literals.
///
/// Numeric Rust literals have already been interpreted by Rust. Use `from_str`
/// for source JSON and `to_value` for values containing exact numeric leaves.
#[macro_export]
macro_rules! native_json {
    ($($token:tt)+) => { $crate::exact_json::Value::from(serde_json::json!($($token)+)) };
}
pub use crate::native_json;

/// Encode FEL values as schema-compliant JSON, with exact numbers and string money amounts.
pub fn from_fel(value: &crate::Value) -> Value {
    match value {
        crate::Value::Null => Value::Null,
        crate::Value::Boolean(v) => Value::Bool(*v),
        crate::Value::Number(v) => Value::Number((*v).into()),
        crate::Value::String(v) => Value::String(v.clone()),
        crate::Value::Date(v) => Value::String(v.format_iso()),
        crate::Value::Array(v) => Value::Array(v.iter().map(from_fel).collect()),
        crate::Value::Object(v) => {
            Value::Object(v.iter().map(|(k, v)| (k.clone(), from_fel(v))).collect())
        }
        crate::Value::Money(v) => Value::Object(
            [
                (
                    "amount".into(),
                    Value::String(v.amount.normalize().to_string()),
                ),
                ("currency".into(), Value::String(v.currency.to_string())),
            ]
            .into_iter()
            .collect(),
        ),
    }
}

/// Decode ordinary JSON without interpreting any object as a typed wire marker.
///
/// # Errors
/// Rejects numbers outside the evaluator's decimal precision or range.
pub fn to_fel(value: &Value) -> Result<crate::Value, String> {
    Ok(match value {
        Value::Null => crate::Value::Null,
        Value::Bool(v) => crate::Value::Boolean(*v),
        Value::Number(v) => crate::Value::Number(
            v.as_decimal()
                .ok_or_else(|| format!("JSON number {v} exceeds FEL decimal precision or range"))?,
        ),
        Value::String(v) => crate::Value::String(v.clone()),
        Value::Array(v) => crate::Value::Array(v.iter().map(to_fel).collect::<Result<_, _>>()?),
        Value::Object(v) => crate::Value::Object(
            v.iter()
                .map(|(k, v)| Ok((k.clone(), to_fel(v)?)))
                .collect::<Result<_, String>>()?,
        ),
    })
}

/// Check arithmetic range without allocating a second tree of FEL values.
///
/// # Errors
/// Rejects any numeric token outside FEL's decimal precision or range.
pub fn check_decimal_range(value: &Value) -> Result<(), String> {
    match value {
        Value::Number(number) if number.as_decimal().is_none() => Err(format!(
            "JSON number {number} exceeds FEL decimal precision or range"
        )),
        Value::Array(values) => values.iter().try_for_each(check_decimal_range),
        Value::Object(values) => values.values().try_for_each(check_decimal_range),
        _ => Ok(()),
    }
}

/// Adapt exact tokens to FEL's explicitly tagged host protocol.
///
/// Ordinary response data must use [`to_fel`] instead: this protocol deliberately
/// recognizes FEL number, date, and money markers supplied by a host.
pub fn to_fel_wire(value: &Value) -> crate::Value {
    fn wire(value: &Value) -> serde_json::Value {
        match value {
            Value::Number(number) => {
                serde_json::json!({"$type": "number", "value": number.as_decimal().map(|n| n.to_string()).unwrap_or_else(|| number.to_string())})
            }
            Value::Array(values) => serde_json::Value::Array(values.iter().map(wire).collect()),
            Value::Object(values) => {
                let tag = values.get("$type").and_then(Value::as_str);
                serde_json::Value::Object(
                    values
                        .iter()
                        .map(|(key, value)| {
                            let numeric_slot = matches!(
                                (tag, key.as_str()),
                                (Some("number"), "value") | (Some("money"), "amount")
                            );
                            let value = if numeric_slot {
                                value
                                    .as_decimal()
                                    .map(|n| serde_json::Value::String(n.to_string()))
                                    .unwrap_or_else(|| wire(value))
                            } else {
                                wire(value)
                            };
                            (key.clone(), value)
                        })
                        .collect(),
                )
            }
            Value::Null => serde_json::Value::Null,
            Value::Bool(v) => serde_json::Value::Bool(*v),
            Value::String(v) => serde_json::Value::String(v.clone()),
        }
    }
    crate::json_to_fel(&wire(value))
}

/// Structural JSON access shared by definition walkers and bind merging.
///
/// This keeps those algorithms independent of numeric storage. The exact and
/// serde_json trees share traversal, without converting their numeric leaves.
pub trait JsonTree: Clone {
    /// The object's mutable collection type.
    type Object: Default + Extend<(String, Self)>;
    /// A named member of an object.
    fn get(&self, key: &str) -> Option<&Self>;
    /// A string's contents.
    fn as_str(&self) -> Option<&str>;
    /// An array's elements.
    fn as_array(&self) -> Option<&Vec<Self>>;
    /// Whether this value is an object.
    fn is_object(&self) -> bool;
    /// Object members in document order; empty for other kinds.
    fn members(&self) -> impl Iterator<Item = (&String, &Self)>;
}

impl JsonTree for Value {
    type Object = Map<String, Self>;
    fn get(&self, key: &str) -> Option<&Self> {
        self.get(key)
    }
    fn as_str(&self) -> Option<&str> {
        self.as_str()
    }
    fn as_array(&self) -> Option<&Vec<Self>> {
        self.as_array()
    }
    fn is_object(&self) -> bool {
        self.is_object()
    }
    fn members(&self) -> impl Iterator<Item = (&String, &Self)> {
        self.as_object().into_iter().flatten()
    }
}
impl JsonTree for serde_json::Value {
    type Object = serde_json::Map<String, Self>;
    fn get(&self, key: &str) -> Option<&Self> {
        self.get(key)
    }
    fn as_str(&self) -> Option<&str> {
        self.as_str()
    }
    fn as_array(&self) -> Option<&Vec<Self>> {
        self.as_array()
    }
    fn is_object(&self) -> bool {
        self.is_object()
    }
    fn members(&self) -> impl Iterator<Item = (&String, &Self)> {
        self.as_object().into_iter().flatten()
    }
}
