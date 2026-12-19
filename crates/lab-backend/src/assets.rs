pub struct Asset {
    pub content_type: &'static str,
    pub bytes: &'static [u8],
}

pub fn get(path: &str) -> Option<Asset> {
    match path {
        "/" | "/index.html" => Some(Asset {
            content_type: "text/html; charset=utf-8",
            bytes: include_bytes!("../../../gui/index.html"),
        }),
        "/styles.css" => Some(Asset {
            content_type: "text/css; charset=utf-8",
            bytes: include_bytes!("../../../gui/styles.css"),
        }),
        "/app.js" => Some(Asset {
            content_type: "text/javascript; charset=utf-8",
            bytes: include_bytes!("../../../gui/app.js"),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_only_allowlisted_assets() {
        assert!(get("/").is_some());
        assert!(get("/index.html").is_some());
        assert!(get("/styles.css").is_some());
        assert!(get("/app.js").is_some());
        assert!(get("/../Cargo.toml").is_none());
        assert!(get("/%2e%2e/Cargo.toml").is_none());
        assert!(get("/favicon.ico").is_none());
    }
}
