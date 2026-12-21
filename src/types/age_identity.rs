use AgeIdentity::*;
use age::{pq, x25519};
use core::str::FromStr;
use thiserror::Error;

pub enum AgeIdentity {
    Pq(pq::Identity),
    X25519(x25519::Identity),
}

impl FromStr for AgeIdentity {
    type Err = FromStrForAgeIdentityError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        use FromStrForAgeIdentityError::*;
        match (input.parse::<pq::Identity>(), input.parse::<x25519::Identity>()) {
            (Ok(identity), _) => Ok(Pq(identity)),
            (_, Ok(identity)) => Ok(X25519(identity)),
            (Err(pq_reason), Err(x25519_reason)) => Err(ParseFailed {
                pq_reason: String::from(pq_reason),
                x25519_reason: String::from(x25519_reason),
            }),
        }
    }
}

#[derive(Error, Debug)]
pub enum FromStrForAgeIdentityError {
    #[error("not a post-quantum key ({pq_reason}) and not an X25519 key ({x25519_reason})")]
    ParseFailed { pq_reason: String, x25519_reason: String },
}
