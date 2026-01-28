use crate::domain::error::DomainError;

#[derive(Debug)]
pub struct Email(String);

impl Email {
    pub fn new(email: &str) -> Result<Self, DomainError> {
        let v = email.trim().to_lowercase();

        let parts = v.split('@').collect::<Vec<_>>();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            return Err(DomainError::Validation(
                "email: invalid email address".to_string(),
            ));
        };

        Ok(Self(v))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn valid_email() {
        assert!(Email::new("qwerty@asd.sd").is_ok());
    }

    #[test]
    fn invalid_email_empty() {
        let err = Email::new("  ").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("email: invalid email address".to_string())
        );
    }

    #[test]
    fn invalid_email_missing_at_sign() {
        let err = Email::new("asdfafd").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("email: invalid email address".to_string())
        );
    }

    #[test]
    fn invalid_email_empty_before_at_sign() {
        let err = Email::new("@asdfafd").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("email: invalid email address".to_string())
        );
    }

    #[test]
    fn invalid_email_empty_after_at_sign() {
        let err = Email::new("asdfafd@").unwrap_err();
        assert_eq!(
            err,
            DomainError::Validation("email: invalid email address".to_string())
        );
    }
}
