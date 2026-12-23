use reqwest::{Error, StatusCode};

pub fn is_transient_http_error(error: &Error) -> bool {
    !error.is_builder()
        && error
            .status()
            .is_none_or(|status| status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error())
}
