use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, sync_channel};
use std::thread;
use std::time::Duration;

use eframe::egui::{Context, TextureHandle, TextureOptions};

use crate::ui::images::film::decoding::{KEPT_BYTES, Picture, show_all};
use crate::ui::images::film::{Film, Kind};

const AHEAD: usize = 2;
const SOON: Duration = Duration::from_millis(33);

type Wake = Arc<dyn Fn() + Send + Sync>;

pub(super) struct Reel {
    path: PathBuf,
    kind: Kind,
    wake: Wake,
    coming: Option<Receiver<Picture>>,
    kept: Vec<Picture>,
    weight: usize,
    place: usize,
    film: Option<Film>,
    left: Option<Duration>,
}

impl Reel {
    pub(super) fn open(path: &Path, kind: Kind, wake: impl Fn() + Send + Sync + 'static) -> Self {
        let mut reel = Self {
            path: path.to_owned(),
            kind,
            wake: Arc::new(wake),
            coming: None,
            kept: Vec::new(),
            weight: 0,
            place: 0,
            film: None,
            left: None,
        };
        reel.start();
        reel
    }

    fn start(&mut self) {
        let (to, coming) = sync_channel(AHEAD);
        let (path, kind, wake) = (self.path.clone(), self.kind, self.wake.clone());
        let worker = thread::Builder::new().name("film".into());
        let started = worker.spawn(move || {
            let mut is_first = true;
            let shown = show_all(&path, kind, |picture| {
                let is_wanted = to.send(picture).is_ok();
                if std::mem::take(&mut is_first) {
                    wake();
                }
                is_wanted
            });
            if let Err(err) = shown {
                eprintln!("ferris-code: cannot show {}: {err}", path.display());
            }
        });
        self.coming = started.is_ok().then_some(coming);
        self.kept.clear();
        self.weight = 0;
        self.place = 0;
    }

    pub(super) fn film(&self) -> Option<Film> {
        self.film.clone()
    }

    pub(super) fn next_in(&self) -> Option<Duration> {
        let goes_on = self.coming.is_some() || self.kept.len() > 1;
        let left = self.left.filter(|_| goes_on)?;
        Some(if left.is_zero() { SOON } else { left })
    }

    pub(super) fn rewind(&mut self) {
        if self.left.is_none() {
            return;
        }
        self.left = Some(Duration::ZERO);
        if self.coming.is_some() {
            self.start();
        } else {
            self.place = 0;
        }
    }

    pub(super) fn turn(&mut self, ctx: &Context, step: Duration) {
        let late = match self.left {
            _ if self.film.is_none() => Duration::ZERO,
            Some(left) if left <= step => step - left,
            Some(left) => {
                self.left = Some(left - step);
                return;
            }
            None => return,
        };
        self.left = self.left.map(|_| Duration::ZERO);
        if let Some(picture) = self.next() {
            self.left = picture.lasts.map(|lasts| lasts.saturating_sub(late));
            self.show(ctx, picture);
        }
    }

    fn next(&mut self) -> Option<Picture> {
        if let Some(coming) = &self.coming {
            match coming.try_recv() {
                Ok(picture) => {
                    self.keep(&picture);
                    return Some(picture);
                }
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => self.coming = None,
            }
        }
        if self.kept.len() < 2 {
            return None;
        }
        let picture = self.kept[self.place % self.kept.len()].clone();
        self.place += 1;
        Some(picture)
    }

    fn keep(&mut self, picture: &Picture) {
        if self.weight > KEPT_BYTES {
            return;
        }
        self.weight += picture.weight();
        if self.weight > KEPT_BYTES {
            self.kept = Vec::new();
        } else {
            self.kept.push(picture.clone());
        }
    }

    fn show(&mut self, ctx: &Context, picture: Picture) {
        let options = match self.kind {
            Kind::Mascot { pixelated: true } => TextureOptions::NEAREST,
            _ => TextureOptions::LINEAR,
        };
        let texture = |name, image| ctx.load_texture(name, image, options);
        match &mut self.film {
            Some(film) => {
                film.picture.set(picture.image, options);
                if let Some((texture, image)) = film.soft.as_mut().zip(picture.soft) {
                    TextureHandle::set(texture, image, options);
                }
            }
            None => {
                self.film = Some(Film {
                    picture: texture("film", picture.image),
                    soft: picture.soft.map(|image| texture("soft film", image)),
                });
            }
        }
    }
}
