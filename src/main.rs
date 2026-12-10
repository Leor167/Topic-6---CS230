mod linked_list;
 
use linked_list::LinkedList;
use std::{
    io::{prelude::*, BufReader},
    net::{TcpListener, TcpStream},
};
 
const MATCH_SIZE: usize = 4;
const MAX_QUEUE: usize = 16;
 

struct Lobby {
    queue: LinkedList<String>,
    next_match_id: u32,
}
 
impl Lobby {
    fn join(&mut self, name: &str) -> String {
        let name = name.to_string();
        if self.queue.contains(&name) {
            return format!("ERR {name} is already in the queue");
        }
        if self.queue.len() >= MAX_QUEUE {
            return "ERR queue is full".to_string();
        }
        self.queue.add(name.clone());
        if self.queue.len() >= MATCH_SIZE {
            let players: Vec<String> = (0..MATCH_SIZE).filter_map(|_| self.queue.pop()).collect();
            self.next_match_id += 1;
            return format!("MATCH {} {}", self.next_match_id - 1, players.join(","));
        }
        format!("OK {name} joined, {} of {MATCH_SIZE} waiting", self.queue.len())
    }
 
    fn leave(&mut self, name: &str) -> String {
        if self.queue.remove(&name.to_string()) {
            format!("OK {name} left the queue")
        } else {
            format!("ERR {name} is not in the queue")
        }
    }
 
    fn status(&self) -> String {
        let names: Vec<&str> = self.queue.values().iter().map(|s| s.as_str()).collect();
        format!("OK {} waiting: {}", names.len(), names.join(","))
    }
 

    fn handle(&mut self, line: &str) -> String {
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["JOIN", name] => self.join(name),
            ["LEAVE", name] => self.leave(name),
            ["STATUS"] => self.status(),
            _ => "ERR expected JOIN <name>, LEAVE <name> or STATUS".to_string(),
        }
    }
}

fn handle_connection(mut stream: TcpStream, lobby: &mut Lobby) -> std::io::Result<()> {

 
    let mut reader = BufReader::new(&stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
 

    let mut header = String::new();
    while reader.read_line(&mut header)? > 2 {
        header.clear();
    }

    let path = request_line.split_whitespace().nth(1).unwrap_or("/");
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
 
    let (status_line, body) = match parts.as_slice() {
        ["join", name] => ("HTTP/1.1 200 OK", lobby.handle(&format!("JOIN {name}"))),
        ["leave", name] => ("HTTP/1.1 200 OK", lobby.handle(&format!("LEAVE {name}"))),
        ["status"] | [""] => ("HTTP/1.1 200 OK", lobby.handle("STATUS")),
        _ => (
            "HTTP/1.1 404 NOT FOUND",
            "ERR try /join/<name>, /leave/<name> or /status".to_string(),
        ),
    };

    let response = format!(
        "{status_line}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())
}
 
fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").expect("could not bind to port 8080");
    println!("Lobby server listening on 127.0.0.1:8080");
 
    let mut lobby = Lobby { queue: LinkedList::new(), next_match_id: 1 };
 
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(e) = handle_connection(stream, &mut lobby) {
                    eprintln!("connection error: {e}");
                }
            }
            Err(e) => eprintln!("failed to accept connection: {e}"),
        }
    }
}









