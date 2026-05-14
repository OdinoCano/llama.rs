#[derive(Debug, Clone, Default)]
pub struct CommonHttpUrl {
    pub scheme: String,
    pub user: String,
    pub password: String,
    pub host: String,
    pub port: u16,
    pub path: String,
}

impl CommonHttpUrl {
    pub fn parse(url: &str) -> Result<Self, String> {
        let mut parts = CommonHttpUrl::default();
        
        let scheme_end = url.find("://").ok_or("invalid URL: no scheme")?;
        parts.scheme = url[..scheme_end].to_string();
        
        if parts.scheme != "http" && parts.scheme != "https" {
            return Err(format!("unsupported URL scheme: {}", parts.scheme));
        }
        
        let rest = &url[scheme_end + 3..];
        
        if let Some(at_pos) = rest.find('@') {
            let auth = &rest[..at_pos];
            if let Some(colon_pos) = auth.find(':') {
                parts.user = auth[..colon_pos].to_string();
                parts.password = auth[colon_pos + 1..].to_string();
            } else {
                parts.user = auth.to_string();
            }
            let rest = &rest[at_pos + 1..];
            
            if let Some(slash_pos) = rest.find('/') {
                parts.host = rest[..slash_pos].to_string();
                parts.path = rest[slash_pos..].to_string();
            } else {
                parts.host = rest.to_string();
                parts.path = "/".to_string();
            }
        } else {
            if let Some(slash_pos) = rest.find('/') {
                parts.host = rest[..slash_pos].to_string();
                parts.path = rest[slash_pos..].to_string();
            } else {
                parts.host = rest.to_string();
                parts.path = "/".to_string();
            }
        }
        
        if let Some(port_pos) = parts.host.find(':') {
            let port_str = &parts.host[port_pos + 1..];
            parts.port = port_str.parse().unwrap_or(80);
            parts.host = parts.host[..port_pos].to_string();
        } else {
            parts.port = if parts.scheme == "https" { 443 } else { 80 };
        }
        
        Ok(parts)
    }
    
    pub fn to_string(&self) -> String {
        let mut url = format!("{}://", self.scheme);
        if !self.user.is_empty() {
            url.push_str(&self.user);
            if !self.password.is_empty() {
                url.push_str(&format!(":{}", self.password));
            }
            url.push('@');
        }
        url.push_str(&self.host);
        if (self.scheme == "https" && self.port != 443) || (self.scheme == "http" && self.port != 80) {
            url.push_str(&format!(":{}", self.port));
        }
        url.push_str(&self.path);
        url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_url() {
        let url = CommonHttpUrl::parse("http://example.com/path").unwrap();
        assert_eq!(url.scheme, "http");
        assert_eq!(url.host, "example.com");
        assert_eq!(url.path, "/path");
    }

    #[test]
    fn test_parse_https_url() {
        let url = CommonHttpUrl::parse("https://example.com/path").unwrap();
        assert_eq!(url.scheme, "https");
        assert_eq!(url.port, 443);
    }

    #[test]
    fn test_parse_url_with_port() {
        let url = CommonHttpUrl::parse("http://example.com:8080/path").unwrap();
        assert_eq!(url.port, 8080);
    }

    #[test]
    fn test_parse_url_with_auth() {
        let url = CommonHttpUrl::parse("http://user:pass@example.com/path").unwrap();
        assert_eq!(url.user, "user");
        assert_eq!(url.password, "pass");
    }

    #[test]
    fn test_parse_invalid_url() {
        assert!(CommonHttpUrl::parse("invalid").is_err());
    }

    #[test]
    fn test_to_string() {
        let url = CommonHttpUrl {
            scheme: "https".to_string(),
            host: "example.com".to_string(),
            path: "/path".to_string(),
            port: 443,
            ..Default::default()
        };
        assert_eq!(url.to_string(), "https://example.com/path");
    }
}