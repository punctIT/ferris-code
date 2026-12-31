use std::fs;
use std::path::PathBuf;

use common::{PageSeen, PageWish, ServerEvent, SessionId};

use crate::server::ClientId;
use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::{Look, Looked};

impl Hub {
    pub(in crate::sessions::hub) fn page_wanted(
        &mut self,
        id: SessionId,
        wish: PageWish,
        tell: Looked,
    ) {
        let may_come_from: Vec<ClientId> = self.windows.iter().map(|window| window.app).collect();
        let run = self.session_mut(id).and_then(|s| s.run.as_mut());
        if let Some(run) = run.filter(|_| !may_come_from.is_empty()) {
            run.look = Some(Look {
                tell,
                may_come_from,
            });
            self.emit(To::Everyone, &ServerEvent::PageWanted { session: id, wish });
        }
    }

    pub(in crate::sessions::hub) fn page_seen(
        &mut self,
        app: ClientId,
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
        let settles = |look: &mut Look| page.is_ok() || look.is_lost_without(app);
        let look = run.and_then(|run| run.look.take_if(settles));
        let heard = look.is_some_and(|look| look.tell.send(page).is_ok());
        if !heard && let Some(photo) = photo {
            let _ = fs::remove_file(photo);
        }
    }

    pub(in crate::sessions::hub) fn nobody_looks_from(&mut self, app: ClientId) {
        for session in &mut self.sessions {
            if let Some(run) = &mut session.run {
                run.look.take_if(|look| look.is_lost_without(app));
            }
        }
    }
}
