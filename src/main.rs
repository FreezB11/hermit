// hermit
use std::env;

fn main(){
    let args: Vec<String> = env::args().collect();

    println!("my path is {}", args[0]);

    println!("# of args: {}", args.len() -1);
}