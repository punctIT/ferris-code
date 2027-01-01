use std::process::ExitCode;

use installer::windows::setup::steps::flow::{Flow, Next, carry_out};
use installer::windows::setup::steps::pages::{self, Press, Wish};
use installer::windows::setup::system::running_app;
use installer::windows::setup::{Installed, Unpacked, window};

const IS_OPEN: u8 = 170;
const OTHER: u8 = 1;

pub fn main() -> ExitCode {
    let asked: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| asked.iter().any(|word| word.eq_ignore_ascii_case(name));
    let wish = match has("/uninstall") {
        true => Wish::Uninstall,
        false => Wish::Install,
    };
    let unpacked = match Unpacked::new() {
        Ok(unpacked) => unpacked,
        Err(_) if has("/quiet") => return ExitCode::from(OTHER),
        Err(why) => {
            let _ = window::show(pages::not_whole(&why), &mut |_| Next::Close);
            return ExitCode::from(OTHER);
        }
    };
    if has("/quiet") {
        return quietly(&unpacked, wish);
    }
    let (product, package) = (unpacked.product.clone(), unpacked.package.clone());
    let mut flow = Flow::new(product, package, wish);
    let first = flow.first();
    let shown = window::show(first, &mut |press: Option<Press>| match press {
        Some(press) => flow.press(press),
        None => flow.look(),
    });
    match shown {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(OTHER),
    }
}

fn quietly(unpacked: &Unpacked, wish: Wish) -> ExitCode {
    let installed = Installed::find(&unpacked.product);
    if installed.is_some_and(|installed| running_app::is_open(&installed.programs())) {
        return ExitCode::from(IS_OPEN);
    }
    match carry_out(&unpacked.product, &unpacked.package, wish) {
        Ok(()) => ExitCode::SUCCESS,
        Err(trouble) => ExitCode::from(u8::try_from(trouble.code).unwrap_or(OTHER)),
    }
}
