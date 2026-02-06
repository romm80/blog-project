use crate::domain::error::DomainError;

#[derive(PartialEq, Debug, Clone)]
pub struct Title(String);

impl Title {
    const MIN_LEN: usize = 3;
    const MAX_LEN: usize = 200;

    pub fn new(title: &str) -> Result<Self, DomainError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(DomainError::Validation("title: is empty".to_string()));
        }

        if title.len() < Self::MIN_LEN {
            return Err(DomainError::Validation("title: too short".to_string()));
        }

        if title.len() > Self::MAX_LEN {
            return Err(DomainError::Validation("title: too long".to_string()));
        }

        Ok(Self(title.into()))
    }

    pub fn new_unchecked(title: &str) -> Self {
        Self(title.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_title() {
        assert!(Title::new("qwe").is_ok());
    }

    #[test]
    fn invalid_min_len_title() {
        let err = Title::new("a".repeat(Title::MIN_LEN - 1).as_str()).unwrap_err();
        assert_eq!(err, DomainError::Validation("title: too short".to_string()));
    }

    #[test]
    fn invalid_max_len_title() {
        let err = Title::new("a".repeat(Title::MAX_LEN + 1).as_str()).unwrap_err();
        assert_eq!(err, DomainError::Validation("title: too long".to_string()));
    }
}
