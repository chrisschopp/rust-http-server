#[allow(unused_imports)]
use std::net::TcpListener;

const PROTOCOL: &str = "HTTP/1.1";
const CRLF: &str = "\r\n";

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(_stream) => {
                println!("accepted new connection");
                let response = format!("{PROTOCOL} 200 OK{CRLF}{CRLF}");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
