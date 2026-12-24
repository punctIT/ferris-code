use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::web::{Address, Page};

const MOST: usize = 4;

#[derive(Debug, Default)]
pub struct Shelf(Mutex<VecDeque<(Address, Arc<Page>)>>);

impl Shelf {
    fn pages(&self) -> MutexGuard<'_, VecDeque<(Address, Arc<Page>)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn keep(&self, asked: &Address, page: Page) -> Arc<Page> {
        let page = Arc::new(page);
        let mut pages = self.pages();
        pages.retain(|(known, _)| known != asked);
        pages.push_front((asked.clone(), page.clone()));
        pages.truncate(MOST);
        page
    }

    pub fn find(&self, asked: &Address) -> Option<Arc<Page>> {
        let pages = self.pages();
        let mut found = pages.iter();
        let found = found.find(|(known, page)| known == asked || page.address == *asked);
        found.map(|(_, page)| page.clone())
    }
}
