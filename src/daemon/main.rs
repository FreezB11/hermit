#[path = "../lib/exec.rs"]
mod exec;

use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};

use crate::exec::cmd_run;

fn handle_client(mut stream: TcpStream){
    let mut buf = [0; 512];
    loop {
        match stream.read(&mut buf){
            Ok(0) => break,
            Ok(n) => {
                // stream.write().unwrap();
                println!("Received: {}", String::from_utf8_lossy(&buf[0..n]));
                let command = String::from_utf8_lossy(&buf[0..n]);
                let mut parts = command.trim().split_whitespace();

                let program = match parts.next() {
                    Some(p) => p,
                    None => continue,
                };

                let args: Vec<&str> = parts.collect();
                
                let output = match cmd_run(program, &args, None) {
                    Ok(output) => output,
                    Err(e) => {
                        eprint!("Command failed: {}", e);
                        continue;
                    }
                };

                println!("[EXEC] Exit status: {}", output.status);
                
                if !output.stdout.is_empty() {
                    println!("[STDOUT]\n{}", String::from_utf8_lossy(&output.stdout));
                }
                
                if !output.stderr.is_empty() {
                    eprintln!("[STDERR]\n{}", String::from_utf8_lossy(&output.stderr));
                }
                stream.write_all(&output.stdout).unwrap();
            }
            Err(e) => {
                println!("Error reading stream: {}", e);
                break;
            }
        }
    }
}

fn main(){
    let listener = TcpListener::bind("127.0.0.1:4444").unwrap();
    println!("daemon started on port 4444");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) =>{
                println!("new connection: {}", stream.peer_addr().unwrap());
                handle_client(stream);
            }
            Err(e) =>{
                println!("connection failed {}", e);
            }
        }
    }
    
    println!("hello");
}
// test command echo "ls" | nc localhost 4444