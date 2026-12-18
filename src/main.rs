use constcat::concat;
#[allow(unused_imports)]
use std::{
    io::{BufRead, BufReader, BufWriter, Read, Write},
    net::{TcpListener, TcpStream},
};

const PROTOCOL: &str = "HTTP/1.1";
const CRLF: &str = "\r\n";
const CONTENT_TYPE: &str = concat!("Content-Type: text/plain", CRLF);
const CONTENT_LENGTH: &str = "Content-Length: ";

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                handle_connection(stream);
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_connection(mut stream: TcpStream) {
    println!("accepted new connection");
    // create buffered reader/writer
    let mut reader = BufReader::new(&stream);
    // read data efficiently
    let mut line = String::new();
    let _len = reader.read_line(&mut line);
    let response = match get_response(&line).as_str() {
        "/" => format!("{PROTOCOL} 200 OK{CRLF}{CRLF}"),
        _ => format!("{PROTOCOL} 404 Not Found{CRLF}{CRLF}"),
    };
    let _n_bytes = stream.write(response.as_bytes());
}

fn get_response(line: &str) -> String {
    let (mut header, mut remainder) = line.split_once('/').unwrap();
    header = header.trim_end();
    dbg!(header);
    let (mut request_target, mut remainder) = remainder.split_once(PROTOCOL).unwrap();
    let (request_target, mut body) = request_target.split_once("/").expect("Expected /");
    body = body.trim();
    dbg!(&request_target);
    let response = match request_target {
        "echo" => echo(&body),
        _ => request_target.to_string(),
    };
    dbg!(&response);
    response
}

fn echo(body: &str) -> String {
    dbg!(&body);
    let status_line = String::from(PROTOCOL) + " 200 OK" + CRLF;
    let headers = CONTENT_TYPE.to_owned() + CONTENT_LENGTH + &body.len().to_string() + CRLF;
    let response = status_line + &headers + CRLF + body;
    response
}
