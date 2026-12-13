use std::{
    io::{BufRead, BufReader, BufWriter, Read, Write},
    net::{TcpListener, TcpStream},
};
// #[allow(unused_imports)]

const PROTOCOL: &str = "HTTP/1.1";
const CRLF: &str = "\r\n";

enum StatusCode {
    OK = 200,
}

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
    let mut reader = BufReader::new(stream.try_clone()?);
    // let writer = BufWriter::new(&stream);

    // read data efficiently
    let mut line = String::new();
    let len = reader.read_line(&mut line);

    // dbg!(request.unwrap().to_string());
    let response = format!("{PROTOCOL} 200 OK{CRLF}{CRLF}");
    let _n_bytes = stream.write(response.as_bytes());
}
