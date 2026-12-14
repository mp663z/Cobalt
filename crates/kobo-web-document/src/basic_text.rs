//! One bounded, source-preserving scalar line breaker for Page view.
//!
//! This is not a shaping engine. Characters and their run indices survive
//! placement, including zero-advance combining marks supplied by a font.

use crate::inline_lines::{LineError, Lines, PositionedGlyph};

const MAX_GLYPHS: usize = 262_144;
const MAX_LINES: u32 = 65_536;

/// Place Unicode runs using spaces, hyphens and slashes as opportunities.
/// Normal whitespace collapses across run boundaries; NBSP never collapses.
/// With `pre`, newlines and spaces are retained, tabs advance to 8-space stops,
/// and soft wrapping is disabled. `leaf` identifies the input run, not a node.
///
/// # Errors
/// Rejects zero width, missing advances, overflow and bounded-output limits.
/// Place runs with glyph advances supplied in 1/64 px, rounding only where a glyph position is
/// stored. Per-glyph rounding of whole-pixel advances makes a run's width the sum of rounded
/// advances rather than the face's own width, and it errs in either direction; see
/// `PageFontSession::advance_64`. Line breaking is decided in 1/64, so a line that fits in 93.6px
/// does not wrap because thirteen glyphs each gained or lost a fraction.
///
/// # Errors
/// Rejects zero width, missing advances, overflow and bounded-output limits.
#[allow(clippy::too_many_lines)] // Whitespace normalization and placement share a bounded stream.
pub fn place_64(
    runs: &[(&str, bool)],
    width: u32,
    pre: bool,
    mut advance: impl FnMut(char, usize) -> Option<u32>,
) -> Result<Lines, LineError> {
    if width == 0 {
        return Err(LineError::InvalidMetrics);
    }
    let limit = u64::from(width) * 64;
    let mut measured: Vec<PositionedGlyph> = Vec::new();
    let mut space = None;
    let mut after_cr = false;
    for (leaf, &(text, bold)) in runs.iter().enumerate() {
        for ch in text.chars() {
            if measured.len() >= MAX_GLYPHS {
                return Err(LineError::TooManyGlyphs);
            }
            if pre {
                if ch == '\n' && after_cr {
                    after_cr = false;
                    continue;
                }
                after_cr = ch == '\r';
                let character = if after_cr { '\n' } else { ch };
                let w = if character == '\n' {
                    0
                } else {
                    advance(if ch == '\t' { ' ' } else { ch }, leaf)
                        .ok_or(LineError::InvalidMetrics)?
                };
                measured.push(PositionedGlyph { character, x: 0, line: 0, advance: w, bold, leaf });
            } else if ch.is_ascii_whitespace() {
                if !measured.is_empty() && space.is_none() {
                    space = Some((bold, leaf));
                }
            } else {
                if let Some((bold, leaf)) = space.take() {
                    let w = advance(' ', leaf).ok_or(LineError::InvalidMetrics)?;
                    measured.push(PositionedGlyph { character: ' ', x: 0, line: 0, advance: w, bold, leaf });
                }
                let w = advance(ch, leaf).ok_or(LineError::InvalidMetrics)?;
                measured.push(PositionedGlyph { character: ch, x: 0, line: 0, advance: w, bold, leaf });
            }
        }
    }
    let mut glyphs = Vec::with_capacity(measured.len());
    let mut x = 0_u64;
    let mut line = 0_u32;
    let mut pos = 0;
    while pos < measured.len() {
        if pre {
            let mut g = measured[pos];
            if g.character == '\n' {
                // A segment break that ends the block ends its last line (CSS Text 3, 4.1.1).
                if pos + 1 < measured.len() {
                    line = line.checked_add(1).ok_or(LineError::TooManyLines)?;
                    x = 0;
                }
            } else {
                if g.character == '\t' {
                    let tab = u64::from(g.advance.max(1)) * 8;
                    g.advance = u32::try_from(tab - x % tab).ok().ok_or(LineError::InvalidMetrics)?;
                    g.character = ' ';
                }
                let step = u64::from(g.advance);
                let here = round_64(x);
                let next = round_64(x.saturating_add(step));
                g.x = here;
                g.advance = next.saturating_sub(here);
                g.line = line;
                x = x.saturating_add(step);
                glyphs.push(g);
            }
            pos += 1;
            continue;
        }
        let gap = if measured[pos].character == ' ' {
            let gap = Some(measured[pos]);
            pos += 1;
            gap
        } else {
            None
        };
        if pos == measured.len() {
            break;
        }
        let start = pos;
        while pos < measured.len() && measured[pos].character != ' ' {
            let ch = measured[pos].character;
            pos += 1;
            if matches!(ch, '-' | '/' | '\u{2010}' | '\u{2013}') {
                break;
            }
        }
        let segment = &measured[start..pos];
        let segment_width = segment
            .iter()
            .try_fold(0_u64, |sum, g| sum.checked_add(u64::from(g.advance)))
            .ok_or(LineError::InvalidMetrics)?;
        let gap_width = gap.map_or(0, |g| u64::from(g.advance));
        if x > 0 && x.saturating_add(gap_width).saturating_add(segment_width) > limit {
            line = line.checked_add(1).ok_or(LineError::TooManyLines)?;
            x = 0;
        }
        if x > 0 {
            if let Some(mut g) = gap {
                let here = round_64(x);
                let next = round_64(x.saturating_add(u64::from(g.advance)));
                g.x = here;
                g.advance = next.saturating_sub(here);
                g.line = line;
                x = x.saturating_add(gap_width);
                glyphs.push(g);
            }
        }
        // A segment wider than an empty line keeps its word and overflows the line box, which is
        // `overflow-wrap: normal`; the wrap check above already gave it a line of its own.
        for &g in segment {
            let mut g = g;
            let advance_64 = u64::from(g.advance);
            let here = round_64(x);
            let next = round_64(x.saturating_add(advance_64));
            g.x = here;
            g.advance = next.saturating_sub(here);
            g.line = line;
            x = x.saturating_add(advance_64);
            glyphs.push(g);
        }
    }
    Ok(Lines {
        count: if measured.is_empty() { 0 } else { line.saturating_add(1) },
        glyphs,
    })
}

/// Whole-pixel position of a 1/64 value, rounded half up.
fn round_64(value: u64) -> u32 {
    u32::try_from(value.saturating_add(32) / 64).unwrap_or(u32::MAX)
}

/// Place runs using whole-pixel advances. Thin wrapper over [`place_64`] so existing callers keep
/// their contract; a caller with fractional advances should call `place_64` directly.
///
/// # Errors
/// Same contract as [`place_64`].
pub fn place(
    runs: &[(&str, bool)],
    width: u32,
    pre: bool,
    mut advance: impl FnMut(char, usize) -> Option<u32>,
) -> Result<Lines, LineError> {
    place_64(runs, width, pre, |ch, leaf| {
        advance(ch, leaf).map(|whole| whole.saturating_mul(64))
    })
}

fn new_line(x: &mut u32, line: &mut u32) -> Result<(), LineError> {
    *line += 1;
    *x = 0;
    if *line >= MAX_LINES {
        return Err(LineError::TooManyLines);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::place;

    fn pre_count(text: &str) -> u32 {
        place(&[(text, false)], 100, true, |_, _| Some(1)).unwrap().count
    }

    #[test]
    fn pre_final_newline_does_not_add_an_empty_line() {
        assert_eq!(pre_count("a\nb"), 2);
        assert_eq!(pre_count("a\nb\n"), 2);
        assert_eq!(pre_count("a\n"), 1);
        assert_eq!(pre_count("a\r\n"), 1);
        // Interior and doubled newlines still make empty lines.
        assert_eq!(pre_count("a\n\nb"), 3);
        assert_eq!(pre_count("a\n\n"), 2);
        assert_eq!(pre_count("\n"), 1);
    }

    fn lines(text: &str, width: u32) -> Vec<String> {
        let placed = place(&[(text, false)], width, false, |_, _| Some(1)).unwrap();
        let mut lines = vec![String::new(); placed.count as usize];
        for g in placed.glyphs {
            lines[g.line as usize].push(g.character);
        }
        lines
    }

    #[test]
    fn words_move_whole_and_spaces_are_not_doubled() {
        assert_eq!(lines("four five six", 8), ["four", "five six"]);
        assert_eq!(lines("  four   five  ", 20), ["four five"]);
        assert_eq!(lines("alpha-beta/gamma", 7), ["alpha-", "beta/", "gamma"]);
    }

    /// `overflow-wrap: normal`: an overwide word gets its own line and overflows it, never split.
    /// Chrome 160 reference for the same 4px line: "a" / "abcdef" / "z".
    #[test]
    fn overwide_words_take_their_own_line_and_overflow() {
        assert_eq!(lines("a abcdef z", 4), ["a", "abcdef", "z"]);
        assert_eq!(lines("a abcd z", 4), ["a", "abcd", "z"]);
    }

    #[test]
    fn unicode_and_source_run_identity_survive() {
        let runs = [("Рус", false), ("ский हिन्दी 日本語 é ©", true)];
        let result = place(&runs, 300, false, |_, _| Some(1)).unwrap();
        let text: String = result.glyphs.iter().map(|g| g.character).collect();
        assert_eq!(text, "Русский हिन्दी 日本語 é ©");
        assert_eq!(result.glyphs[2].leaf, 0);
        assert_eq!(result.glyphs[3].leaf, 1);
        assert!(result.glyphs[3].bold);
    }

    #[test]
    fn whitespace_collapses_across_style_boundaries() {
        let result = place(&[("a  ", false), ("  b", true)], 20, false, |_, _| Some(1)).unwrap();
        assert_eq!(result.glyphs.len(), 3);
        assert_eq!(result.glyphs[2].x, 2);
        assert_eq!(result.glyphs[2].leaf, 1);
        assert_eq!(lines("a\u{a0}b c", 3), ["a\u{a0}b", "c"]);
    }

    #[test]
    fn pre_retains_blank_lines_indentation_and_tabs() {
        let result = place(&[("  a\r\n\nb\tc", false)], 2, true, |_, _| Some(1)).unwrap();
        assert_eq!(result.count, 3);
        let c = result.glyphs.last().unwrap();
        assert_eq!((c.character, c.x, c.line), ('c', 8, 2));
        assert_eq!(result.glyphs[2].x, 2);
    }

    #[test]
    fn an_overwide_cluster_keeps_its_zero_advance_continuation() {
        let result = place(&[("a\u{301}b", false)], 2, false, |ch, _| {
            Some(match ch {
                'a' => 3,
                '\u{301}' => 0,
                _ => 1,
            })
        })
        .unwrap();
        // The overwide word overflows one line, so the combining mark stays with its base and
        // the following glyph stays with its word.
        assert_eq!(result.count, 1);
        assert_eq!(result.glyphs[0].line, result.glyphs[1].line);
        assert_eq!(result.glyphs[2].line, result.glyphs[1].line);
    }

    /// `overflow-wrap: normal`: a word wider than the line keeps its glyphs and overflows the line
    /// box instead of being hard-split. Chrome 160 reference, 40px box, 10px advances: one line,
    /// 21 glyphs, ink past the box edge.
    #[test]
    fn a_word_wider_than_the_line_is_not_split() {
        let result = place(&[("Incomprehensibilities", false)], 40, false, |_, _| Some(10)).unwrap();
        assert_eq!(result.count, 1);
        assert_eq!(result.glyphs.len(), 21);
        assert!(result.glyphs.iter().all(|g| g.line == 0));
        assert!(result.glyphs.last().unwrap().x + result.glyphs.last().unwrap().advance > 40);
    }

    /// The same breaker still breaks between words when a line holds one word and not two.
    #[test]
    fn a_line_that_holds_one_word_and_not_two_breaks_at_the_space() {
        let result = place(&[("Hello There", false)], 60, false, |_, _| Some(10)).unwrap();
        assert_eq!(result.count, 2);
        assert!(result.glyphs.iter().filter(|g| g.line == 0).count() == 5, "five glyphs on line one");
    }

    /// `overflow-wrap: normal`: a word wider than the line keeps its glyphs and overflows the line
    /// box instead of being hard-split. Chrome 160 reference, 40px box, 10px advances: one line,
    /// 21 glyphs, ink past the box edge.
    #[test]
    fn a_word_wider_than_the_line_is_not_split() {
        let result = place(&[("Incomprehensibilities", false)], 40, false, |_, _| Some(10)).unwrap();
        assert_eq!(result.count, 1);
        assert_eq!(result.glyphs.len(), 21);
        assert!(result.glyphs.iter().all(|g| g.line == 0));
        assert!(result.glyphs.last().unwrap().x + result.glyphs.last().unwrap().advance > 40);
    }

    /// The same breaker still breaks between words when a line holds one word and not two.
    #[test]
    fn a_line_that_holds_one_word_and_not_two_breaks_at_the_space() {
        let result = place(&[("Hello There", false)], 60, false, |_, _| Some(10)).unwrap();
        assert_eq!(result.count, 2);
        assert!(result.glyphs.iter().filter(|g| g.line == 0).count() == 5, "five glyphs on line one");
    }

    #[test]
    fn zero_advance_marks_do_not_disappear() {
        let result = place(&[("e\u{301}", false)], 2, false, |ch, _| {
            Some(u32::from(ch != '\u{301}'))
        })
        .unwrap();
        assert_eq!(result.glyphs.len(), 2);
        assert_eq!(result.glyphs[1].advance, 0);
    }
}
