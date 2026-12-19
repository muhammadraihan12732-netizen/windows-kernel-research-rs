use crate::api::{self, AppState, Response};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

const ADDRESS: &str = "127.0.0.1:8787";
const MAX_REQUEST_LINE: usize = 4096;
const MAX_HEADERS: usize = 16 * 1024;

struct Request {
    method: String,
    target: String,
    host: Option<String>,
    content_length: Option<u64>,
    transfer_encoding: bool,
}

#[derive(Debug)]
enum RequestError {
    Invalid,
    TooLarge,
    TimedOut,
}

pub fn run(state: AppState) -> io::Result<()> {
    let listener = TcpListener::bind(ADDRESS)?;
    println!("KernelLab dashboard listening at http://{ADDRESS}");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(error) = handle(stream, &state) {
                    eprintln!("dashboard request failed: {error}");
                }
            }
            Err(error) => eprintln!("loopback accept failed: {error}"),
        }
    }
    Ok(())
}

fn handle(mut stream: TcpStream, state: &AppState) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let started = Instant::now();

    let request = {
        let cloned = stream.try_clone()?;
        let mut reader = BufReader::new(cloned);
        read_request(&mut reader, started + Duration::from_secs(5))
    };

    let (method_label, route_label) = request
        .as_ref()
        .ok()
        .and_then(|request| request.as_ref())
        .map(|request| {
            (
                if request.method == "GET" {
                    "GET"
                } else {
                    "OTHER"
                },
                route_name(&request.target),
            )
        })
        .unwrap_or(("INVALID", "invalid"));

    let response = match request {
        Ok(Some(request)) if !request.host.as_deref().is_some_and(allowed_host) => {
            json_error(400, "invalid_host", "The Host header is not allowed.")
        }
        Ok(Some(request)) if request.transfer_encoding => json_error(
            400,
            "invalid_request",
            "Transfer-Encoding is not supported.",
        ),
        Ok(Some(request)) if request.method == "GET" && request.content_length.unwrap_or(0) > 0 => {
            json_error(
                400,
                "invalid_request",
                "GET request bodies are not supported.",
            )
        }
        Ok(Some(request)) => api::route(&request.method, &request.target, state),
        Ok(None) => return Ok(()),
        Err(RequestError::TooLarge) => json_error(
            431,
            "headers_too_large",
            "The request headers are too large.",
        ),
        Err(RequestError::TimedOut) => {
            json_error(408, "request_timeout", "The request took too long.")
        }
        Err(RequestError::Invalid) => {
            json_error(400, "invalid_request", "The HTTP request is malformed.")
        }
    };

    let status = response.status;
    write_response(&mut stream, response)?;
    eprintln!(
        "request method={method_label} route={route_label} status={status} duration_ms={}",
        started.elapsed().as_millis(),
    );
    Ok(())
}

fn route_name(target: &str) -> &'static str {
    let path = target.split_once('?').map_or(target, |(path, _)| path);
    match path {
        "/" | "/index.html" => "asset.index",
        "/styles.css" => "asset.styles",
        "/app.js" => "asset.app",
        "/api/health" => "api.health",
        "/api/overview" => "api.overview",
        "/api/modules" => "api.modules",
        "/api/evidence" => "api.evidence",
        "/api/version" => "api.version",
        "/api/ioctl/decode" => "api.ioctl.decode",
        "/api/findings" => "api.findings",
        "/api/analytics" => "api.analytics",
        "/api/search" => "api.search",
        "/api/report" => "api.report",
        "/studio" | "/studio/" | "/studio/index.html" => "asset.studio.index",
        "/studio/styles.css" => "asset.studio.styles",
        "/studio/app.js" => "asset.studio.app",
        "/studio/format.js" => "asset.studio.format",
        "/studio/charts.js" => "asset.studio.charts",
        _ => "other",
    }
}

fn read_request<R: BufRead>(
    reader: &mut R,
    deadline: Instant,
) -> Result<Option<Request>, RequestError> {
    let Some(request_line) = bounded_line(reader, MAX_REQUEST_LINE, deadline)? else {
        return Ok(None);
    };
    let request_line = trim_line(&request_line);
    let request_line = std::str::from_utf8(request_line).map_err(|_| RequestError::Invalid)?;
    let mut parts = request_line.split_ascii_whitespace();
    let method = parts.next().ok_or(RequestError::Invalid)?;
    let target = parts.next().ok_or(RequestError::Invalid)?;
    let version = parts.next().ok_or(RequestError::Invalid)?;
    if parts.next().is_some()
        || target.len() > 2048
        || !target.starts_with('/')
        || !matches!(version, "HTTP/1.0" | "HTTP/1.1")
    {
        return Err(RequestError::Invalid);
    }

    let mut total_bytes = request_line.len();
    let mut host = None;
    let mut content_length = None;
    let mut transfer_encoding = false;
    loop {
        if total_bytes >= MAX_HEADERS {
            return Err(RequestError::TooLarge);
        }
        let Some(line) = bounded_line(reader, MAX_HEADERS - total_bytes, deadline)? else {
            return Err(RequestError::Invalid);
        };
        total_bytes += line.len();
        let line = trim_line(&line);
        if line.is_empty() {
            break;
        }
        let line = std::str::from_utf8(line).map_err(|_| RequestError::Invalid)?;
        let (name, value) = line.split_once(':').ok_or(RequestError::Invalid)?;
        let name = name.trim();
        let value = value.trim();
        if name.is_empty()
            || value
                .bytes()
                .any(|byte| byte.is_ascii_control() && byte != b'\t')
        {
            return Err(RequestError::Invalid);
        }
        if name.eq_ignore_ascii_case("host") {
            if host.replace(value.to_owned()).is_some() {
                return Err(RequestError::Invalid);
            }
        } else if name.eq_ignore_ascii_case("content-length") {
            if content_length.is_some() {
                return Err(RequestError::Invalid);
            }
            content_length = Some(value.parse().map_err(|_| RequestError::Invalid)?);
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            transfer_encoding = true;
        }
    }
    if version == "HTTP/1.1" && host.is_none() {
        return Err(RequestError::Invalid);
    }
    Ok(Some(Request {
        method: method.to_owned(),
        target: target.to_owned(),
        host,
        content_length,
        transfer_encoding,
    }))
}

fn bounded_line<R: BufRead>(
    reader: &mut R,
    max_bytes: usize,
    deadline: Instant,
) -> Result<Option<Vec<u8>>, RequestError> {
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        if Instant::now() >= deadline {
            return Err(RequestError::TimedOut);
        }
        let read = reader.read(&mut byte).map_err(|error| {
            if matches!(
                error.kind(),
                io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
            ) {
                RequestError::TimedOut
            } else {
                RequestError::Invalid
            }
        })?;
        if read == 0 {
            return if line.is_empty() {
                Ok(None)
            } else {
                Err(RequestError::Invalid)
            };
        }
        if line.len() >= max_bytes {
            return Err(RequestError::TooLarge);
        }
        line.push(byte[0]);
        if byte[0] == b'\n' {
            return Ok(Some(line));
        }
    }
}

fn trim_line(line: &[u8]) -> &[u8] {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    line.strip_suffix(b"\r").unwrap_or(line)
}

fn allowed_host(host: &str) -> bool {
    matches!(
        host.to_ascii_lowercase().as_str(),
        "127.0.0.1" | "127.0.0.1:8787" | "localhost" | "localhost:8787"
    )
}

fn json_error(status: u16, code: &'static str, message: &'static str) -> Response {
    let body = format!("{{\"error\":\"{}\",\"code\":\"{}\"}}", message, code).into_bytes();
    Response {
        status,
        content_type: "application/json; charset=utf-8",
        body,
    }
}

fn write_response(stream: &mut TcpStream, response: Response) -> io::Result<()> {
    let reason = match response.status {
        200 => "OK",
        400 => "Bad Request",
        408 => "Request Timeout",
        404 => "Not Found",
        405 => "Method Not Allowed",
        431 => "Request Header Fields Too Large",
        _ => "Internal Server Error",
    };
    write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; style-src 'self'; script-src 'self'; connect-src 'self'; font-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'\r\n\r\n",
        response.status,
        reason,
        response.content_type,
        response.body.len()
    )?;
    stream.write_all(&response.body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parses_bounded_http_request_and_host() {
        let input = b"GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:8787\r\n\r\n";
        let request = read_request(
            &mut Cursor::new(input),
            Instant::now() + Duration::from_secs(2),
        )
        .expect("valid request")
        .expect("request present");
        assert_eq!(request.method, "GET");
        assert_eq!(request.target, "/api/health");
        assert!(request.host.as_deref().is_some_and(allowed_host));
    }

    #[test]
    fn refuses_unexpected_hosts() {
        assert!(!allowed_host("127.0.0.1.attacker.example"));
        assert!(!allowed_host("0.0.0.0:8787"));
        assert!(allowed_host("localhost:8787"));
    }

    #[test]
    fn rejects_oversized_request_line() {
        let input = format!("GET /{} HTTP/1.1\r\n", "a".repeat(MAX_REQUEST_LINE));
        let result = read_request(
            &mut Cursor::new(input.into_bytes()),
            Instant::now() + Duration::from_secs(2),
        );
        assert!(matches!(result, Err(RequestError::TooLarge)));
    }
}
