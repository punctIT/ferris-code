use std::sync::{Mutex, MutexGuard, PoisonError};

use common::PageItem;

use crate::web::Address;

#[derive(Debug)]
struct Known {
    address: Address,
    items: Vec<PageItem>,
}

#[derive(Debug, Default)]
pub struct Panel(Mutex<Option<Known>>);

impl Panel {
    fn known(&self) -> MutexGuard<'_, Option<Known>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_known(&self) -> bool {
        self.known().is_some()
    }

    pub fn saw(&self, address: &Address, items: &[PageItem]) {
        *self.known() = Some(Known {
            address: address.clone(),
            items: items.to_vec(),
        });
    }

    pub fn address(&self) -> Option<Address> {
        self.known().as_ref().map(|known| known.address.clone())
    }

    pub fn item(&self, number: u32) -> Option<PageItem> {
        let known = self.known();
        let mut items = known.as_ref()?.items.iter();
        items.find(|item| item.number == number).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_of_a_page_are_known_until_the_next_look() {
        let panel = Panel::default();
        assert!(!panel.is_known() && panel.item(1).is_none());
        let item = |number, name: &str| PageItem {
            number,
            name: name.into(),
            is_secret: false,
        };
        let address = Address::read("https://example.com/a").unwrap();
        panel.saw(&address, &[item(1, "Home"), item(2, "Buy")]);
        assert_eq!(panel.item(2), Some(item(2, "Buy")));
        assert_eq!(panel.address().unwrap().site(), "example.com");
        panel.saw(&address, &[item(4, "Other")]);
        assert!(panel.item(1).is_none() && panel.item(4).is_some());
    }
}
