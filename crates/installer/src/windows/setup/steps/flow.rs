use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use crate::Product;
use crate::windows::setup::Installed;
use crate::windows::setup::steps::pages::{self, Page, Press, Wish};
use crate::windows::setup::system::installer_engine::{self, Trouble};
use crate::windows::setup::system::running_app;

#[derive(Debug)]
pub enum Next {
    Stay,
    Go(Page),
    Close,
}

pub struct Flow {
    product: Product,
    package: PathBuf,
    wish: Wish,
    work: Option<Receiver<Result<(), String>>>,
}

impl Flow {
    pub fn new(product: Product, package: PathBuf, wish: Wish) -> Self {
        Self {
            product,
            package,
            wish,
            work: None,
        }
    }

    pub fn first(&self) -> Page {
        let installed = Installed::find(&self.product).map(|installed| installed.version);
        pages::welcome(&self.product.name, self.product.version, installed)
    }

    pub fn press(&mut self, press: Press) -> Next {
        match press {
            Press::Install => self.wish = Wish::Install,
            Press::Uninstall => self.wish = Wish::Uninstall,
            Press::CloseIt => return self.begin(true),
            Press::TryAgain => {}
            Press::Start => return self.start(),
            Press::Leave => return Next::Close,
        }
        self.begin(false)
    }

    fn begin(&mut self, closes: bool) -> Next {
        let programs = Installed::find(&self.product).map(|installed| installed.programs());
        let open = programs.filter(|programs| running_app::is_open(programs));
        if open.is_some() && !closes {
            return Next::Go(pages::is_open(&self.product.name));
        }
        let (tell, work) = channel();
        let (product, package, wish) = (self.product.clone(), self.package.clone(), self.wish);
        thread::spawn(move || {
            let closed = open.map_or(Ok(()), |programs| running_app::close(&programs));
            let done = closed
                .and_then(|()| carry_out(&product, &package, wish).map_err(|trouble| trouble.why));
            tell.send(done)
        });
        self.work = Some(work);
        Next::Go(pages::at_work(&self.product.name, wish))
    }

    fn start(&self) -> Next {
        let started = Installed::find(&self.product)
            .ok_or("It isn't there any more.".to_owned())
            .and_then(|installed| {
                let app = Command::new(installed.app())
                    .current_dir(&installed.folder)
                    .spawn();
                app.map_err(|e| e.to_string())
            });
        match started {
            Ok(_) => Next::Close,
            Err(why) => Next::Go(pages::not_whole(&why)),
        }
    }

    pub fn look(&mut self) -> Next {
        let Some(work) = &self.work else {
            return Next::Stay;
        };
        let ended = match work.try_recv() {
            Err(TryRecvError::Empty) => return Next::Stay,
            Err(TryRecvError::Disconnected) => Err("It stopped before the end.".to_owned()),
            Ok(ended) => ended,
        };
        self.work = None;
        Next::Go(match ended {
            Ok(()) => pages::done(&self.product.name, self.wish),
            Err(why) => pages::failed(&why),
        })
    }

    pub fn is_busy(&self) -> bool {
        self.work.is_some()
    }
}

pub fn carry_out(product: &Product, package: &std::path::Path, wish: Wish) -> Result<(), Trouble> {
    match wish {
        Wish::Install => installer_engine::install(package),
        Wish::Uninstall => match Installed::find(product) {
            Some(installed) => installer_engine::uninstall(&installed.code),
            None => Ok(()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_happens_before_a_button_is_pressed() {
        let product = Product {
            upgrade_code: "{00000000-0000-4000-8000-000000000000}".into(),
            ..Product::ferris_code()
        };
        let mut flow = Flow::new(product, "C:\\none.msi".into(), Wish::Install);
        assert!(matches!(flow.look(), Next::Stay));
        assert_eq!(flow.first().offers.len(), 1);
        let Next::Go(page) = flow.press(Press::Install) else {
            panic!("no page");
        };
        assert!(page.is_busy() && flow.is_busy());
        let last = loop {
            if let Next::Go(page) = flow.look() {
                break page;
            }
            thread::sleep(std::time::Duration::from_millis(20));
        };
        assert_eq!(last.title, "It didn't work");
        assert!(!flow.is_busy());
    }
}
