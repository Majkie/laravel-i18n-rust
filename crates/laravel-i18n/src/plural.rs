#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    None,
    OneOther,
    ZeroOneOther,
    EastSlavic,
    Czech,
    Irish,
    Lithuanian,
    Slovenian,
    Macedonian,
    Maltese,
    Latvian,
    Polish,
    Welsh,
    Romanian,
    Arabic,
}

impl Rule {
    pub(crate) fn for_locale(locale: &str) -> Option<Self> {
        let normalized = locale.replace('-', "_");
        if normalized == "pt_BR" {
            return Some(Self::ZeroOneOther);
        }

        let language = normalized.split('_').next().unwrap_or_default();
        let rule = match language {
            "az" | "bo" | "dz" | "id" | "ja" | "jv" | "ka" | "km" | "kn" | "ko" | "ms" | "th" | "tr" | "vi" | "zh" => {
                Self::None
            }
            "af" | "bn" | "bg" | "ca" | "da" | "de" | "el" | "en" | "eo" | "es" | "et" | "eu" | "fa" | "fi" | "fo"
            | "fur" | "fy" | "gl" | "gu" | "ha" | "he" | "hu" | "is" | "it" | "ku" | "lb" | "ml" | "mn" | "mr"
            | "nah" | "nb" | "ne" | "nl" | "nn" | "no" | "om" | "or" | "pa" | "pap" | "ps" | "pt" | "so" | "sq"
            | "sv" | "sw" | "ta" | "te" | "tk" | "ur" | "zu" => Self::OneOther,
            "am" | "bh" | "fil" | "fr" | "gun" | "hi" | "hy" | "ln" | "mg" | "nso" | "ti" | "wa" | "xbr" => {
                Self::ZeroOneOther
            }
            "be" | "bs" | "hr" | "ru" | "sr" | "uk" => Self::EastSlavic,
            "cs" | "sk" => Self::Czech,
            "ga" => Self::Irish,
            "lt" => Self::Lithuanian,
            "sl" => Self::Slovenian,
            "mk" => Self::Macedonian,
            "mt" => Self::Maltese,
            "lv" => Self::Latvian,
            "pl" => Self::Polish,
            "cy" => Self::Welsh,
            "ro" => Self::Romanian,
            "ar" => Self::Arabic,
            _ => return None,
        };

        Some(rule)
    }

    pub(crate) const fn forms(self) -> usize {
        match self {
            Self::None => 1,
            Self::OneOther | Self::ZeroOneOther | Self::Macedonian => 2,
            Self::EastSlavic
            | Self::Czech
            | Self::Irish
            | Self::Lithuanian
            | Self::Latvian
            | Self::Polish
            | Self::Romanian => 3,
            Self::Slovenian | Self::Maltese | Self::Welsh => 4,
            Self::Arabic => 6,
        }
    }

    #[allow(clippy::float_cmp, clippy::cast_possible_truncation)]
    pub(crate) fn index(self, number: f64) -> usize {
        let n = number;
        let integer = n.trunc() as i64;
        let mod10 = integer % 10;
        let mod100 = integer % 100;

        match self {
            Self::None => 0,
            Self::OneOther => usize::from(n != 1.0),
            Self::ZeroOneOther => usize::from(n != 0.0 && n != 1.0),
            Self::EastSlavic => {
                if mod10 == 1 && mod100 != 11 {
                    0
                } else if (2..=4).contains(&mod10) && !(10..20).contains(&mod100) {
                    1
                } else {
                    2
                }
            }
            Self::Czech => {
                if n == 1.0 {
                    0
                } else if (2.0..=4.0).contains(&n) {
                    1
                } else {
                    2
                }
            }
            Self::Irish => {
                if n == 1.0 {
                    0
                } else if n == 2.0 {
                    1
                } else {
                    2
                }
            }
            Self::Lithuanian => {
                if mod10 == 1 && mod100 != 11 {
                    0
                } else if mod10 >= 2 && !(10..20).contains(&mod100) {
                    1
                } else {
                    2
                }
            }
            Self::Slovenian => match mod100 {
                1 => 0,
                2 => 1,
                3 | 4 => 2,
                _ => 3,
            },
            Self::Macedonian => usize::from(mod10 != 1),
            Self::Maltese => {
                if n == 1.0 {
                    0
                } else if n == 0.0 || (2..=10).contains(&mod100) {
                    1
                } else if (11..=19).contains(&mod100) {
                    2
                } else {
                    3
                }
            }
            Self::Latvian => {
                if n == 0.0 {
                    0
                } else if mod10 == 1 && mod100 != 11 {
                    1
                } else {
                    2
                }
            }
            Self::Polish => {
                if n == 1.0 {
                    0
                } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
                    1
                } else {
                    2
                }
            }
            Self::Welsh => {
                if n == 1.0 {
                    0
                } else if n == 2.0 {
                    1
                } else if n == 8.0 || n == 11.0 {
                    2
                } else {
                    3
                }
            }
            Self::Romanian => {
                if n == 1.0 {
                    0
                } else if n == 0.0 || (1..=19).contains(&mod100) {
                    1
                } else {
                    2
                }
            }
            Self::Arabic => {
                if n == 0.0 {
                    0
                } else if n == 1.0 {
                    1
                } else if n == 2.0 {
                    2
                } else if (3..=10).contains(&mod100) {
                    3
                } else if (11..=99).contains(&mod100) {
                    4
                } else {
                    5
                }
            }
        }
    }
}

pub(crate) fn index(locale: &str, number: f64) -> usize {
    Rule::for_locale(locale).map_or(0, |rule| rule.index(number))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_produces_indexes_within_its_forms() {
        let rules = [
            "ja", "en", "fr", "ru", "cs", "ga", "lt", "sl", "mk", "mt", "lv", "pl", "cy", "ro", "ar",
        ];
        for locale in rules {
            let rule = Rule::for_locale(locale).unwrap();
            for number in -200..=200 {
                assert!(rule.index(f64::from(number)) < rule.forms(), "{locale} {number}");
            }
        }
    }

    #[test]
    fn east_slavic_languages_use_the_last_two_digits() {
        let rule = Rule::for_locale("ru").unwrap();
        assert_eq!(
            [1, 2, 5, 11, 12, 21, 22, 25].map(|n| rule.index(f64::from(n))),
            [0, 1, 2, 2, 2, 0, 1, 2]
        );
    }

    #[test]
    fn polish_treats_teens_as_many() {
        let rule = Rule::for_locale("pl").unwrap();
        assert_eq!(
            [1, 2, 4, 5, 12, 14, 22].map(|n| rule.index(f64::from(n))),
            [0, 1, 1, 2, 2, 2, 1]
        );
    }
}
