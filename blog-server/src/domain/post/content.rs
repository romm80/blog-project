use crate::domain::error::DomainError;

#[derive(PartialEq, Debug, Clone)]
pub struct Content(String);

impl Content {
    const MAX_LEN: usize = 100_000;

    pub fn new(content: &str) -> Result<Self, DomainError> {
        let content = content.trim();
        if content.is_empty() {
            return Err(DomainError::Validation("content: is empty".to_string()));
        }

        if content.len() > Self::MAX_LEN {
            return Err(DomainError::Validation("content: too long".to_string()));
        }

        Ok(Self(content.into()))
    }

    pub fn new_unchecked(content: &str) -> Self {
        Self(content.into())
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_content() {
        assert!(Content::new("q").is_ok());
    }

    #[test]
    fn invalid_empty_content() {
        let err = Content::new(" ").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("content: is empty".to_string())
        );
    }

    #[test]
    fn invalid_max_len_content() {
        let err = Content::new("a".repeat(Content::MAX_LEN + 1).as_str()).unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("content: too long".to_string())
        );
    }
}
