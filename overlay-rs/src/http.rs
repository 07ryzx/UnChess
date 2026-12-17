use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

pub fn serve<F>(port: u16, token: &str, handler: F) -> std::io::Result<()>
where
    F: Fn(&str) -> Option<String> + Send + Sync + 'static,
{
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let expect = Arc::new(format!("/{token}/"));
    let handler = Arc::new(handler);

    for stream in listener.incoming().flatten() {
        let expect = Arc::clone(&expect);
        let handler = Arc::clone(&handler);
        std::thread::spawn(move || {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(1200)));
            handle_client(stream, &expect, &*handler);
        });
    }
    Ok(())
}

fn handle_client<F>(mut stream: TcpStream, expect: &str, handler: &F)
where
    F: Fn(&str) -> Option<String>,
{
    let mut raw = Vec::<u8>::with_capacity(4096);
    let mut buf = [0u8; 4096];
    let mut headers_done = false;
    let mut header_end = 0usize;
    let mut content_length = 0usize;

    loop {
        let n = match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        raw.extend_from_slice(&buf[..n]);
        if !headers_done {
            if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                headers_done = true;
                header_end = pos;
                let head_str = String::from_utf8_lossy(&raw[..header_end]).to_ascii_lowercase();
                for line in head_str.lines() {
                    if let Some(rest) = line.strip_prefix("content-length:") {
                        content_length = rest.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if headers_done && raw.len() >= header_end + 4 + content_length {
            break;
        }
        if raw.len() > 4 * 1024 * 1024 {
            break;
        }
    }

    if !headers_done {
        return;
    }

    let head = String::from_utf8_lossy(&raw[..header_end]);
    let body_start = header_end + 4;
    let body_end = (body_start + content_length).min(raw.len());
    let body = String::from_utf8_lossy(&raw[body_start..body_end]);

    if head.starts_with("OPTIONS ") {
        respond(&mut stream, 204, "No Content", None);
        return;
    }

    if head.starts_with("POST ") || head.starts_with("GET ") {
        let authorized = head
            .find('/')
            .map(|i| head[i..].starts_with(expect))
            .unwrap_or(false);
        if authorized {
            let reply = if head.starts_with("GET ") {
                handler("__GET_STATUS__")
            } else {
                handler(&body)
            };
            if let Some(ref json) = reply {
                respond(&mut stream, 200, "OK", Some(json));
            } else {
                respond(&mut stream, 204, "No Content", None);
            }
        } else {
            respond(&mut stream, 403, "Forbidden", None);
        }
    } else {
        respond(&mut stream, 405, "Method Not Allowed", None);
    }
}

fn respond(stream: &mut TcpStream, code: u16, status: &str, body: Option<&str>) {
    let mut head = format!(
        "HTTP/1.1 {code} {status}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Private-Network: true\r\n\
         Access-Control-Allow-Methods: POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: content-type\r\n"
    );
    if let Some(b) = body {
        head.push_str("Content-Type: application/json\r\n");
        head.push_str(&format!("Content-Length: {}\r\nConnection: close\r\n\r\n", b.len()));
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(b.as_bytes());
    } else {
        head.push_str("Content-Length: 0\r\nConnection: close\r\n\r\n");
        let _ = stream.write_all(head.as_bytes());
    }
}
