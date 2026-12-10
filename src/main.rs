use std::net::TcpListener;
use std::net::TcpStream;
use std::io::Write;
use std::io::BufReader;
use std::io::BufRead;
use std::collections::HashMap;

enum Method {
    Get,
    Post,
    Other
}

struct Request {
    method: Method,
    path: String,
    headers: HashMap<String, String>
}

    fn parse(stream: &TcpStream) -> Option<Request> {
    let request_vec: Vec<String> =  BufReader::new(stream)
        .lines()
        .map(|r| r.unwrap())
        .take_while(|n| ! n.is_empty())
        .collect();
    if request_vec.is_empty() {return None;}
    let first_line: Vec<&str> = request_vec[0].split_whitespace().collect();
    if first_line.len() != 3 {return None;}
    let method = match first_line[0] {
        "GET" => Method::Get, 
        "POST" => Method::Post,
        _ => Method::Other 
    };
}

fn main() -> std::io::Result<()>  {
    let mut console = std::io::stdout();
    const LOCAL_ADDR: &str = "127.0.0.1:7878"; 
    console.write(format!("Info | binding {}\n", LOCAL_ADDR).as_bytes())?;
    let listener = match TcpListener::bind(LOCAL_ADDR) {
        Ok(n) => {
            console.write( format!("Info | listening address: {}\n", n.local_addr().unwrap()).as_bytes())?; n
        },
        Err(e) => {
            panic!( "Fatal | on binding address: {}\n", e)
        
        }

    };
    
    for conn in listener.incoming() {
        let mut stream = match conn {
            Ok(n) => {
                console.write(format!("Info | connection from ip:  {}\n", n.peer_addr().unwrap()).as_bytes())?;
                n
            },
            Err(e) => {
                console.write(format!("Error | on connection:  {}\n", e).as_bytes())?;
                continue
            }
        }; //stream - <TcpSteam> connection
        let request: Vec<String> = BufReader::new(&stream)
            .lines()
            .map(|r| r.unwrap())
            .take_while(|n| ! n.is_empty())
            .collect();
        if request.len() > 0 {
        console.write(format!("Info | {}\n", request[0]).as_bytes())?;
        let body = "<h1> hello </h1>";
        let response= format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
                                     body.len(), body);
        stream.write_all(response.as_bytes())?;
        }
        else {
        console.write("Warn | The request was not processed\n".as_bytes())?;
        }
    }

    Ok(())
}
