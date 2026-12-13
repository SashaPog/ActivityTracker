//! Page titles (task 4.10.3): sites put an unread counter in front of the
//! title ("(170) Song - YouTube", "(3) Home / X", "(99+) Feed"). It changes
//! all the time, so it would split one page into many titles; it is left
//! out before a tab title is stored and when stored browser titles are
//! shown.

/// `title` without a leading notification counter: `(` digits, optionally
/// `+`, `)` and a space. A title that is only a counter stays as it is.
pub fn strip_counter(title: &str) -> &str {
    let Some(rest) = title.strip_prefix('(') else {
        return title;
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return title;
    }
    let rest = &rest[digits..];
    let rest = rest.strip_prefix('+').unwrap_or(rest);
    match rest.strip_prefix(") ") {
        Some(page) if !page.trim().is_empty() => page,
        _ => title,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_leading_counters_only() {
        assert_eq!(strip_counter("(170) Song - YouTube"), "Song - YouTube");
        assert_eq!(strip_counter("(1) Home / X"), "Home / X");
        assert_eq!(strip_counter("(99+) Feed"), "Feed");
        // Not a counter, or not leading: kept.
        assert_eq!(strip_counter("Song - YouTube"), "Song - YouTube");
        assert_eq!(strip_counter("(Live) Match"), "(Live) Match");
        assert_eq!(strip_counter("Inbox (3) - Gmail"), "Inbox (3) - Gmail");
        assert_eq!(strip_counter("(2024)Report"), "(2024)Report");
        assert_eq!(strip_counter("(5) "), "(5) ");
        assert_eq!(strip_counter("()  x"), "()  x");
        assert_eq!(strip_counter(""), "");
    }
}
