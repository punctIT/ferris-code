use crate::sessions::hub::{Hub, News};

impl Hub {
    pub(in crate::sessions::hub) fn look_for_release(&mut self) {
        let Some(site) = self.releases.look() else {
            return;
        };
        let tell = self.tell.clone();
        self.runtime.spawn(async move {
            let _ = tell.send(News::ReleasesLooked(site.latest().await));
        });
        self.publish_releases();
    }
}
