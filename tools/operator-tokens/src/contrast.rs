//! APCA contrast rules for the palettes.
//!
//! `tokens/tokens.toml` lists in `[contrast]` the minimum lightness contrast `|Lc|` for each
//! level and the foreground and background colors that must reach it.
//! Every palette is checked on every run; a pair below its minimum fails the build.

use anyhow::{Context, Result, anyhow, bail};
use std::fmt::Write as _;
use toml::{Table, Value};

use crate::{Color, Palette};

/// One rule: every `fg` on every `bg` reaches `min`.
pub struct Rule {
    name: String,
    level: String,
    min: f64,
    fg: Vec<String>,
    bg: Vec<String>,
}

/// One checked pair.
pub struct Measure<'a> {
    pub palette: String,
    pub rule: &'a Rule,
    pub fg: &'a str,
    pub bg: &'a str,
    pub lc: f64,
}

impl Measure<'_> {
    pub fn passes(&self) -> bool {
        self.lc.abs() + 1e-9 >= self.rule.min
    }
}

pub fn load(doc: &Table) -> Result<Vec<Rule>> {
    let Some(section) = doc.get("contrast") else {
        return Ok(Vec::new());
    };
    let section = section
        .as_table()
        .ok_or_else(|| anyhow!("contrast must be a table"))?;
    let levels = section
        .get("levels")
        .and_then(Value::as_table)
        .ok_or_else(|| anyhow!("contrast.levels must be a table"))?;
    let strings = |rule: &Table, key: &str, name: &str| -> Result<Vec<String>> {
        rule.get(key)
            .and_then(Value::as_array)
            .ok_or_else(|| anyhow!("contrast rule `{name}`: `{key}` must be an array"))?
            .iter()
            .map(|v| {
                v.as_str().map(str::to_owned).ok_or_else(|| {
                    anyhow!("contrast rule `{name}`: `{key}` entries must be strings")
                })
            })
            .collect()
    };
    section
        .get("rule")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("contrast.rule must be an array of tables"))?
        .iter()
        .map(|rule| {
            let rule = rule
                .as_table()
                .ok_or_else(|| anyhow!("contrast.rule entries must be tables"))?;
            let name = rule
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("contrast rule needs a `name`"))?
                .to_owned();
            let level = rule
                .get("level")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("contrast rule `{name}` needs a `level`"))?
                .to_owned();
            let min = levels
                .get(&level)
                .and_then(|v| v.as_float().or_else(|| v.as_integer().map(|i| i as f64)))
                .ok_or_else(|| anyhow!("contrast rule `{name}`: unknown level `{level}`"))?;
            Ok(Rule {
                fg: strings(rule, "fg", &name)?,
                bg: strings(rule, "bg", &name)?,
                name,
                level,
                min,
            })
        })
        .collect()
}

/// sRGB channels in `0..=1` with alpha.
#[derive(Clone, Copy)]
struct Rgba([f64; 4]);

impl Rgba {
    fn of(c: &Color) -> Self {
        Self([
            f64::from(c.r) / 255.0,
            f64::from(c.g) / 255.0,
            f64::from(c.b) / 255.0,
            f64::from(c.a) / 255.0,
        ])
    }

    /// `self` at `weight` mixed into `other` in sRGB, as CSS `color-mix(in srgb, ...)` with alpha.
    fn mix(self, weight: f64, other: Self) -> Self {
        let a = self.0[3] * weight + other.0[3] * (1.0 - weight);
        if a == 0.0 {
            return Self([0.0; 4]);
        }
        let ch = |i: usize| {
            (self.0[i] * self.0[3] * weight + other.0[i] * other.0[3] * (1.0 - weight)) / a
        };
        Self([ch(0), ch(1), ch(2), a])
    }

    /// Composites `self` over an opaque `base`.
    fn over(self, base: [f64; 3]) -> [f64; 3] {
        let a = self.0[3];
        [0, 1, 2].map(|i| self.0[i] * a + base[i] * (1.0 - a))
    }
}

/// Resolves a token name or `mix(<token> <percent>%, <token>)`.
fn color(palette: &Palette, expr: &str) -> Result<Rgba> {
    let expr = expr.trim();
    if let Some(inner) = expr.strip_prefix("mix(").and_then(|s| s.strip_suffix(')')) {
        let (first, second) = inner
            .split_once(',')
            .ok_or_else(|| anyhow!("`{expr}` must be mix(<token> <percent>%, <token>)"))?;
        let (name, percent) = first
            .trim()
            .split_once(' ')
            .ok_or_else(|| anyhow!("`{expr}` must give a percentage after the first token"))?;
        let weight: f64 = percent
            .trim()
            .strip_suffix('%')
            .ok_or_else(|| anyhow!("`{expr}`: percentage must end with %"))?
            .parse()
            .with_context(|| format!("`{expr}`: invalid percentage"))?;
        let second = second.trim();
        let other = if second == "transparent" {
            Rgba([0.0; 4])
        } else {
            color(palette, second)?
        };
        return Ok(color(palette, name)?.mix(weight / 100.0, other));
    }
    palette
        .colors
        .iter()
        .find(|(k, _)| k == expr)
        .map(|(_, c)| Rgba::of(c))
        .ok_or_else(|| anyhow!("unknown color `{expr}`"))
}

/// Measures every rule in every palette.
pub fn measure<'a>(rules: &'a [Rule], palettes: &[Palette]) -> Result<Vec<Measure<'a>>> {
    let mut out = Vec::new();
    for palette in palettes {
        let label = format!("{}.{}", palette.theme, palette.mode);
        for rule in rules {
            for bg in &rule.bg {
                let ctx = || format!("contrast rule `{}` in {label}", rule.name);
                // A translucent background sits on `background`.
                let base = color(palette, "background").with_context(ctx)?.0;
                let bg_rgb = color(palette, bg)
                    .with_context(ctx)?
                    .over([base[0], base[1], base[2]]);
                for fg in &rule.fg {
                    let fg_rgb = color(palette, fg).with_context(ctx)?.over(bg_rgb);
                    out.push(Measure {
                        palette: label.clone(),
                        rule,
                        fg,
                        bg,
                        lc: apca_w3::lightness_contrast_srgb(fg_rgb, bg_rgb),
                    });
                }
            }
        }
    }
    Ok(out)
}

/// Full table of measures, for `--contrast`.
pub fn report(measures: &[Measure]) -> String {
    let mut o = String::new();
    for m in measures {
        let _ = writeln!(
            o,
            "{} {:<14} {:<22} {:>6.1} (min {:>4}) {} on {}",
            if m.passes() { "ok  " } else { "FAIL" },
            m.palette,
            m.rule.name,
            m.lc.abs(),
            m.rule.min,
            m.fg,
            m.bg
        );
    }
    o
}

/// Fails when any pair is below its level.
pub fn check(measures: &[Measure]) -> Result<()> {
    let failed: Vec<_> = measures.iter().filter(|m| !m.passes()).collect();
    if failed.is_empty() {
        return Ok(());
    }
    let mut o = String::new();
    for m in failed {
        let _ = writeln!(
            o,
            "  {}: {} on {} is Lc {:.1}, below {} ({} = {})",
            m.palette,
            m.fg,
            m.bg,
            m.lc.abs(),
            m.rule.name,
            m.rule.level,
            m.rule.min
        );
    }
    bail!("contrast rules are not met:\n{o}")
}
