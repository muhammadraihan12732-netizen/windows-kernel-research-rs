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
        "/studio" | "/studio/" | "/studio/index.html" => Some(Asset {
            content_type: "text/html; charset=utf-8",
            bytes: include_bytes!("../../../web/index.html"),
        }),
        "/studio/styles.css" => Some(Asset {
            content_type: "text/css; charset=utf-8",
            bytes: include_bytes!("../../../web/styles.css"),
        }),
        "/studio/app.js" => Some(Asset {
            content_type: "text/javascript; charset=utf-8",
            bytes: include_bytes!("../../../web/app.js"),
        }),
        "/studio/format.js" => Some(Asset {
            content_type: "text/javascript; charset=utf-8",
            bytes: include_bytes!("../../../web/format.js"),
        }),
        "/studio/charts.js" => Some(Asset {
            content_type: "text/javascript; charset=utf-8",
            bytes: include_bytes!("../../../web/charts.js"),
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
        assert!(get("/studio").is_some());
        assert!(get("/studio/").is_some());
        assert!(get("/studio/index.html").is_some());
        assert!(get("/studio/styles.css").is_some());
        assert!(get("/studio/app.js").is_some());
        assert!(get("/studio/format.js").is_some());
        assert!(get("/studio/charts.js").is_some());
        assert!(get("/../Cargo.toml").is_none());
        assert!(get("/%2e%2e/Cargo.toml").is_none());
        assert!(get("/studio/../Cargo.toml").is_none());
        assert!(get("/studio/unknown.js").is_none());
        assert!(get("/favicon.ico").is_none());
    }
}
