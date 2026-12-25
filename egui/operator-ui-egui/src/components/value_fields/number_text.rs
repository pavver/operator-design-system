//! The text form of a number: parsing, formatting and stepping, without a number library.

/// A number from text; accepts a comma as the decimal separator and spaces between digit groups.
pub fn parse_number(text: &str) -> Option<f64> {
    let cleaned: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_')
        .map(|c| if c == ',' { '.' } else { c })
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// A number with at most `decimals` fraction digits and no trailing zeros.
pub fn format_number(value: f64, decimals: u8) -> String {
    let text = format!("{value:.*}", usize::from(decimals));
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    };
    if text == "-0" { "0".to_owned() } else { text }
}

/// `value` moved by `delta` steps on the grid of `step`, within the bounds. An off-grid value
/// first moves to the nearest grid line in the step direction.
pub fn step_number(value: f64, delta: i32, step: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let step = if step > 0.0 { step } else { 1.0 };
    let snapped = (value / step).round() * step;
    let off_grid = (snapped - value).abs() > step * 1e-9;
    let next = match (off_grid, delta.signum()) {
        (true, 1) => (value / step).ceil() * step,
        (true, -1) => (value / step).floor() * step,
        _ => snapped + f64::from(delta) * step,
    };
    clamp(next, min, max)
}

/// `value` within the optional bounds.
pub fn clamp(value: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let low = min.map_or(value, |m| value.max(m));
    max.map_or(low, |m| low.min(m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_accept_commas_groups_and_exponents() {
        assert_eq!(parse_number("1,5"), Some(1.5));
        assert_eq!(parse_number(" 12 000 "), Some(12_000.0));
        assert_eq!(parse_number("1_000"), Some(1_000.0));
        assert_eq!(parse_number("-3e2"), Some(-300.0));
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number("  "), None);
        assert_eq!(parse_number("inf"), None);
    }

    #[test]
    fn numbers_format_without_trailing_zeros() {
        assert_eq!(format_number(1.5, 2), "1.5");
        assert_eq!(format_number(2.0, 2), "2");
        assert_eq!(format_number(1.23456, 3), "1.235");
        assert_eq!(format_number(-0.0001, 2), "0");
        assert_eq!(format_number(1200.0, 0), "1200");
    }

    #[test]
    fn steps_snap_to_the_grid_and_stay_in_bounds() {
        assert_eq!(step_number(1.0, 1, 0.5, None, None), 1.5);
        assert_eq!(step_number(1.2, 1, 0.5, None, None), 1.5);
        assert_eq!(step_number(1.2, -1, 0.5, None, None), 1.0);
        assert_eq!(step_number(1.6, 1, 1.0, None, None), 2.0);
        assert_eq!(step_number(1.4, -1, 1.0, None, None), 1.0);
        assert_eq!(step_number(9.5, 1, 1.0, None, Some(10.0)), 10.0);
        assert_eq!(step_number(0.0, -1, 1.0, Some(0.0), None), 0.0);
        assert_eq!(
            step_number(3.0, 1, 0.0, None, None),
            4.0,
            "a bad step counts as 1"
        );
        assert_eq!(step_number(3.0, 0, 1.0, None, None), 3.0);
    }

    #[test]
    fn clamping_keeps_values_inside() {
        assert_eq!(clamp(5.0, Some(6.0), None), 6.0);
        assert_eq!(clamp(5.0, None, Some(4.0)), 4.0);
        assert_eq!(clamp(5.0, Some(0.0), Some(10.0)), 5.0);
    }
}
