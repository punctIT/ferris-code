use std::process::ExitCode;

use service::Owner;

fn main() -> ExitCode {
    let _ = common::data::keep_private();
    service::run(Owner::Nobody)
}
