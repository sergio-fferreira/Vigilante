use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Hash, Eq)]
pub struct OwnerFilter(pub Option<String>);

impl OwnerFilter {
    pub fn into_value(self) -> Option<String> {
        self.0
    }
}

impl FromStr for OwnerFilter {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Ok(OwnerFilter(None))
        } else {
            Ok(OwnerFilter(Some(s.to_string())))
        }
    }
}
