use std::{
    io::{BufRead, BufReader, BufWriter, Read, Write},
    net::{TcpListener, TcpStream},
};
// #[allow(unused_imports)]

const PROTOCOL: &str = "HTTP/1.1";
const CRLF: &str = "\r\n";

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
    let len = reader.read_line(&mut line);
    let request_target = parse_line(&line);
    let response = match request_target.as_str() {
        "/" => format!("{PROTOCOL} 404 Not Found{CRLF}{CRLF}"),
        _ => format!("{PROTOCOL} 200 OK{CRLF}{CRLF}"),
    };
    let _n_bytes = stream.write(response.as_bytes());
}

fn parse_line(line: &str) -> String {
    let (mut header, mut remainder) = line.split_once('/').unwrap();
    header = header.trim_end();
    let (mut request_target, mut remainder) = remainder.split_once(PROTOCOL).unwrap();
    let request_target = String::from("/") + request_target.trim_end();
    dbg!(&request_target);
    request_target
}
