pub const READ: &str = "cat a.txt";
pub const READ_NOTHING: &str = "cat gone.txt";
pub const QUOTES: &str = "echo \"it's \\\"fine\\\"\"\necho 'two words'";
pub const FAIL: &str = "echo bad; exit 3";
pub const GRANDCHILD: &str = "sh -c 'while true; do echo x >> beat.txt; sleep 0.02; done' & wait";
pub const BEAT: &str = "while true; do echo x >> beat.txt; sleep 0.02; done";
pub const WRITE_OUTSIDE: &str = "echo mine > ../other/new.txt";
