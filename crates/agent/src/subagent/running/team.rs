use std::convert::Infallible;
use std::future::pending;
use std::mem;
use std::pin::Pin;

use futures_util::FutureExt;
use futures_util::stream::{FuturesUnordered, StreamExt};
use tokio::select;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::context::Budget;
use crate::provider::{Call, ChatMessage};
use crate::subagent::post_office::Leaves;
use crate::subagent::running::dispatch::Hand;
use crate::subagent::running::report::reports_in_one;
use crate::subagent::{Dispatch, Mailbox};
use crate::tools::most_bytes;
use crate::turn::{Attention, Done, Host, Progress};

const AT_WORK: &str = "It is at work now, and its report comes to you by itself. Go on with what doesn't depend on it: start the other agents, or do work that isn't part of its task. If nothing is left, end your answer in one short sentence and don't guess what it will report.";

type Errands<'a> = Pin<Box<dyn Future<Output = ()> + Send + 'a>>;

pub(in crate::subagent) struct Returned {
    who: usize,
    pub title: String,
    pub for_the_user: bool,
    pub done: Option<Done>,
}

pub(crate) struct Team<'a, H: Host> {
    host: &'a H,
    pub(in crate::subagent) dispatch: Option<&'a Dispatch<'a, H>>,
    pub(in crate::subagent) budget: Budget,
    office: UnboundedSender<Errands<'a>>,
    tell: UnboundedSender<Returned>,
    told: UnboundedReceiver<Returned>,
    returned: Vec<Returned>,
}

pub(crate) struct Office<'a, H: Host> {
    host: &'a H,
    dispatch: Option<&'a Dispatch<'a, H>>,
    errands: UnboundedReceiver<Errands<'a>>,
    calls: Option<UnboundedReceiver<usize>>,
    tell: UnboundedSender<Returned>,
}

impl<H: Host> Office<'_, H> {
    pub async fn stay_open(mut self) -> Infallible {
        let (Some(dispatch), Some(mut calls)) = (self.dispatch, self.calls.take()) else {
            return pending().await;
        };
        let post = dispatch.mail().post();
        let mut at_work: FuturesUnordered<Errands<'_>> = FuturesUnordered::new();
        loop {
            select! {
                Some(errand) = self.errands.recv() => at_work.push(errand),
                Some(who) = calls.recv() => {
                    at_work.push(Box::pin(call_back(dispatch, who, self.tell.clone())));
                }
                title = self.host.wanted() => post.call(&title),
                Some(()) = at_work.next(), if !at_work.is_empty() => {}
            }
        }
    }
}

async fn call_back<H: Host>(
    dispatch: &Dispatch<'_, H>,
    who: usize,
    tell: UnboundedSender<Returned>,
) {
    match dispatch.call_back(who).await {
        Ok(hand) => send_out(dispatch, hand, tell).await,
        Err(why) => {
            let post = dispatch.mail().post();
            post.couldnt(who, &why);
            post.leaves(who, Leaves::Refused);
            dispatch.tell_changes();
            let _ = tell.send(Returned {
                who,
                title: post.name_of(who),
                for_the_user: false,
                done: Some(Done::badly(why)),
            });
        }
    }
}

async fn send_out<H: Host>(
    dispatch: &Dispatch<'_, H>,
    hand: Hand<H::Helper>,
    tell: UnboundedSender<Returned>,
) {
    let for_the_user = hand.is_spoken_to();
    let has_letters = hand.mail.has_letters() || hand.mail.may_get_a_task();
    let is_needed = !hand.was_here || for_the_user || has_letters;
    let (done, how) = if is_needed {
        let (done, how) = dispatch.follow(&hand).await;
        (Some(done), how)
    } else {
        hand.rests();
        (None, Leaves::Done)
    };
    let post = dispatch.mail().post();
    let who = hand.mail.whose();
    let has_more = how == Leaves::Done && hand.is_spoken_to();
    if let Some(done) = done.as_ref().filter(|done| done.failed) {
        post.couldnt(who, &done.content);
    }
    let goes_on = how == Leaves::Done && done.as_ref().is_none_or(|done| !done.failed);
    let is_told = how == Leaves::Done && post.was_told(who);
    post.leaves(who, how);
    dispatch.tell_changes();
    if has_more || (goes_on && hand.mail.may_get_a_task()) {
        post.call(&hand.title);
    }
    let _ = tell.send(Returned {
        who,
        title: hand.title,
        for_the_user,
        done: done.filter(|_| !is_told),
    });
}

impl<'a, H: Host> Team<'a, H> {
    pub fn led_by(
        host: &'a H,
        dispatch: Option<&'a Dispatch<'a, H>>,
        budget: Budget,
    ) -> (Self, Office<'a, H>) {
        let (office, errands) = unbounded_channel();
        let (tell, told) = unbounded_channel();
        let team = Self {
            host,
            dispatch,
            budget,
            office,
            tell: tell.clone(),
            told,
            returned: Vec::new(),
        };
        let office = Office {
            host,
            dispatch,
            errands,
            calls: dispatch.map(|dispatch| dispatch.mail().post().open()),
            tell,
        };
        (team, office)
    }

    fn mail(&self) -> Option<&'a Mailbox> {
        self.dispatch.map(Dispatch::mail)
    }

    fn anyone_away(&self) -> bool {
        self.mail().is_some_and(|mail| mail.post().away() > 0)
    }

    pub fn may_send(&self) -> bool {
        self.dispatch.is_some()
    }

    pub fn is_out(&mut self) -> bool {
        self.collect();
        let written = self.mail().is_some_and(Mailbox::has_letters);
        self.anyone_away() || written || !self.returned.is_empty() || self.list_is_over()
    }

    fn list_is_over(&self) -> bool {
        let post = self.mail().map(Mailbox::post);
        !self.anyone_away() && post.is_some_and(|post| post.has_news_of_the_list())
    }

    pub fn settles(&self) -> bool {
        self.mail().is_some_and(|mail| mail.post().settle())
    }

    pub fn call(&self, title: &str) {
        if let Some(mail) = self.mail() {
            mail.post().call(title);
        }
    }

    pub async fn send(&mut self, calls: &[Call], stays: bool) -> Vec<Done> {
        let mut hired = Vec::with_capacity(calls.len());
        for call in calls {
            hired.push(match self.dispatch {
                Some(dispatch) => dispatch.sent(call).await,
                None => Err(Done::unclear("There are no agents to send.")),
            });
        }
        let started = hired.into_iter();
        let started: Vec<_> = started.map(|hand| Ok(self.start(hand?))).collect();
        if stays {
            self.wait().await;
        }
        let results = started.into_iter().map(|started| match started {
            Ok(who) => self.result_of(who),
            Err(done) => done,
        });
        results.collect()
    }

    pub(in crate::subagent) fn start(&self, hand: Hand<H::Helper>) -> usize {
        let who = hand.mail.whose();
        if let Some(dispatch) = self.dispatch {
            let errand = send_out(dispatch, hand, self.tell.clone());
            let _ = self.office.send(Box::pin(errand));
        }
        who
    }

    fn result_of(&mut self, who: usize) -> Done {
        let mut returned = self.returned.iter();
        let place = returned.position(|back| back.who == who);
        let done = place.and_then(|place| self.returned.remove(place).done);
        done.unwrap_or_else(|| Done::well(AT_WORK))
    }

    pub async fn wait(&mut self) {
        self.collect();
        let Some(mail) = self.mail().filter(|_| self.anyone_away()) else {
            return;
        };
        self.host.report(Progress::Waiting);
        while self.anyone_away() {
            select! {
                biased;
                Some(back) = self.told.recv() => self.welcome(back),
                () = self.host.called(Attention::Free) => return,
                () = mail.called() => return,
            }
        }
        self.collect();
    }

    pub async fn come_back(&mut self) {
        if let Some(mail) = self.mail() {
            mail.post().main_is_over();
        }
        self.collect();
        if self.anyone_away() {
            self.host.report(Progress::Waiting);
        }
        while self.anyone_away()
            && let Some(back) = self.told.recv().await
        {
            self.welcome(back);
        }
        self.collect();
    }

    pub fn reports(&mut self) -> Option<ChatMessage> {
        self.news().map(ChatMessage::report)
    }

    pub(in crate::subagent) fn news(&mut self) -> Option<String> {
        self.collect();
        let returned = mem::take(&mut self.returned);
        let post = self.mail()?.post();
        let (most, away) = (most_bytes(self.budget.most), post.away());
        let list = (away == 0).then(|| post.news_of_the_list(true, most));
        let reports = (!returned.is_empty()).then(|| reports_in_one(&returned, away, most));
        let all: Vec<String> = list.flatten().into_iter().chain(reports).collect();
        (!all.is_empty()).then(|| all.join("\n\n"))
    }

    pub fn news_so_far(&self) -> Option<ChatMessage> {
        let most = most_bytes(self.budget.most);
        let news = self.mail()?.post().news_of_the_list(false, most);
        news.map(ChatMessage::report)
    }

    fn collect(&mut self) {
        while let Ok(back) = self.told.try_recv() {
            self.welcome(back);
        }
    }

    fn welcome(&mut self, back: Returned) {
        if back.done.is_some() {
            self.returned.push(back);
        }
    }
}

impl<T: crate::subagent::Helper> Hand<T> {
    fn is_spoken_to(&self) -> bool {
        self.helper.called(Attention::Free).now_or_never().is_some()
    }
}
