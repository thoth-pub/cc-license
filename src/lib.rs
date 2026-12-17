mod error;
mod jurisdiction;
mod nomenclature;
mod rights;
mod version;

pub use crate::error::ParseError;
use crate::jurisdiction::Jurisdiction;
use crate::nomenclature::Nomenclature;
use crate::rights::Rights;
use crate::version::Version;
use regex::Regex;
use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

// ASCII-only case folding (`-u`): Unicode folding would let lookalike letters
// such as U+017F (long s) or U+212A (Kelvin sign) match the host and path.
const CC_REGEX: &str = r"^(?i-u:https?://(www\.)?creativecommons\.org/(?P<path>licenses|publicdomain))/(?P<rights>[^/?#]+)/(?P<version>[^/?#]+)(/(?P<jurisdiction>[^/?#]+))?/?([?#].*)?$";

fn cc_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(CC_REGEX).unwrap())
}

#[derive(Debug, PartialEq)]
pub struct License {
    rights: Rights,
    version: Version,
    jurisdiction: Option<Jurisdiction>,
}

impl License {
    /// Parse a Creative Commons license from a URL
    ///
    /// # Example
    ///
    /// ```rust
    /// # use cc_license::ParseError;
    /// use cc_license::License;
    ///
    /// # fn run() -> Result<(), ParseError> {    ///
    /// let license = License::from_url("https://creativecommons.org/licenses/by-nc-sa/4.0/")?;
    /// assert_eq!(license.to_string(), "Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International license (CC BY-NC-SA 4.0).".to_string());
    /// # Ok(())
    /// # }
    /// # run().unwrap();
    /// ```
    pub fn from_url(url: &str) -> Result<Self, ParseError> {
        let captures = cc_regex().captures(url).ok_or(ParseError::InvalidUrl)?;
        let rights = captures
            .name("rights")
            .ok_or(ParseError::InvalidUrl)
            .and_then(|r| Rights::from_str(&r.as_str().to_ascii_lowercase()))?;
        let version = captures
            .name("version")
            .ok_or(ParseError::InvalidUrl)
            .and_then(|v| Version::from_str(&v.as_str().to_ascii_lowercase()))?;

        let public_domain_path = captures
            .name("path")
            .is_some_and(|p| p.as_str().eq_ignore_ascii_case("publicdomain"));
        if public_domain_path != rights.is_public_domain_tool() {
            return Err(ParseError::InvalidPublicDomainPath);
        }
        if rights.is_public_domain_tool() && version != Version::One {
            return Err(ParseError::InvalidPublicDomainVersion);
        }
        let jurisdiction = match captures.name("jurisdiction") {
            Some(code) => Some(Jurisdiction::port(
                &rights,
                &version,
                &code.as_str().to_ascii_lowercase(),
            )?),
            // Version 2.1 only exists as jurisdiction ports
            None if version == Version::TwoOne => return Err(ParseError::MissingJurisdiction),
            None => None,
        };

        Ok(License {
            rights,
            version,
            jurisdiction,
        })
    }

    /// Obtain the canonical URL of the license: `https`, no `www`, lower
    /// case, with a trailing slash and without query or fragment.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use cc_license::ParseError;
    /// use cc_license::License;
    ///
    /// # fn run() -> Result<(), ParseError> {
    /// let license = License::from_url("HTTP://www.creativecommons.org/licenses/BY-NC/3.0/DE?ref=x")?;
    /// assert_eq!(license.url(), "https://creativecommons.org/licenses/by-nc/3.0/de/".to_string());
    /// # Ok(())
    /// # }
    /// # run().unwrap();
    /// ```
    pub fn url(&self) -> String {
        let path = if self.rights.is_public_domain_tool() {
            "publicdomain"
        } else {
            "licenses"
        };
        let mut url = format!(
            "https://creativecommons.org/{}/{}/{}/",
            path,
            self.rights.url_segment(),
            self.version
        );
        if let Some(jurisdiction) = &self.jurisdiction {
            url.push_str(jurisdiction.code());
            url.push('/');
        }
        url
    }

    /// Obtain the code of the jurisdiction a license was ported to, as it
    /// appears in the license URL, if any.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use cc_license::ParseError;
    /// use cc_license::License;
    ///
    /// # fn run() -> Result<(), ParseError> {
    /// let ported = License::from_url("https://creativecommons.org/licenses/by/3.0/de/")?;
    /// assert_eq!(ported.jurisdiction(), Some("de".to_string()));
    /// let unported = License::from_url("https://creativecommons.org/licenses/by/3.0/")?;
    /// assert_eq!(unported.jurisdiction(), None);
    /// # Ok(())
    /// # }
    /// # run().unwrap();
    /// ```
    pub fn jurisdiction(&self) -> Option<String> {
        self.jurisdiction.map(|j| j.code().to_string())
    }

    /// Obtain the abbreviated rights string from a license
    ///
    /// # Example
    ///
    /// ```rust
    /// # use cc_license::ParseError;
    /// use cc_license::License;
    ///
    /// # fn run() -> Result<(), ParseError> {    ///
    /// let license = License::from_url("https://creativecommons.org/licenses/by/4.0/")?;
    /// assert_eq!(license.rights(), "CC BY".to_string());
    /// # Ok(())
    /// # }
    /// # run().unwrap();
    /// ```
    pub fn rights(&self) -> String {
        self.rights.to_string()
    }

    /// Obtain the rights string from a license
    ///
    /// # Example
    ///
    /// ```rust
    /// # use cc_license::ParseError;
    /// use cc_license::License;
    ///
    /// # fn run() -> Result<(), ParseError> {    ///
    /// let license = License::from_url("https://creativecommons.org/licenses/by-nc-sa/4.0/")?;
    /// assert_eq!(license.rights_full(), "Attribution-NonCommercial-ShareAlike".to_string());
    /// # Ok(())
    /// # }
    /// # run().unwrap();
    /// ```
    pub fn rights_full(&self) -> String {
        self.rights.full_text().to_string()
    }

    /// Obtain the version string from a license
    ///
    /// # Example
    ///
    /// ```rust
    /// # use cc_license::ParseError;
    /// use cc_license::License;
    ///
    /// # fn run() -> Result<(), ParseError> {    ///
    /// let license = License::from_url("https://creativecommons.org/licenses/by/4.0/")?;
    /// assert_eq!(license.version(), "4.0".to_string());
    /// # Ok(())
    /// # }
    /// # run().unwrap();
    /// ```
    pub fn version(&self) -> String {
        self.version.to_string()
    }

    /// Obtain the abbreviation of the license
    ///
    /// # Example
    ///
    /// ```rust
    /// # use cc_license::ParseError;
    /// use cc_license::License;
    ///
    /// # fn run() -> Result<(), ParseError> {    ///
    /// let license = License::from_url("https://creativecommons.org/licenses/by-nc/4.0/")?;
    /// assert_eq!(license.short(), "CC BY-NC 4.0".to_string());
    /// # Ok(())
    /// # }
    /// # run().unwrap();
    /// ```
    pub fn short(&self) -> String {
        match &self.jurisdiction {
            Some(jurisdiction) => format!(
                "{} {} {}",
                self.rights,
                self.version,
                jurisdiction.code().to_uppercase()
            ),
            None => format!("{} {}", self.rights, self.version),
        }
    }

    /// Whether the license is recognised as open.
    ///
    /// Currently every license this crate can parse is treated as open: all
    /// Creative Commons licenses, including the NonCommercial and
    /// NoDerivatives variants and the jurisdiction ports, CC0 and the Public
    /// Domain Mark. This is a policy choice (Thoth, 2026-12-17), made per
    /// license in one place so that licenses added later can be marked not
    /// open.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use cc_license::ParseError;
    /// use cc_license::License;
    ///
    /// # fn run() -> Result<(), ParseError> {
    /// let license = License::from_url("https://creativecommons.org/licenses/by-nc-nd/4.0/")?;
    /// assert!(license.is_open());
    /// # Ok(())
    /// # }
    /// # run().unwrap();
    /// ```
    pub fn is_open(&self) -> bool {
        self.rights.is_open()
    }

    /// Whether a license URL is recognised as an open license.
    ///
    /// Returns `false` for anything `from_url` rejects, including an empty
    /// string, a non-Creative Commons URL and an unsupported version. `false`
    /// means the URL is not recognised, not that the license is restricted.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cc_license::License;
    ///
    /// assert!(License::is_open_url("https://creativecommons.org/publicdomain/zero/1.0/"));
    /// assert!(!License::is_open_url("https://example.org/licence"));
    /// ```
    pub fn is_open_url(url: &str) -> bool {
        Self::from_url(url).is_ok_and(|license| license.is_open())
    }
}

impl From<&License> for Nomenclature {
    fn from(license: &License) -> Self {
        if let Some(jurisdiction) = &license.jurisdiction {
            return Nomenclature::Ported(jurisdiction.name());
        }
        match license.rights {
            Rights::Zero | Rights::Mark => Nomenclature::Universal,
            _ => match license.version {
                Version::One => Nomenclature::Generic,
                Version::Two => Nomenclature::Generic,
                // 2.1 only exists as ports, which return above
                Version::TwoOne => Nomenclature::Generic,
                Version::TwoFive => Nomenclature::Generic,
                Version::Three => Nomenclature::Unported,
                Version::Four => Nomenclature::International,
            },
        }
    }
}

impl fmt::Display for License {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The Public Domain Mark is a label, not a license
        let kind = if self.rights == Rights::Mark {
            ""
        } else {
            " license"
        };
        write!(
            f,
            "Creative Commons {} {} {}{} ({}).",
            self.rights_full(),
            self.version,
            Nomenclature::from(self),
            kind,
            self.short(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_url() {
        assert_eq!(
            License::from_url("https://creativecommons.org/licenses/by/4.0/").unwrap(),
            License {
                rights: Rights::By,
                version: Version::Four,
                jurisdiction: None,
            }
        );
        assert_eq!(
            License::from_url("https://creativecommons.org/licenses/by-nc/1.0/").unwrap(),
            License {
                rights: Rights::ByNc,
                version: Version::One,
                jurisdiction: None,
            }
        );
        assert_eq!(
            License::from_url("http://creativecommons.org/licenses/by-nc-sa/4.0/").unwrap(),
            License {
                rights: Rights::ByNcSa,
                version: Version::Four,
                jurisdiction: None,
            }
        );
        assert_eq!(
            License::from_url("https://creativecommons.org/licenses/by-nc-nd/3.0").unwrap(),
            License {
                rights: Rights::ByNcNd,
                version: Version::Three,
                jurisdiction: None,
            }
        );
        assert_eq!(
            License::from_url("https://creativecommons.org/publicdomain/zero/1.0/").unwrap(),
            License {
                rights: Rights::Zero,
                version: Version::One,
                jurisdiction: None,
            }
        );

        assert!(License::from_url("creativecommons.org/licenses/by/1.0/").is_err());
        assert!(License::from_url("https://creativecommons.org/licenses/by/").is_err());
        assert_eq!(
            License::from_url("https://creativecommons.org/licenses/attribution/4.0/"),
            Err(ParseError::InvalidRights)
        );
        assert_eq!(
            License::from_url("https://creativecommons.org/licenses/by/5.0/"),
            Err(ParseError::InvalidVersion)
        );
        assert_eq!(
            License::from_url("https://creativecommons.org/publicdomain/zero/2.0/"),
            Err(ParseError::InvalidPublicDomainVersion)
        );
    }

    #[test]
    fn test_to_string() {
        let mut test_license = License {
            rights: Rights::By,
            version: Version::One,
            jurisdiction: None,
        };
        assert_eq!(
            test_license.to_string(),
            "Creative Commons Attribution 1.0 Generic license (CC BY 1.0).".to_string()
        );
        test_license = License {
            rights: Rights::By,
            version: Version::Two,
            jurisdiction: None,
        };
        assert_eq!(
            test_license.to_string(),
            "Creative Commons Attribution 2.0 Generic license (CC BY 2.0).".to_string()
        );
        test_license = License {
            rights: Rights::By,
            version: Version::TwoFive,
            jurisdiction: None,
        };
        assert_eq!(
            test_license.to_string(),
            "Creative Commons Attribution 2.5 Generic license (CC BY 2.5).".to_string()
        );
        test_license = License {
            rights: Rights::By,
            version: Version::Three,
            jurisdiction: None,
        };
        assert_eq!(
            test_license.to_string(),
            "Creative Commons Attribution 3.0 Unported license (CC BY 3.0).".to_string()
        );
        test_license = License {
            rights: Rights::By,
            version: Version::Four,
            jurisdiction: None,
        };
        assert_eq!(
            test_license.to_string(),
            "Creative Commons Attribution 4.0 International license (CC BY 4.0).".to_string()
        );
        test_license = License {
            rights: Rights::ByNc,
            version: Version::Four,
            jurisdiction: None,
        };
        assert_eq!(
            test_license.to_string(),
            "Creative Commons Attribution-NonCommercial 4.0 International license (CC BY-NC 4.0)."
                .to_string()
        );
        test_license = License {
            rights: Rights::ByNd,
            version: Version::Four,
            jurisdiction: None,
        };
        assert_eq!(
            test_license.to_string(),
            "Creative Commons Attribution-NoDerivatives 4.0 International license (CC BY-ND 4.0)."
                .to_string()
        );
        test_license = License {
            rights: Rights::BySa,
            version: Version::Four,
            jurisdiction: None,
        };
        assert_eq!(
            test_license.to_string(),
            "Creative Commons Attribution-ShareAlike 4.0 International license (CC BY-SA 4.0)."
                .to_string()
        );
        test_license = License {
            rights: Rights::ByNcSa,
            version: Version::Four,
            jurisdiction: None,
        };
        assert_eq!(test_license.to_string(), "Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International license (CC BY-NC-SA 4.0).".to_string());
        test_license = License {
            rights: Rights::ByNcNd,
            version: Version::Four,
            jurisdiction: None,
        };
        assert_eq!(test_license.to_string(), "Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International license (CC BY-NC-ND 4.0).".to_string());
        test_license = License {
            rights: Rights::Zero,
            version: Version::One,
            jurisdiction: None,
        };
        assert_eq!(
            test_license.to_string(),
            "Creative Commons CC0 1.0 Universal license (CC0 1.0).".to_string()
        );
    }

    #[test]
    fn open_licenses() {
        for url in [
            "https://creativecommons.org/licenses/by/4.0/",
            "https://creativecommons.org/licenses/by-sa/3.0",
            "https://creativecommons.org/licenses/by-nd/2.5/",
            "https://creativecommons.org/licenses/by-nc/4.0/",
            "https://creativecommons.org/licenses/by-nc-sa/4.0/",
            "https://creativecommons.org/licenses/by-nc-nd/4.0/",
            "https://creativecommons.org/publicdomain/zero/1.0/",
        ] {
            assert!(License::is_open_url(url), "{url}");
            assert!(License::from_url(url).unwrap().is_open(), "{url}");
        }
    }

    #[test]
    fn url_matching_ignores_case_query_and_fragment() {
        for url in [
            "HTTPS://CreativeCommons.org/licenses/BY/4.0/",
            "https://creativecommons.org/licenses/by/4.0/?ref=chooser-v1",
            "https://creativecommons.org/licenses/by/4.0#section",
            "http://www.creativecommons.org/licenses/by-nc/4.0",
        ] {
            assert!(License::is_open_url(url), "{url}");
        }
        let license =
            License::from_url("HTTPS://creativecommons.org/licenses/By-Sa/4.0/?x=1").unwrap();
        assert_eq!(license.short(), "CC BY-SA 4.0");
    }

    #[test]
    fn unrecognised_urls_are_not_open() {
        for url in [
            "",
            "https://example.org/licence",
            "https://creativecommons.org/licenses/by/9.9/",
            "https://creativecommons.org/publicdomain/zero/4.0/",
            "https://creativecommons.org/licenses/by/4.0/extra",
            "https://creativecommons.org/licenses/by/4.0/extra/more",
            "https://creativecommons.org.evil.example/licenses/by/4.0/",
        ] {
            assert!(!License::is_open_url(url), "{url}");
        }
    }

    #[test]
    fn lookalike_letters_are_rejected() {
        for url in [
            "https://creativecommon\u{17f}.org/licenses/by/4.0/",
            "http\u{17f}://creativecommons.org/licenses/by/4.0/",
            "https://creativecommons.org/licen\u{17f}es/by/4.0/",
            "https://creativecommons.org/licenses/by/2.0/u\u{212a}/",
            "https://creativecommons.org/publicdomain/mar\u{212a}/1.0/",
        ] {
            assert!(License::from_url(url).is_err(), "{url}");
        }
    }

    #[test]
    fn port_names() {
        for (url, name) in [
            ("by/3.0/de/", "Creative Commons Attribution 3.0 Germany license (CC BY 3.0 DE)."),
            ("by-sa/2.5/scotland/", "Creative Commons Attribution-ShareAlike 2.5 UK: Scotland license (CC BY-SA 2.5 SCOTLAND)."),
            ("by-nc/3.0/igo/", "Creative Commons Attribution-NonCommercial 3.0 IGO license (CC BY-NC 3.0 IGO)."),
            ("by-nd/1.0/nl/", "Creative Commons Attribution-NoDerivatives 1.0 Netherlands license (CC BY-ND 1.0 NL)."),
            ("by-nc-sa/2.1/au/", "Creative Commons Attribution-NonCommercial-ShareAlike 2.1 Australia license (CC BY-NC-SA 2.1 AU)."),
        ] {
            let license =
                License::from_url(&format!("https://creativecommons.org/licenses/{url}")).unwrap();
            assert_eq!(license.to_string(), name);
        }
    }

    #[test]
    fn jurisdiction_ports() {
        let license =
            License::from_url("https://creativecommons.org/licenses/by-nc-nd/3.0/es/").unwrap();
        assert_eq!(license.jurisdiction(), Some("es".to_string()));
        assert_eq!(license.short(), "CC BY-NC-ND 3.0 ES");
        assert_eq!(license.rights(), "CC BY-NC-ND");
        assert_eq!(license.version(), "3.0");
        assert_eq!(
            license.to_string(),
            "Creative Commons Attribution-NonCommercial-NoDerivatives 3.0 Spain license (CC BY-NC-ND 3.0 ES)."
        );
        assert!(license.is_open());

        let license = License::from_url("http://creativecommons.org/licenses/by/2.0/UK").unwrap();
        assert_eq!(
            license.url(),
            "https://creativecommons.org/licenses/by/2.0/uk/"
        );
        assert_eq!(
            license.to_string(),
            "Creative Commons Attribution 2.0 UK: England & Wales license (CC BY 2.0 UK)."
        );

        let license =
            License::from_url("https://creativecommons.org/licenses/by/3.0/igo/").unwrap();
        assert_eq!(license.short(), "CC BY 3.0 IGO");

        let license =
            License::from_url("https://creativecommons.org/licenses/by-sa/2.1/jp/").unwrap();
        assert_eq!(license.short(), "CC BY-SA 2.1 JP");

        assert_eq!(
            License::from_url("https://creativecommons.org/licenses/by/2.5/de/"),
            Err(ParseError::InvalidJurisdiction)
        );
        assert_eq!(
            License::from_url("https://creativecommons.org/licenses/by/4.0/deed.en"),
            Err(ParseError::InvalidJurisdiction)
        );
        assert_eq!(
            License::from_url("https://creativecommons.org/licenses/by/2.1/"),
            Err(ParseError::MissingJurisdiction)
        );
        assert_eq!(
            License::from_url("https://creativecommons.org/licenses/by/3.0/de/extra"),
            Err(ParseError::InvalidUrl)
        );
    }

    #[test]
    fn public_domain_mark() {
        let license =
            License::from_url("https://creativecommons.org/publicdomain/mark/1.0/").unwrap();
        assert_eq!(license.short(), "PDM 1.0");
        assert_eq!(license.rights_full(), "Public Domain Mark");
        assert_eq!(
            license.to_string(),
            "Creative Commons Public Domain Mark 1.0 Universal (PDM 1.0)."
        );
        assert_eq!(
            license.url(),
            "https://creativecommons.org/publicdomain/mark/1.0/"
        );
        assert!(license.is_open());
        // The mark is not CC0
        assert_ne!(
            license,
            License::from_url("https://creativecommons.org/publicdomain/zero/1.0/").unwrap()
        );
        assert_eq!(
            License::from_url("https://creativecommons.org/publicdomain/mark/2.0/"),
            Err(ParseError::InvalidPublicDomainVersion)
        );
    }

    #[test]
    fn public_domain_tools_and_licenses_keep_their_paths() {
        for url in [
            "https://creativecommons.org/licenses/zero/1.0/",
            "https://creativecommons.org/licenses/mark/1.0/",
            "https://creativecommons.org/publicdomain/by/4.0/",
        ] {
            assert_eq!(
                License::from_url(url),
                Err(ParseError::InvalidPublicDomainPath),
                "{url}"
            );
        }
    }

    #[test]
    fn canonical_url() {
        for (given, canonical) in [
            (
                "https://creativecommons.org/licenses/by/4.0/",
                "https://creativecommons.org/licenses/by/4.0/",
            ),
            (
                "HTTP://WWW.CreativeCommons.org/licenses/BY-NC-SA/4.0?ref=chooser#x",
                "https://creativecommons.org/licenses/by-nc-sa/4.0/",
            ),
            (
                "http://creativecommons.org/publicdomain/zero/1.0",
                "https://creativecommons.org/publicdomain/zero/1.0/",
            ),
        ] {
            assert_eq!(License::from_url(given).unwrap().url(), canonical);
        }
    }

    #[test]
    fn to_nomenclature() {
        let mut test_license = License {
            rights: Rights::By,
            version: Version::One,
            jurisdiction: None,
        };
        assert_eq!(Nomenclature::from(&test_license), Nomenclature::Generic);
        test_license = License {
            rights: Rights::By,
            version: Version::Two,
            jurisdiction: None,
        };
        assert_eq!(Nomenclature::from(&test_license), Nomenclature::Generic);
        test_license = License {
            rights: Rights::By,
            version: Version::TwoFive,
            jurisdiction: None,
        };
        assert_eq!(Nomenclature::from(&test_license), Nomenclature::Generic);
        test_license = License {
            rights: Rights::By,
            version: Version::Three,
            jurisdiction: None,
        };
        assert_eq!(Nomenclature::from(&test_license), Nomenclature::Unported);
        test_license = License {
            rights: Rights::By,
            version: Version::Four,
            jurisdiction: None,
        };
        assert_eq!(
            Nomenclature::from(&test_license),
            Nomenclature::International
        );
        test_license = License {
            rights: Rights::Zero,
            version: Version::One,
            jurisdiction: None,
        };
        assert_eq!(Nomenclature::from(&test_license), Nomenclature::Universal);
    }
}
