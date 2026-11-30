//! Train patterns used by the catalog, such as `MHI2_ER_*` or `MST2_EU_??_ZR`.
//! `*` matches any run of characters, `?` one character; matching ignores case.

pub fn matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().map(|c| c.to_ascii_lowercase()).collect();
    let text: Vec<char> = text.chars().map(|c| c.to_ascii_lowercase()).collect();
    let (mut p, mut t) = (0, 0);
    let mut backtrack: Option<(usize, usize)> = None;
    while t < text.len() {
        match pattern.get(p) {
            Some('*') => {
                backtrack = Some((p, t));
                p += 1;
            }
            Some(&c) if c == '?' || c == text[t] => {
                p += 1;
                t += 1;
            }
            _ => match backtrack {
                Some((bp, bt)) => {
                    p = bp + 1;
                    t = bt + 1;
                    backtrack = Some((bp, bt + 1));
                }
                None => return false,
            },
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

/// A valid pattern has at least one literal and only train characters.
pub fn is_valid(pattern: &str) -> bool {
    !pattern.is_empty()
        && pattern.chars().any(|c| c != '*' && c != '?')
        && pattern
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '*' | '?'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcards() {
        assert!(matches("MHI2_ER_*", "MHI2_ER_VWG11_P3301"));
        assert!(matches("mhi2_er_*", "MHI2_ER_VWG11"));
        assert!(matches("MST2_EU_??_ZR*", "MST2_EU_VW_ZR_P0480T"));
        assert!(matches("*_AU57x_*", "MHI2_US_AU57X_K3341"));
        assert!(matches("MHI2_ER_VWG11", "MHI2_ER_VWG11"));
        assert!(!matches("MHI2_ER_VWG11", "MHI2_ER_VWG11_P3301"));
        assert!(!matches("MHI2Q_*", "MHI2_ER_VWG11"));
        assert!(!matches("MST2_EU_??_ZR", "MST2_EU_VWX_ZR"));
        assert!(matches("*", ""));
    }

    #[test]
    fn validity() {
        assert!(is_valid("MHI2_ER_*"));
        assert!(is_valid("HN+R_*"));
        assert!(!is_valid("*"));
        assert!(!is_valid(""));
        assert!(!is_valid("MHI2 ER"));
    }
}
