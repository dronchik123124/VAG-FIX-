//! Identifiers other than the train: MU version, part numbers, MST2 hardware index.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::train::Build;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IdentError {
    #[error("the value is empty")]
    Empty,
    #[error("`{0}` is not a valid MU version (expected MU1329 or 1329)")]
    MuVersion(String),
    #[error("`{0}` is not a valid hardware part number (expected for example 3Q0035846A)")]
    HardwarePartNumber(String),
    #[error("`{0}` is not a valid software part number (expected xxx919360xx or xxx906961xx)")]
    SoftwarePartNumber(String),
    #[error("`{0}` is not a valid MST2 hardware index (expected H1x to H5x)")]
    Mst2HardwareIndex(String),
}

impl IdentError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::MuVersion(_) => "invalid_mu_version",
            Self::HardwarePartNumber(_) => "invalid_hardware_part_number",
            Self::SoftwarePartNumber(_) => "invalid_software_part_number",
            Self::Mst2HardwareIndex(_) => "invalid_mst2_hardware_index",
        }
    }
}

/// Removes the separators people type or copy from labels: spaces, dots, dashes.
fn compact(input: &str) -> String {
    input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '.' && *c != '-')
        .collect::<String>()
        .to_ascii_uppercase()
}

fn non_empty(input: &str) -> Result<&str, IdentError> {
    let input = input.trim();
    if input.is_empty() {
        Err(IdentError::Empty)
    } else {
        Ok(input)
    }
}

/// MU (software) version as shown on the unit, for example `MU1329`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MuVersion(u16);

impl MuVersion {
    pub fn parse(input: &str) -> Result<Self, IdentError> {
        let input = non_empty(input)?;
        let compact = compact(input);
        let digits = compact.strip_prefix("MU").unwrap_or(&compact);
        if digits.len() != 4 || !digits.chars().all(|c| c.is_ascii_digit()) {
            return Err(IdentError::MuVersion(input.to_owned()));
        }
        digits
            .parse()
            .map(Self)
            .map_err(|_| IdentError::MuVersion(input.to_owned()))
    }

    pub fn number(self) -> u16 {
        self.0
    }
}

impl fmt::Display for MuVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MU{:04}", self.0)
    }
}

fn is_part_head(s: &str) -> bool {
    s.len() == 3 && s.chars().all(|c| c.is_ascii_alphanumeric())
}

fn is_part_tail(s: &str) -> bool {
    s.len() <= 3 && s.chars().all(|c| c.is_ascii_uppercase())
}

/// Unit label part number in VW main group 035 (`3Q0035846A`), stored without separators.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HardwarePartNumber(String);

impl HardwarePartNumber {
    pub fn parse(input: &str) -> Result<Self, IdentError> {
        let input = non_empty(input)?;
        let s = compact(input);
        let valid = s.is_ascii()
            && s.len() >= 9
            && is_part_head(&s[..3])
            && &s[3..6] == "035"
            && s[6..9].chars().all(|c| c.is_ascii_digit())
            && is_part_tail(&s[9..]);
        if valid {
            Ok(Self(s))
        } else {
            Err(IdentError::HardwarePartNumber(input.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HardwarePartNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoftwarePartGroup {
    /// `xxx919360xx`
    VwGroup,
    /// `xxx906961xx`
    Audi,
}

/// Part number printed on update media, stored without separators.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SoftwarePartNumber {
    value: String,
    group: SoftwarePartGroup,
}

impl SoftwarePartNumber {
    pub fn parse(input: &str) -> Result<Self, IdentError> {
        let input = non_empty(input)?;
        let s = compact(input);
        let group = if s.is_ascii() && s.len() >= 9 && is_part_head(&s[..3]) {
            match &s[3..9] {
                "919360" => Some(SoftwarePartGroup::VwGroup),
                "906961" => Some(SoftwarePartGroup::Audi),
                _ => None,
            }
        } else {
            None
        };
        match group {
            Some(group) if is_part_tail(&s[9..]) => Ok(Self { value: s, group }),
            _ => Err(IdentError::SoftwarePartNumber(input.to_owned())),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }

    pub fn group(&self) -> SoftwarePartGroup {
        self.group
    }
}

impl fmt::Display for SoftwarePartNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}

/// MIB2 Standard hardware index `H1x`..`H5x`. The digit limits the firmware
/// series the unit accepts: `H1x` takes `01xx` builds, `H5x` takes `05xx`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Mst2HardwareIndex {
    generation: u8,
    raw: String,
}

impl Mst2HardwareIndex {
    pub fn parse(input: &str) -> Result<Self, IdentError> {
        let input = non_empty(input)?;
        let s = compact(input);
        let mut chars = s.chars();
        let generation = match (chars.next(), chars.next(), chars.next(), chars.next()) {
            (Some('H'), Some(d @ '1'..='5'), Some(c), None) if c.is_ascii_alphanumeric() => {
                d.to_digit(10).and_then(|d| u8::try_from(d).ok())
            }
            _ => None,
        };
        generation
            .map(|generation| Self { generation, raw: s })
            .ok_or_else(|| IdentError::Mst2HardwareIndex(input.to_owned()))
    }

    pub fn generation(&self) -> u8 {
        self.generation
    }

    /// Firmware series as written in builds, for example `03xx`.
    pub fn firmware_series(&self) -> String {
        format!("{:02}xx", self.generation)
    }

    /// Whether a build belongs to this index's firmware series (`P0480T` is `04xx`).
    pub fn accepts(&self, build: &Build) -> bool {
        let digits = build.digits();
        digits.len() == 4 && digits[..2] == format!("{:02}", self.generation)
    }
}

impl fmt::Display for Mst2HardwareIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.raw)
    }
}

macro_rules! string_serde {
    ($($ty:ty),*) => {$(
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(self)
            }
        }

        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let s = String::deserialize(deserializer)?;
                Self::parse(&s).map_err(serde::de::Error::custom)
            }
        }

        impl FromStr for $ty {
            type Err = IdentError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::parse(s)
            }
        }
    )*};
}

string_serde!(
    MuVersion,
    HardwarePartNumber,
    SoftwarePartNumber,
    Mst2HardwareIndex
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mu_version() {
        for input in ["MU1329", "1329", "mu1329", " MU 1329 ", "MU.1329"] {
            let mu = MuVersion::parse(input).unwrap();
            assert_eq!(mu.number(), 1329, "{input}");
            assert_eq!(mu.to_string(), "MU1329");
        }
        assert_eq!(MuVersion::parse("0345").unwrap().to_string(), "MU0345");
        assert_eq!(MuVersion::parse("").unwrap_err(), IdentError::Empty);
        for input in ["MU", "MU13", "MU13290", "MX1329", "13a9", "P3301"] {
            assert!(MuVersion::parse(input).is_err(), "{input}");
        }
    }

    #[test]
    fn hardware_part_number() {
        for (input, expected) in [
            ("3Q0035846A", "3Q0035846A"),
            ("3Q0 035 846 A", "3Q0035846A"),
            ("3Q0.035.846.A", "3Q0035846A"),
            ("5c0035680c", "5C0035680C"),
            ("2GM035876B", "2GM035876B"),
            ("3G0035816", "3G0035816"),
            ("3Q0-035-846-AB", "3Q0035846AB"),
        ] {
            assert_eq!(
                HardwarePartNumber::parse(input).unwrap().as_str(),
                expected,
                "{input}"
            );
        }
        for input in [
            "",
            "3Q0919360A",
            "3Q003584",
            "3Q0035846A1",
            "3Q0035846ABCD",
            "3Q_035846A",
            "ЗQ0035846A",
        ] {
            assert!(HardwarePartNumber::parse(input).is_err(), "{input}");
        }
    }

    #[test]
    fn software_part_number() {
        let vw = SoftwarePartNumber::parse("5G0 919 360 AB").unwrap();
        assert_eq!(vw.as_str(), "5G0919360AB");
        assert_eq!(vw.group(), SoftwarePartGroup::VwGroup);
        let audi = SoftwarePartNumber::parse("8w0.906.961.bc").unwrap();
        assert_eq!(audi.as_str(), "8W0906961BC");
        assert_eq!(audi.group(), SoftwarePartGroup::Audi);
        for input in ["", "3Q0035846A", "5G0919361A", "5G091936", "5G0919360A9"] {
            assert!(SoftwarePartNumber::parse(input).is_err(), "{input}");
        }
    }

    #[test]
    fn mst2_hardware_index() {
        let index = Mst2HardwareIndex::parse("h41").unwrap();
        assert_eq!(index.generation(), 4);
        assert_eq!(index.firmware_series(), "04xx");
        assert_eq!(index.to_string(), "H41");
        assert_eq!(Mst2HardwareIndex::parse(" H 1 3 ").unwrap().generation(), 1);
        let build = Build::parse("P0480T").unwrap();
        assert!(index.accepts(&build));
        assert!(!Mst2HardwareIndex::parse("H31").unwrap().accepts(&build));
        for input in ["", "H6x", "H0x", "H4", "41", "H411", "X41"] {
            assert!(Mst2HardwareIndex::parse(input).is_err(), "{input}");
        }
    }

    #[test]
    fn serde_round_trip() {
        let mu: MuVersion = serde_json::from_str("\"1329\"").unwrap();
        assert_eq!(serde_json::to_string(&mu).unwrap(), "\"MU1329\"");
        let pn: HardwarePartNumber = serde_json::from_str("\"3Q0 035 846 A\"").unwrap();
        assert_eq!(serde_json::to_string(&pn).unwrap(), "\"3Q0035846A\"");
        assert!(serde_json::from_str::<MuVersion>("\"abc\"").is_err());
    }
}
