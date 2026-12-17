use std::error::Error;
use std::fmt;

macro_rules! errors {
    ($($name: ident => $description: expr,)+) => {
        /// Errors that can occur during parsing.
        #[derive(PartialEq, Eq, Clone, Copy, Debug)]
        pub enum ParseError {
            $(
                $name,
            )+
        }

        impl fmt::Display for ParseError {
            fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
                match *self {
                    $(
                        ParseError::$name => fmt.write_str($description),
                    )+
                }
            }
        }
    }
}

impl Error for ParseError {}

errors! {
    InvalidUrl => "Invalid URL",
    InvalidRights => "Invalid rights string",
    InvalidVersion => "Invalid version string",
    InvalidJurisdiction => "Invalid jurisdiction for this license and version",
    InvalidPublicDomainVersion => "The version of public domain tools must be 1.0",
    InvalidPublicDomainPath => "Public domain tools and licenses use different URL paths",
    MissingJurisdiction => "This license version was only published for specific jurisdictions",
}
