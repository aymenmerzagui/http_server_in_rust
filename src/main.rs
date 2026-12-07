use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    println,
};
pub mod request;
fn main() {
    let listener = TcpListener::bind(("127.0.0.1", 5000)).unwrap();
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_connection(stream);
    }
}
fn handle_connection(mut stream: TcpStream) {
    let buf_read = BufReader::new(&mut stream);
    for line in buf_read.lines() {
        let line = line.unwrap();
        if line.is_empty() {
            break;
        }
        println!("received :{}", line);
    }
    let status_line = "HTTP/1.1 200 OK";
    let contents = "{'hello': 'World'}";
    let length = contents.len();
    let response = format!(
        "{status_line}\r\nContent-Length: {length}\r\nContent-Type: application/json\r\n\r\n{contents}"
    );
    stream.write(response.as_bytes()).unwrap();
}
