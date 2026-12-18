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
    let response = match get_response(&line).as_str() {
        "/" => format!("{PROTOCOL} 200 OK{CRLF}{CRLF}"),
        _ => format!("{PROTOCOL} 404 Not Found{CRLF}{CRLF}"),
    };
    let _n_bytes = stream.write(response.as_bytes());
}

fn get_response(line: &str) -> String {
    let (mut header, mut remainder) = line.split_once('/').unwrap();
    header = header.trim_end();
    let (mut request_target, mut remainder) = remainder.split_once(PROTOCOL).unwrap();
    dbg!(&request_target);
    let request_target = String::from("/") + request_target.trim_end();
    let response = match request_target.as_str() {
        "echo" => echo(&request_target),
        _ => request_target,
    };
    dbg!(&response);
    response
}

fn echo(body: &str) -> String {
    let response = String::from(PROTOCOL) + " 200 OK" + body;
    response
}
