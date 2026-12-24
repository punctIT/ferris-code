use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use eframe::egui::{ColorImage, Context, Id, TextureHandle, TextureOptions, Vec2, ViewportId};

use crate::platform::pdf::{Paper, Trouble};

const BIGGEST: u64 = 200 * 1024 * 1024;
const KEPT_UNSEEN: f64 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wish {
    pub page: usize,
    pub width: u32,
}

struct Drawn {
    width: u32,
    look: Option<TextureHandle>,
}

#[derive(Default)]
struct Desk {
    pages: Option<Result<Arc<Vec<Vec2>>, Trouble>>,
    wishes: Vec<Wish>,
    drawn: HashMap<usize, Drawn>,
    is_over: bool,
}

#[derive(Default)]
struct Shared {
    desk: Mutex<Desk>,
    called: Condvar,
}

pub struct Reader {
    shared: Arc<Shared>,
    version: u64,
    seen: f64,
}

type Open = Arc<Mutex<HashMap<PathBuf, Reader>>>;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn all(ctx: &Context) -> Open {
    ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<Open>(Id::unique("open-pdfs"))
            .clone()
    })
}

impl Desk {
    fn next(&self) -> Option<Wish> {
        let is_new = |wish: &&Wish| {
            let drawn = self.drawn.get(&wish.page);
            drawn.is_none_or(|drawn| drawn.width != wish.width)
        };
        self.wishes.iter().find(is_new).copied()
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        lock(&self.shared.desk).is_over = true;
        self.shared.called.notify_all();
    }
}

#[derive(Clone)]
pub struct Pages(Arc<Shared>);

impl Pages {
    pub fn sizes(&self) -> Option<Result<Arc<Vec<Vec2>>, Trouble>> {
        lock(&self.0.desk).pages.clone()
    }

    pub fn want(&self, wishes: Vec<Wish>) {
        let mut desk = lock(&self.0.desk);
        if desk.wishes == wishes {
            return;
        }
        let is_wanted = |page: &usize| wishes.iter().any(|wish| wish.page == *page);
        desk.drawn.retain(|page, _| is_wanted(page));
        desk.wishes = wishes;
        self.0.called.notify_all();
    }

    pub fn look(&self, page: usize) -> Option<TextureHandle> {
        lock(&self.0.desk).drawn.get(&page)?.look.clone()
    }
}

pub fn open(ctx: &Context, path: &Path, version: u64) -> Pages {
    let now = ctx.input(|input| input.time);
    let all = all(ctx);
    let mut all = lock(&all);
    if let Some(reader) = all.get_mut(path).filter(|known| known.version == version) {
        reader.seen = now;
        return Pages(reader.shared.clone());
    }
    let shared = Arc::<Shared>::default();
    let reader = Reader {
        shared: shared.clone(),
        version,
        seen: now,
    };
    all.insert(path.to_owned(), reader);
    let (path, desk, ctx) = (path.to_owned(), shared.clone(), ctx.clone());
    std::thread::spawn(move || {
        read(&path, &desk, &ctx);
    });
    Pages(shared)
}

pub fn tidy(ctx: &Context) {
    let now = ctx.input(|input| input.time);
    let all = all(ctx);
    lock(&all).retain(|_, reader| now - reader.seen < KEPT_UNSEEN);
}

fn paper(path: &Path) -> Result<Paper, Trouble> {
    let about = fs::metadata(path).map_err(|_| Trouble::CantRead)?;
    if about.len() > BIGGEST {
        return Err(Trouble::CantRead);
    }
    Paper::open(&fs::read(path).map_err(|_| Trouble::CantRead)?)
}

fn read(path: &Path, shared: &Shared, ctx: &Context) {
    let show = || ctx.request_repaint_of(ViewportId::ROOT);
    let paper = paper(path);
    let sizes = paper.as_ref().map(|paper| Arc::new(paper.sizes()));
    lock(&shared.desk).pages = Some(sizes.map_err(|trouble| *trouble));
    show();
    let Ok(paper) = paper else {
        return;
    };
    let name = path.to_string_lossy();
    let keep = |image: ColorImage| ctx.load_texture(name.clone(), image, TextureOptions::LINEAR);
    let mut desk = lock(&shared.desk);
    while !desk.is_over {
        let Some(wish) = desk.next() else {
            let waited = shared.called.wait(desk);
            desk = waited.unwrap_or_else(PoisonError::into_inner);
            continue;
        };
        drop(desk);
        let look = paper.draw(wish.page, wish.width).map(keep);
        desk = lock(&shared.desk);
        if desk.wishes.iter().any(|wanted| wanted.page == wish.page) {
            let width = wish.width;
            desk.drawn.insert(wish.page, Drawn { width, look });
        }
        show();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_seen_is_drawn_and_kept() {
        let wish = |page, width| Wish { page, width };
        let pages = Pages(Arc::default());
        pages.want(vec![wish(0, 300), wish(1, 300)]);
        for page in 0..2 {
            let drawn = Drawn {
                width: 300,
                look: None,
            };
            lock(&pages.0.desk).drawn.insert(page, drawn);
        }
        assert_eq!(lock(&pages.0.desk).next(), None);
        pages.want(vec![wish(1, 300), wish(2, 300)]);
        assert_eq!(lock(&pages.0.desk).next(), Some(wish(2, 300)));
        assert!(!lock(&pages.0.desk).drawn.contains_key(&0));
        pages.want(vec![wish(1, 600)]);
        assert_eq!(lock(&pages.0.desk).next(), Some(wish(1, 600)));
    }
}
