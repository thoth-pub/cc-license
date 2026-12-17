use crate::error::ParseError;
use crate::rights::Rights;
use crate::version::Version;

/// A jurisdiction a Creative Commons license was ported to (or, for `igo`,
/// the intergovernmental organisations port).
#[derive(Debug, PartialEq, Clone, Copy)]
pub(crate) struct Jurisdiction {
    code: &'static str,
    name: &'static str,
}

/// Every jurisdiction code Creative Commons published a port for, with its
/// English name. Source: the Creative Commons legal tools index
/// (creativecommons/cc-legal-tools-data, docs/rdf/index.rdf).
const JURISDICTIONS: &[Jurisdiction] = &[
    j("am", "Armenia"),
    j("ar", "Argentina"),
    j("at", "Austria"),
    j("au", "Australia"),
    j("az", "Azerbaijan"),
    j("be", "Belgium"),
    j("bg", "Bulgaria"),
    j("br", "Brazil"),
    j("ca", "Canada"),
    j("ch", "Switzerland"),
    j("cl", "Chile"),
    j("cn", "China Mainland"),
    j("co", "Colombia"),
    j("cr", "Costa Rica"),
    j("cz", "Czech Republic"),
    j("de", "Germany"),
    j("dk", "Denmark"),
    j("ec", "Ecuador"),
    j("ee", "Estonia"),
    j("eg", "Egypt"),
    j("es", "Spain"),
    j("fi", "Finland"),
    j("fr", "France"),
    j("ge", "Georgia"),
    j("gr", "Greece"),
    j("gt", "Guatemala"),
    j("hk", "Hong Kong"),
    j("hr", "Croatia"),
    j("hu", "Hungary"),
    j("ie", "Ireland"),
    j("igo", "IGO"),
    j("il", "Israel"),
    j("in", "India"),
    j("it", "Italy"),
    j("jp", "Japan"),
    j("kr", "South Korea"),
    j("lu", "Luxembourg"),
    j("mk", "Macedonia"),
    j("mt", "Malta"),
    j("mx", "Mexico"),
    j("my", "Malaysia"),
    j("nl", "Netherlands"),
    j("no", "Norway"),
    j("nz", "New Zealand"),
    j("pe", "Peru"),
    j("ph", "Philippines"),
    j("pl", "Poland"),
    j("pr", "Puerto Rico"),
    j("pt", "Portugal"),
    j("ro", "Romania"),
    j("rs", "Serbia"),
    j("scotland", "UK: Scotland"),
    j("se", "Sweden"),
    j("sg", "Singapore"),
    j("si", "Slovenia"),
    j("th", "Thailand"),
    j("tw", "Taiwan"),
    j("ug", "Uganda"),
    j("uk", "UK: England & Wales"),
    j("us", "United States"),
    j("ve", "Venezuela"),
    j("vn", "Vietnam"),
    j("za", "South Africa"),
];

const PORTS_1_0: &[&str] = &["fi", "il", "nl"];
const PORTS_2_0: &[&str] = &[
    "at", "au", "be", "br", "ca", "cl", "de", "es", "fr", "hr", "it", "jp", "kr", "nl", "pl", "tw",
    "uk", "za",
];
const PORTS_2_1: &[&str] = &["au", "ca", "es", "jp"];
const PORTS_2_5: &[&str] = &[
    "ar", "au", "bg", "br", "ca", "ch", "cn", "co", "dk", "es", "hr", "hu", "il", "in", "it", "mk",
    "mt", "mx", "my", "nl", "pe", "pl", "pt", "scotland", "se", "si", "tw", "za",
];
const PORTS_3_0: &[&str] = &[
    "am", "at", "au", "az", "br", "ca", "ch", "cl", "cn", "cr", "cz", "de", "ec", "ee", "eg", "es",
    "fr", "ge", "gr", "gt", "hk", "hr", "ie", "igo", "it", "lu", "nl", "no", "nz", "ph", "pl",
    "pr", "pt", "ro", "rs", "sg", "th", "tw", "ug", "us", "ve", "vn", "za",
];

const fn j(code: &'static str, name: &'static str) -> Jurisdiction {
    Jurisdiction { code, name }
}

impl Jurisdiction {
    /// The jurisdiction codes Creative Commons published for a license and
    /// version. Empty when the license was never ported in that version.
    pub(crate) fn ports(rights: &Rights, version: &Version) -> &'static [&'static str] {
        match (rights, version) {
            (Rights::Zero | Rights::Mark, _) => &[],
            // Creative Commons published this 1.0 license as "by-nd-nc" and
            // ported it under that name only.
            (Rights::ByNcNd, Version::One) => &[],
            (_, Version::One) => PORTS_1_0,
            (_, Version::Two) => PORTS_2_0,
            (_, Version::TwoOne) => PORTS_2_1,
            (_, Version::TwoFive) => PORTS_2_5,
            (_, Version::Three) => PORTS_3_0,
            (_, Version::Four) => &[],
        }
    }

    /// Look up a port of a license. `code` must be lower case.
    pub(crate) fn port(rights: &Rights, version: &Version, code: &str) -> Result<Self, ParseError> {
        if !Self::ports(rights, version).contains(&code) {
            return Err(ParseError::InvalidJurisdiction);
        }
        JURISDICTIONS
            .iter()
            .find(|jurisdiction| jurisdiction.code == code)
            .copied()
            .ok_or(ParseError::InvalidJurisdiction)
    }

    pub(crate) fn code(&self) -> &'static str {
        self.code
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_port_has_a_name() {
        for ports in [PORTS_1_0, PORTS_2_0, PORTS_2_1, PORTS_2_5, PORTS_3_0] {
            for code in ports {
                assert!(
                    JURISDICTIONS.iter().any(|j| j.code == *code),
                    "no name for {code}"
                );
            }
        }
    }

    #[test]
    fn every_name_is_a_port() {
        for jurisdiction in JURISDICTIONS {
            assert!(
                [PORTS_1_0, PORTS_2_0, PORTS_2_1, PORTS_2_5, PORTS_3_0]
                    .iter()
                    .any(|ports| ports.contains(&jurisdiction.code)),
                "{} is never used",
                jurisdiction.code
            );
        }
    }

    #[test]
    fn port_counts_match_creative_commons() {
        assert_eq!(PORTS_1_0.len(), 3);
        assert_eq!(PORTS_2_0.len(), 18);
        assert_eq!(PORTS_2_1.len(), 4);
        assert_eq!(PORTS_2_5.len(), 28);
        assert_eq!(PORTS_3_0.len(), 43);
    }

    #[test]
    fn ports_are_per_version() {
        assert!(Jurisdiction::port(&Rights::By, &Version::Three, "de").is_ok());
        assert_eq!(
            Jurisdiction::port(&Rights::By, &Version::TwoFive, "de"),
            Err(ParseError::InvalidJurisdiction)
        );
        assert_eq!(
            Jurisdiction::port(&Rights::By, &Version::Four, "de"),
            Err(ParseError::InvalidJurisdiction)
        );
        assert_eq!(
            Jurisdiction::port(&Rights::Zero, &Version::One, "nl"),
            Err(ParseError::InvalidJurisdiction)
        );
        assert_eq!(
            Jurisdiction::port(&Rights::ByNcNd, &Version::One, "nl"),
            Err(ParseError::InvalidJurisdiction)
        );
    }
}
