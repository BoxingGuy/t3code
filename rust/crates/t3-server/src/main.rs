// Milestone 0: Rust port scaffold. Port of apps/server; only /health for now.
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

fn main() -> std::io::Result<()> {
    let addr = std::env::var("T3_ADDR").unwrap_or_else(|_| "127.0.0.1:3773".into());
    let listener = TcpListener::bind(&addr)?;
    println!("t3-server listening on {addr}");
    for stream in listener.incoming() {
        let mut stream = stream?;
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let (status, body) = if line.starts_with("GET /health ") {
            ("200 OK", "{\"ok\":true}")
        } else {
            ("404 Not Found", "{\"error\":\"not found\"}")
        };
        write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())?;
    }
    Ok(())
}
