//! Checks the parser against Creative Commons' own index of legal tools
//! (creativecommons/cc-legal-tools-data, docs/rdf/index.rdf, read 2026-12-17).
//!
//! `supported_urls.txt` holds every tool in that index for the rights this
//! crate models; `unsupported_urls.txt` holds the rest (retired tools such as
//! Sampling, DevNations and the 1.0-only rights combinations).

use cc_license::License;

const SUPPORTED: &str = include_str!("fixtures/supported_urls.txt");
const UNSUPPORTED: &str = include_str!("fixtures/unsupported_urls.txt");

#[test]
fn every_indexed_tool_parses_and_round_trips() {
    let mut count = 0;
    for url in SUPPORTED.lines() {
        let license = License::from_url(url).unwrap_or_else(|e| panic!("{url}: {e}"));
        assert_eq!(license.url(), url);
        assert!(license.is_open(), "{url}");
        count += 1;
    }
    assert_eq!(count, 604);
}

#[test]
fn canonical_url_is_stable_across_spellings() {
    for url in SUPPORTED.lines() {
        let spelled = url
            .replace("https://", "HTTP://www.")
            .replace("/licenses/", "/LICENSES/")
            .trim_end_matches('/')
            .to_uppercase()
            + "?ref=x#y";
        let license = License::from_url(&spelled).unwrap_or_else(|e| panic!("{spelled}: {e}"));
        assert_eq!(license.url(), url);
    }
}

#[test]
fn other_indexed_tools_are_rejected() {
    for url in UNSUPPORTED.lines() {
        assert!(License::from_url(url).is_err(), "{url}");
    }
}

#[test]
fn only_real_ports_are_accepted() {
    for url in [
        // jurisdictions that exist, but not for this version
        "https://creativecommons.org/licenses/by/2.5/de/",
        "https://creativecommons.org/licenses/by/3.0/ar/",
        "https://creativecommons.org/licenses/by/3.0/uk/",
        "https://creativecommons.org/licenses/by/3.0/scotland/",
        // never a Creative Commons jurisdiction code
        "https://creativecommons.org/licenses/by/3.0/gb/",
        "https://creativecommons.org/licenses/by/3.0/xx/",
        // 4.0 and the public domain tools were never ported
        "https://creativecommons.org/licenses/by/4.0/de/",
        "https://creativecommons.org/publicdomain/zero/1.0/de/",
        "https://creativecommons.org/publicdomain/mark/1.0/de/",
        // deeds, legal code and extra segments are not licenses
        "https://creativecommons.org/licenses/by/4.0/deed.en",
        "https://creativecommons.org/licenses/by/4.0/legalcode",
        "https://creativecommons.org/licenses/by/3.0/de/deed.en",
        "https://creativecommons.org/licenses/by/3.0/de/legalcode",
        // 2.1 has no unported form
        "https://creativecommons.org/licenses/by/2.1/",
    ] {
        assert!(License::from_url(url).is_err(), "{url}");
    }
}
