use std::fmt;

#[derive(Debug, PartialEq)]
pub(crate) enum Nomenclature {
    Generic,
    Unported,
    International,
    Universal,
    /// A jurisdiction port, named after its jurisdiction
    Ported(&'static str),
}

impl fmt::Display for Nomenclature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let nomenclature = match self {
            Nomenclature::Generic => "Generic",
            Nomenclature::Unported => "Unported",
            Nomenclature::International => "International",
            Nomenclature::Universal => "Universal",
            Nomenclature::Ported(name) => name,
        };
        write!(f, "{}", nomenclature)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_string() {
        assert_eq!(format!("{}", Nomenclature::Generic), "Generic".to_string());
        assert_eq!(
            format!("{}", Nomenclature::Unported),
            "Unported".to_string()
        );
        assert_eq!(
            format!("{}", Nomenclature::International),
            "International".to_string()
        );
        assert_eq!(
            format!("{}", Nomenclature::Universal),
            "Universal".to_string()
        );
        assert_eq!(
            format!("{}", Nomenclature::Ported("Germany")),
            "Germany".to_string()
        );
    }
}
