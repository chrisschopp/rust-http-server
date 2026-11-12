use std::io::Write;
#[allow(unused_imports)]
use std::net::TcpListener;

const PROTOCOL: &str = "HTTP/1.1";
const CRLF: &str = "\r\n";

enum StatusCode {
    OK = 200,
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut s) => {
                println!("accepted new connection");
                let response = format!("{PROTOCOL} 200 OK{CRLF}{CRLF}");
                let _n_bytes = s.write(response.as_bytes());
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
