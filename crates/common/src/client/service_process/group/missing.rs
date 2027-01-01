use std::io;
use std::process::{Child, Command};

pub struct Group;

impl Group {
    pub fn new() -> io::Result<Self> {
        Ok(Self)
    }

    pub fn add(&mut self, _: &Child) -> io::Result<()> {
        Ok(())
    }
}

pub fn stay_unseen(_: &mut Command) {}

pub fn lead() -> Option<Group> {
    None
}

#[cfg(test)]
pub mod examples {
    use std::io;
    use std::process::{Command, Stdio};

    pub fn until_input_ends() -> io::Result<Command> {
        let mut command = Command::new("cat");
        command.stdout(Stdio::null());
        Ok(command)
    }

    pub fn give_up_at_once() -> io::Result<Command> {
        Ok(Command::new("false"))
    }
}
