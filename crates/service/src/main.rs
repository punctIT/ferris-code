use std::process::ExitCode;

use service::Owner;

fn main() -> ExitCode {
    service::run(Owner::Nobody)
}
