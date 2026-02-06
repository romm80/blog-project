use crate::domain::error::DomainError;
use std::fmt::Debug;

pub struct Password(String);

impl Debug for Password {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("***")
    }
}

impl Password {
    const MIN_LEN: usize = 8;

    pub fn new(password: &str) -> Result<Self, DomainError> {
        let v = password.trim();

        if v.len() < Password::MIN_LEN {
            return Err(DomainError::Validation(
                "password: password too short".to_string(),
            ));
        }

        if !v.chars().any(|c| c.is_uppercase()) {
            return Err(DomainError::Validation(
                "password: must contain uppercase letter".to_string(),
            ));
        }

        if !v.chars().any(|c| c.is_lowercase()) {
            return Err(DomainError::Validation(
                "password: must contain lowercase letter".to_string(),
            ));
        }

        if !v.chars().any(|c| c.is_ascii_digit()) {
            return Err(DomainError::Validation(
                "password: must contain digit".to_string(),
            ));
        }

        Ok(Self(v.to_string()))
    }

    pub fn new_unchecked(password: String) -> Self {
        Self(password)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn valid_password() {
        assert!(Password::new("123QWEas").is_ok());
    }

    #[test]
    fn invalid_min_len_password() {
        let err = Password::new("123Qas").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("password: password too short".to_string())
        );
    }

    #[test]
    fn invalid_uppercase_password() {
        let err = Password::new("123sdfas").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("password: must contain uppercase letter".to_string())
        );
    }

    #[test]
    fn invalid_lowercase_password() {
        let err = Password::new("123QSDFSD").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("password: must contain lowercase letter".to_string())
        );
    }

    #[test]
    fn invalid_digit_password() {
        let err = Password::new("xcvvQASDADS").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("password: must contain digit".to_string())
        );
    }
}
