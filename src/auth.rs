use base64::{engine::general_purpose, Engine as _};
use hyper::{Body, Request, Response, StatusCode};

pub struct AuthConfig {
    pub username: String,
    pub password: String,
}

impl AuthConfig {
    pub fn new(username: &str, password: &str) -> Self {
        Self {
            username: username.to_string(),
            password: password.to_string(),
        }
    }

    pub fn authenticate(&self, req: &Request<Body>) -> bool {
        let auth_header = match req.headers().get("proxy-authorization") {
            Some(h) => match h.to_str() {
                Ok(s) => s,
                Err(_) => return false,
            },
            None => return false,
        };

        if !auth_header.starts_with("Basic ") {
            return false;
        }

        let credentials_base64 = &auth_header["Basic ".len()..];
        let credentials = match general_purpose::STANDARD.decode(credentials_base64) {
            Ok(c) => String::from_utf8_lossy(&c).to_string(),
            Err(_) => return false,
        };

        let parts: Vec<&str> = credentials.splitn(2, ':').collect();
        if parts.len() != 2 {
            return false;
        }

        let username = parts[0];
        let password = parts[1];

        username == self.username && password == self.password
    }

    pub fn unauthorized_response() -> Response<Body> {
        Response::builder()
            .status(StatusCode::PROXY_AUTHENTICATION_REQUIRED)
            .header("Proxy-Authenticate", "Basic realm=\"Proxy\"")
            .body(Body::from("Proxy Authentication Required"))
            .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{engine::general_purpose, Engine as _};
    use hyper::{Body, Request};

    #[test]
    fn test_authenticate_valid_credentials() {
        let auth_config = AuthConfig::new("testuser", "testpass");
        
        let credentials = "testuser:testpass";
        let credentials_base64 = general_purpose::STANDARD.encode(credentials);
        let auth_header = format!("Basic {}", credentials_base64);
        
        let req = Request::builder()
            .header("proxy-authorization", auth_header)
            .body(Body::empty())
            .unwrap();
        
        assert!(auth_config.authenticate(&req));
    }

    #[test]
    fn test_authenticate_invalid_credentials() {
        let auth_config = AuthConfig::new("testuser", "testpass");
        
        let credentials = "wronguser:wrongpass";
        let credentials_base64 = general_purpose::STANDARD.encode(credentials);
        let auth_header = format!("Basic {}", credentials_base64);
        
        let req = Request::builder()
            .header("proxy-authorization", auth_header)
            .body(Body::empty())
            .unwrap();
        
        assert!(!auth_config.authenticate(&req));
    }

    #[test]
    fn test_authenticate_no_auth_header() {
        let auth_config = AuthConfig::new("testuser", "testpass");
        
        let req = Request::builder()
            .body(Body::empty())
            .unwrap();
        
        assert!(!auth_config.authenticate(&req));
    }

    #[test]
    fn test_authenticate_invalid_auth_header() {
        let auth_config = AuthConfig::new("testuser", "testpass");
        
        let req = Request::builder()
            .header("proxy-authorization", "Bearer invalidtoken")
            .body(Body::empty())
            .unwrap();
        
        assert!(!auth_config.authenticate(&req));
    }

    #[test]
    fn test_unauthorized_response() {
        let response = AuthConfig::unauthorized_response();
        
        assert_eq!(response.status(), StatusCode::PROXY_AUTHENTICATION_REQUIRED);
        assert!(response.headers().contains_key("proxy-authenticate"));
    }
}
