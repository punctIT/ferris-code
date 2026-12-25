use common::{ProviderKind, SignInStep};

use crate::server::ClientId;
use crate::sessions::hub::{Hub, News};

impl Hub {
    pub(super) fn sign_in(&mut self, app: ClientId, kind: ProviderKind, step: SignInStep) {
        match step {
            SignInStep::Start => self.begin_a_visit(app, kind),
            SignInStep::GiveUp => self.providers.give_up_the_visit(kind),
            SignInStep::Leave => {
                if let Some(plan) = self.providers.plan_to_leave(kind) {
                    self.runtime.spawn(plan.sign_out(self.client.http()));
                }
            }
        }
        self.publish_providers();
    }

    fn begin_a_visit(&mut self, app: ClientId, kind: ProviderKind) {
        let Some(plan) = self.providers.plan_to_enter(kind) else {
            return;
        };
        let (http, tell) = (self.client.http().clone(), self.tell.clone());
        let visit = self.runtime.spawn(async move {
            let show = |page| {
                let _ = tell.send(News::SignInPage(app, page));
            };
            let visit = plan.sign_in(&http, &show).await;
            let _ = tell.send(News::SignedIn(kind, visit));
        });
        self.providers.visit_began(kind, visit.abort_handle());
    }
}
