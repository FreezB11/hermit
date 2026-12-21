use std::io::{self, Write};
use std::process::{Command, Stdio};

pub struct CmdOutput{
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub status: i32,
}

pub fn cmd_run(program: &str, args: &[&str], input: Option<&[u8]>,) -> io::Result<CmdOutput> {
    //Command::new(cmd)
    // .stdin()
    // .stdout()
    // .spawn()
    // .args(["a", "b"])
    // .expect("command should run")
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(if input.is_some(){
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = command.spawn()?;

    if let Some(data) = input {
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(data)?;
        }
    }

    let output = child.wait_with_output()?;

    Ok(CmdOutput {
        stdout: output.stdout,
        stderr: output.stderr,
        status: output.status.code().unwrap_or(-1),
    })
}