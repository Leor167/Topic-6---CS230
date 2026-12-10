use std::{
    env,
    io::{Read, Write},
    net::TcpStream,
};
 

fn main() -> std::io::Result<()> {
    let path = env::args().nth(1).unwrap_or("/status".to_string());
 
    let mut stream = TcpStream::connect("127.0.0.1:8080")?;
 
    let request = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:8080\r\n\r\n");
    stream.write_all(request.as_bytes())?;
 

    let mut response = String::new();
    stream.read_to_string(&mut response)?;
 
    let body = response.split("\r\n\r\n").nth(1).unwrap_or("");
    println!("{body}");
 
    Ok(())
}