//! ISO 8601 duration parsing for FEL `duration()`.
//!
//! Parses the `PnYnMnDTnHnMnS` form. Date-designator `M` is months; after `T`, `M` is minutes.
//! Years and months in the date component use fixed lengths (365 days, 30 days) — not calendar
//! arithmetic. See Core spec §3.5.4 `duration`.
//!
//! **Fractional seconds** (`TnS` with a fractional part): only the **first four** fractional
//! digits participate — three integer milliseconds plus one tenth rounding digit (half-up from the
//! fifth digit). Deeper fractional precision is not reconstructed as arbitrary-precision duration.
// Rust guideline compliant 2026-02-21
#![allow(clippy::missing_docs_in_private_items)]

const MS_PER_SECOND: i128 = 1000;
const MS_PER_MINUTE: i128 = 60 * MS_PER_SECOND;
const MS_PER_HOUR: i128 = 60 * MS_PER_MINUTE;
const MS_PER_DAY: i128 = 24 * MS_PER_HOUR;
const MS_PER_WEEK: i128 = 7 * MS_PER_DAY;
const MS_PER_MONTH: i128 = 30 * MS_PER_DAY;
const MS_PER_YEAR: i128 = 365 * MS_PER_DAY;

/// Outcome of parsing an ISO 8601 duration for FEL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsoDurationParse {
    /// Whole milliseconds (FEL `number`).
    Milliseconds(i64),
    /// Empty input, missing `P`, unsupported shape, or a numeric component that does not fit `i128`.
    Invalid,
    /// Total milliseconds do not fit in `i64`.
    OutOfRange,
}

fn accumulate(total: &mut i128, delta: i128) -> Result<(), ()> {
    *total = total.checked_add(delta).ok_or(())?;
    Ok(())
}

/// Scans one or more leading ASCII digits, returning `(digit_slice, rest)`.
fn take_ascii_digits(s: &str) -> Option<(&str, &str)> {
    let end = s
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(s.len());
    if end == 0 {
        None
    } else {
        Some((&s[..end], &s[end..]))
    }
}

/// Parses `^(?:(\d+)Y)?(?:(\d+)M)?(?:(\d+)W)?(?:(\d+)D)?$` without regex.
fn parse_date_part(mut rest: &str) -> Option<(i128, i128, i128, i128)> {
    let mut y = 0i128;
    let mut mo = 0i128;
    let mut w = 0i128;
    let mut d = 0i128;
    let mut min_stage = 0u8;

    while !rest.is_empty() {
        let (digits, after_digits) = take_ascii_digits(rest)?;
        let (&designator, tail) = after_digits.as_bytes().split_first()?;
        let (stage, slot) = match designator {
            b'Y' => (0u8, &mut y),
            b'M' => (1u8, &mut mo),
            b'W' => (2u8, &mut w),
            b'D' => (3u8, &mut d),
            _ => return None,
        };
        if stage < min_stage {
            return None;
        }
        *slot = digits.parse::<i128>().ok()?;
        min_stage = stage + 1;
        // `designator` is a single ASCII byte (`Y`/`M`/`W`/`D`), so `&after_digits[1..]` is valid UTF-8.
        rest = std::str::from_utf8(tail).ok()?;
    }

    Some((y, mo, w, d))
}

/// Parses `^(?:(\d+)H)?(?:(\d+)M)?(?:(\d+)(?:\.(\d+))?S)?$` without regex.
fn parse_time_part(mut rest: &str) -> Option<(i128, i128, i128, i64)> {
    let mut h = 0i128;
    let mut m = 0i128;
    let mut s_whole = 0i128;
    let mut frac_ms = 0i64;
    let mut min_stage = 0u8;

    while !rest.is_empty() {
        let (digits, after_digits) = take_ascii_digits(rest)?;
        let (&next_byte, after_next) = after_digits.as_bytes().split_first()?;
        if next_byte == b'.' {
            // Fractional part is only valid on seconds (`S`), which must be the final component.
            if min_stage > 2 {
                return None;
            }
            let after_dot = std::str::from_utf8(after_next).ok()?;
            let (frac_digits, after_frac) = take_ascii_digits(after_dot)?;
            let tail = after_frac.strip_prefix('S')?;
            if !tail.is_empty() {
                return None;
            }
            s_whole = digits.parse::<i128>().ok()?;
            frac_ms = fractional_seconds_to_ms(frac_digits);
            return Some((h, m, s_whole, frac_ms));
        }

        let (stage, slot) = match next_byte {
            b'H' => (0u8, &mut h),
            b'M' => (1u8, &mut m),
            b'S' => (2u8, &mut s_whole),
            _ => return None,
        };
        if stage < min_stage {
            return None;
        }
        *slot = digits.parse::<i128>().ok()?;
        min_stage = stage + 1;
        rest = std::str::from_utf8(after_next).ok()?;
    }

    Some((h, m, s_whole, frac_ms))
}

/// Parse an ISO 8601 duration; distinguishes invalid input from out-of-range totals.
pub fn parse_iso8601_duration(input: &str) -> IsoDurationParse {
    let s = input.trim();
    if s.is_empty() {
        return IsoDurationParse::Invalid;
    }
    let neg = s.starts_with('-');
    let s = s.strip_prefix('-').unwrap_or(s).trim_start();
    let Some(s) = s.strip_prefix('P') else {
        return IsoDurationParse::Invalid;
    };
    if s.is_empty() {
        return IsoDurationParse::Invalid;
    }

    let (date_str, time_str) = if let Some(i) = s.find('T') {
        (&s[..i], Some(&s[i + 1..]))
    } else {
        (s, None)
    };

    if date_str.is_empty() && time_str == Some("") {
        return IsoDurationParse::Invalid;
    }

    let mut total: i128 = 0;

    if !date_str.is_empty() {
        let Some((y, mo, w, d)) = parse_date_part(date_str) else {
            return IsoDurationParse::Invalid;
        };
        let Some(dy) = y.checked_mul(MS_PER_YEAR) else {
            return IsoDurationParse::OutOfRange;
        };
        if accumulate(&mut total, dy).is_err() {
            return IsoDurationParse::OutOfRange;
        }
        let Some(dmo) = mo.checked_mul(MS_PER_MONTH) else {
            return IsoDurationParse::OutOfRange;
        };
        if accumulate(&mut total, dmo).is_err() {
            return IsoDurationParse::OutOfRange;
        }
        let Some(dw) = w.checked_mul(MS_PER_WEEK) else {
            return IsoDurationParse::OutOfRange;
        };
        if accumulate(&mut total, dw).is_err() {
            return IsoDurationParse::OutOfRange;
        }
        let Some(dd) = d.checked_mul(MS_PER_DAY) else {
            return IsoDurationParse::OutOfRange;
        };
        if accumulate(&mut total, dd).is_err() {
            return IsoDurationParse::OutOfRange;
        }
    }

    if let Some(t) = time_str
        && !t.is_empty()
    {
        let Some((h, m, s_whole, frac_ms)) = parse_time_part(t) else {
            return IsoDurationParse::Invalid;
        };
        let frac_ms = i128::from(frac_ms);
        let Some(dh) = h.checked_mul(MS_PER_HOUR) else {
            return IsoDurationParse::OutOfRange;
        };
        if accumulate(&mut total, dh).is_err() {
            return IsoDurationParse::OutOfRange;
        }
        let Some(dm) = m.checked_mul(MS_PER_MINUTE) else {
            return IsoDurationParse::OutOfRange;
        };
        if accumulate(&mut total, dm).is_err() {
            return IsoDurationParse::OutOfRange;
        }
        let Some(ds) = s_whole.checked_mul(MS_PER_SECOND) else {
            return IsoDurationParse::OutOfRange;
        };
        if accumulate(&mut total, ds).is_err() {
            return IsoDurationParse::OutOfRange;
        }
        if accumulate(&mut total, frac_ms).is_err() {
            return IsoDurationParse::OutOfRange;
        }
    }

    let out = if neg { -total } else { total };
    match i64::try_from(out) {
        Ok(ms) => IsoDurationParse::Milliseconds(ms),
        Err(_) => IsoDurationParse::OutOfRange,
    }
}

/// Parse an ISO 8601 duration to whole milliseconds.
///
/// Returns `None` on invalid input or if the result does not fit `i64`.
#[inline]
pub fn parse_iso8601_duration_ms(input: &str) -> Option<i64> {
    match parse_iso8601_duration(input) {
        IsoDurationParse::Milliseconds(ms) => Some(ms),
        IsoDurationParse::Invalid | IsoDurationParse::OutOfRange => None,
    }
}

/// Converts the fractional part after `.` in `n.nnnn...S` to whole milliseconds.
///
/// Uses at most four digits after the decimal: first three map to ms components (100×, 10×, 1×),
/// then one digit for ties-to-even rounding; a fifth digit ≥5 increments the rounded ms.
fn fractional_seconds_to_ms(frac: &str) -> i64 {
    if frac.is_empty() {
        return 0;
    }
    let mut ms = 0i64;
    let mut chars = frac.chars();

    if let Some(c) = chars.next() {
        ms += i64::from(c.to_digit(10).unwrap_or(0)) * 100;
    }
    if let Some(c) = chars.next() {
        ms += i64::from(c.to_digit(10).unwrap_or(0)) * 10;
    }
    if let Some(c) = chars.next() {
        ms += i64::from(c.to_digit(10).unwrap_or(0));
    }

    // Round to nearest millisecond using the next digit.
    if let Some(c) = chars.next()
        && c.to_digit(10).unwrap_or(0) >= 5
    {
        ms += 1;
    }

    ms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pt1s() {
        assert_eq!(
            parse_iso8601_duration("PT1S"),
            IsoDurationParse::Milliseconds(1000)
        );
    }

    #[test]
    fn pt1h() {
        assert_eq!(
            parse_iso8601_duration("PT1H"),
            IsoDurationParse::Milliseconds(3_600_000)
        );
    }

    #[test]
    fn p1d() {
        assert_eq!(
            parse_iso8601_duration("P1D"),
            IsoDurationParse::Milliseconds(86_400_000)
        );
    }

    #[test]
    fn combined() {
        assert_eq!(
            parse_iso8601_duration("P1DT12H"),
            IsoDurationParse::Milliseconds(86_400_000 + 12 * 3_600_000)
        );
    }

    #[test]
    fn negative() {
        assert_eq!(
            parse_iso8601_duration("-PT1M"),
            IsoDurationParse::Milliseconds(-60_000)
        );
    }

    #[test]
    fn fractional_seconds() {
        assert_eq!(
            parse_iso8601_duration("PT0.5S"),
            IsoDurationParse::Milliseconds(500)
        );
    }

    #[test]
    fn fractional_seconds_rounding_boundaries() {
        assert_eq!(
            parse_iso8601_duration("PT0.9994S"),
            IsoDurationParse::Milliseconds(999)
        );
        assert_eq!(
            parse_iso8601_duration("PT0.9995S"),
            IsoDurationParse::Milliseconds(1000)
        );
        assert_eq!(
            parse_iso8601_duration("PT1.0005S"),
            IsoDurationParse::Milliseconds(1001)
        );
    }

    #[test]
    fn bare_p_rejected() {
        assert_eq!(parse_iso8601_duration("P"), IsoDurationParse::Invalid);
    }

    #[test]
    fn pt_without_components_rejected() {
        assert_eq!(parse_iso8601_duration("PT"), IsoDurationParse::Invalid);
    }

    #[test]
    fn p0d_is_zero() {
        assert_eq!(
            parse_iso8601_duration("P0D"),
            IsoDurationParse::Milliseconds(0)
        );
    }

    #[test]
    fn empty_rejected() {
        assert_eq!(parse_iso8601_duration(""), IsoDurationParse::Invalid);
    }

    #[test]
    fn overflow_total_ms_is_out_of_range() {
        assert_eq!(
            parse_iso8601_duration("P106751991167301D"),
            IsoDurationParse::OutOfRange
        );
    }

    #[test]
    fn component_too_large_for_i128_is_invalid() {
        let digits = "9".repeat(50);
        let s = format!("P{digits}D");
        assert_eq!(parse_iso8601_duration(&s), IsoDurationParse::Invalid);
    }

    #[test]
    fn parse_ms_wrapper_matches() {
        assert_eq!(parse_iso8601_duration_ms("PT1H"), Some(3_600_000));
    }

    // ── W/M/Y duration components ──
    //
    // The MS_PER_WEEK/MONTH/YEAR constants at lines 33-35 were uncovered
    // by tests — mutation gate flagged 6 survivors (× / and × + variants
    // on each constant). These tests pin the nominal-length contract
    // documented at fn_duration §6.3.2 (W/M/Y use nominal day counts,
    // 7/30/365 respectively).

    #[test]
    fn p1w_is_seven_days_of_milliseconds() {
        assert_eq!(
            parse_iso8601_duration("P1W"),
            IsoDurationParse::Milliseconds(7 * 24 * 60 * 60 * 1000)
        );
    }

    #[test]
    fn p1m_is_thirty_days_of_milliseconds_nominal() {
        // Nominal 30-day month per the spec.
        assert_eq!(
            parse_iso8601_duration("P1M"),
            IsoDurationParse::Milliseconds(30 * 24 * 60 * 60 * 1000)
        );
    }

    #[test]
    fn p1y_is_three_sixty_five_days_of_milliseconds_nominal() {
        // Nominal 365-day year per the spec (does NOT account for leap years —
        // calendar-aware arithmetic requires `dateAdd("years", ...)`).
        assert_eq!(
            parse_iso8601_duration("P1Y"),
            IsoDurationParse::Milliseconds(365 * 24 * 60 * 60 * 1000)
        );
    }

    #[test]
    fn all_components_combined_and_malformed_shapes_rejected() {
        assert_eq!(
            parse_iso8601_duration("P1Y2M3W4DT5H6M7.123S"),
            IsoDurationParse::Milliseconds(
                (365 + 2 * 30 + 3 * 7 + 4) * 86_400_000
                    + 5 * 3_600_000
                    + 6 * 60_000
                    + 7_123
            )
        );
        for invalid in [
            "P1D1Y",
            "P1D1D",
            "P1.5D",
            "PT1S1H",
            "PT1H1H",
            "PT.5S",
            "PT1.S",
            "PT1.5H",
            "PT1.5.5S",
            "PT1Sextra",
            "P1Yextra",
            "p1d",
            "P1d",
            "P1",
            "PT1",
        ] {
            assert_eq!(
                parse_iso8601_duration(invalid),
                IsoDurationParse::Invalid,
                "expected Invalid for {invalid:?}"
            );
        }
    }
}
