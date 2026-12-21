use std::io::{self, Write};
use std::process::{Command, Stdio};

fn main() -> io::Result<()> {

    Command::new("ls").arg("-a").spawn().expect("failed to exec");

    let mut child = Command::new("cat")
                        .stdin(Stdio::piped())
                        .stdout(Stdio::inherit()) // what this does is this inherits the parent stdio
                        .spawn()?;

    let child_stdin = child.stdin.as_mut().unwrap();
    child_stdin.write_all(b"hello this from the piped cat\n")?;

    let out = child.wait_with_output()?;

    println!("output = {:?}", out);
    
    println!("Hello, world!");

    Ok(())
}
