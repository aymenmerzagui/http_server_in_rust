use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpStream;
#[derive(Debug)]
pub struct Request {
    pub path: String,
    pub methode: String,
    pub headers: HashMap<String, String>,
    pub query: HashMap<String, String>,
    pub content: String,
}
impl Request {
    pub fn new(mut stream: TcpStream) -> Result<Self, String> {
        const MESSAGE_SIZE: usize = 1024;
        let mut received: Vec<u8> = vec![];
        let mut rx_bytes = [0u8; MESSAGE_SIZE]; // temporary buffer

        loop {
            let bytes_read = stream.read(&mut rx_bytes);
            match bytes_read {
                Ok(bytes) => {
                    received.extend_from_slice(&rx_bytes[..bytes]);
                    if bytes < MESSAGE_SIZE {
                        break;
                    }
                }
                Err(e) => {
                    println!("error: {:#?}", e);
                }
            }
        }
        let request_text = String::from_utf8(received).unwrap();
        let mut request_lines: Vec<&str> = request_text.split_inclusive('\n').collect();
        // Store headers and query parameters
        let mut header_map: HashMap<String, String> = HashMap::new();
        let mut query_params: HashMap<String, String> = HashMap::new();
        let first_line = parse_first_line(request_lines[0])?;
        let http_method = first_line[0];
        let full_path = first_line[2];
        let path_and_query: Vec<&str> = full_path.split('?').collect();
        let path = path_and_query[0];
        if path_and_query.len() > 1 {
            let query_string = path_and_query[1..].join("");
            let query_pairs: Vec<&str> = query_string.split("&").collect();
            for pair in query_pairs {
                if let Some((key, value)) = pair.split_once('=') {
                    query_params.insert(key.to_string(), value.to_string());
                }
            }
        }
        request_lines.remove(0);
        for header_line in &request_lines {
            if header_line.trim().is_empty() {
                continue;
            }
            if let Some((key, value)) = header_line.split_once(": ") {
                header_map.insert(key.to_string(), value.trim().to_string());
            }
        }
        let blank_line_index = request_lines
            .iter()
            .position(|&line| line == "\r\n")
            .unwrap();
        let mut body_lines = request_lines.split_off(blank_line_index);
        body_lines.remove(0);
        let body = body_lines.join("");
        Ok(Self {
            path: path.to_string(),
            methode: http_method.to_string(),
            headers: header_map,
            content: body.to_string(),
            query: query_params,
        })
    }
}

pub fn parse_first_line(line: &str) -> Result<Vec<&str>, String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 3 {
        return Err("Invalid request line".to_string());
    }
    Ok(vec![parts[0], parts[1], parts[2]])
}
