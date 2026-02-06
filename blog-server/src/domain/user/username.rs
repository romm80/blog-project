use crate::domain::error::DomainError;

#[derive(Debug)]
pub struct Username(String);

impl Username {
    const MIN_LEN: usize = 3;
    const MAX_LEN: usize = 32;

    pub fn new(username: &str) -> Result<Self, DomainError> {
        let v = username.trim();

        if v.len() < Username::MIN_LEN {
            return Err(DomainError::Validation("username: too short".to_string()));
        };

        if v.len() > Username::MAX_LEN {
            return Err(DomainError::Validation("username: too long".to_string()));
        }

        if !v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(DomainError::Validation(
                "username: ASCII letters, digits and underscore only".to_string(),
            ));
        }

        Ok(Self(v.into()))
    }

    pub fn new_unchecked(username: String) -> Self {
        Self(username)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn valid_username() {
        assert!(Username::new("user_123").is_ok());
        assert!(Username::new("test_user_42").is_ok());
        assert!(Username::new("_underscore_").is_ok());
    }

    #[test]
    fn invalid_min_len_username() {
        let err = Username::new("a".repeat(Username::MIN_LEN - 1).as_str()).unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("username: too short".to_string())
        );
    }

    #[test]
    fn invalid_max_len_username() {
        let err = Username::new("a".repeat(Username::MAX_LEN + 1).as_str()).unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("username: too long".to_string())
        );
    }

    #[test]
    fn invalid_chars_username() {
        let err = Username::new("user@name").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation(
                "username: ASCII letters, digits and underscore only".to_string()
            )
        );
    }
}
