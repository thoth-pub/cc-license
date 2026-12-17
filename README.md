cc_license
=====
A Rust library for parsing Creative Commons license URLs.

[![Build status](https://github.com/thoth-pub/cc-license/workflows/test-and-check/badge.svg)](https://github.com/thoth-pub/cc-license/actions)
[![Crates.io](https://img.shields.io/crates/v/cc_license.svg)](https://crates.io/crates/cc_license)

### Usage

To bring this crate into your repository, either add `cc_license` to your
`Cargo.toml`, or run `cargo add cc_license`.

Here's an example parsing a CC license URL:

```rust
use cc_license::License;

fn main() {
    let license = License::from_url("https://creativecommons.org/licenses/by-nc-sa/4.0/")?;

    assert_eq!(license.to_string(), "Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International license (CC BY-NC-SA 4.0).".to_string());
    assert_eq!(license.rights(), "CC BY-NC-SA".to_string());
    assert_eq!(license.rights_full(), "Attribution-NonCommercial-ShareAlike".to_string());
    assert_eq!(license.version(), "4.0".to_string());
    assert_eq!(license.short(), "CC BY-NC 4.0".to_string());
}
```

### Supported licenses

The crate recognises these tools as Creative Commons published them:

- the six licenses (BY, BY-SA, BY-ND, BY-NC, BY-NC-SA, BY-NC-ND) in versions 1.0, 2.0, 2.5, 3.0 and 4.0;
- their jurisdiction ports, such as `https://creativecommons.org/licenses/by/3.0/de/`. Only ports that exist are accepted: `by/3.0/de/` parses, `by/2.5/de/` does not. Version 2.1 exists only as ports;
- CC0 1.0 and the Public Domain Mark 1.0, which are distinct tools.

One exception is kept for compatibility: `by-nc-nd/1.0/` parses, although Creative Commons published that 1.0 license as `by-nd-nc`. It has no ports.

Deed and legal code URLs (`.../deed.en`, `.../legalcode`) are not license URLs and are rejected.

`License::url()` returns the canonical URL of whatever spelling was parsed:

```rust
let license = License::from_url("HTTP://www.creativecommons.org/licenses/BY-NC/3.0/DE?ref=x")?;
assert_eq!(license.url(), "https://creativecommons.org/licenses/by-nc/3.0/de/");
assert_eq!(license.short(), "CC BY-NC 3.0 DE");
assert_eq!(license.jurisdiction(), Some("de".to_string()));
```

`License::is_open()` says whether a license counts as open. Every tool above currently does.
