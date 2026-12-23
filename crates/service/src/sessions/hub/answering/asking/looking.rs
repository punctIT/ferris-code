use std::fs;
use std::path::PathBuf;

use common::{PageSeen, PageWish, ServerEvent, SessionId};

use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::Looked;

impl Hub {
    pub(in crate::sessions::hub) fn page_wanted(
        &mut self,
        id: SessionId,
        wish: PageWish,
        looked: Looked,
    ) {
        let run = self.session_mut(id).and_then(|s| s.run.as_mut());
        if let Some(run) = run {
            run.look = Some(looked);
            self.emit(To::Everyone, &ServerEvent::PageWanted { session: id, wish });
        }
    }

    pub(in crate::sessions::hub) fn page_seen(
        &mut self,
        id: SessionId,
        mut page: Result<PageSeen, String>,
    ) {
        let photo = match &mut page {
            Ok(seen) => seen.picture.take().map(PathBuf::from),
            Err(_) => None,
        };
        let ours = self.archive.pasted();
        let photo = photo.filter(|path| ours.is_some() && path.parent() == ours.as_deref());
        if let (Ok(seen), Some(photo)) = (&mut page, &photo) {
            seen.picture = Some(photo.display().to_string());
        }
        let run = self.session_mut(id).and_then(|s| s.run.as_mut());
        let looked = run.and_then(|run| run.look.take());
        let heard = looked.is_some_and(|looked| looked.send(page).is_ok());
        if !heard && let Some(photo) = photo {
            let _ = fs::remove_file(photo);
        }
    }
}
