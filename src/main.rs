#[allow(unused_imports)]
use std::{
    io::{BufRead, BufReader, BufWriter, Read, Write},
    net::{TcpListener, TcpStream},
};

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
    request_target = request_target.split_once("/").expect("Expected /").0;
    dbg!(&request_target);
    let response = match request_target {
        "echo" => echo(&request_target),
        _ => request_target.to_string(),
    };
    dbg!(&response);
    response
}

fn echo(body: &str) -> String {
    let response = String::from(PROTOCOL) + " 200 OK" + body;
    response
}
