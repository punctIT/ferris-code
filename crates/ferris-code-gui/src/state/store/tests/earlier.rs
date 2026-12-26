use common::{ClientRequest, Earlier, Wanted};

use super::*;

const SESSION: SessionId = SessionId(1);

fn said(id: u64, role: Role, blocks: Vec<Block>) -> Message {
    Message {
        id: MessageId(id),
        role,
        blocks,
    }
}

fn words(id: u64, role: Role) -> Message {
    said(id, role, vec![Block::Text(format!("Words {id}"))])
}

fn agent(state: SubagentState) -> Block {
    Block::Agent(Subagent {
        session: SessionId(9),
        kind: SubagentKind::Explore,
        title: "Look".into(),
        model: None,
        state,
        doing: None,
        steps: 0,
        seconds: 0,
    })
}

fn with_earlier(cards: Vec<Message>) -> Store {
    let mut store = Store::default();
    let event = ServerEvent::SessionOpened {
        summary: summary(1),
        messages: vec![words(5, Role::User), words(6, Role::Assistant)],
        earlier: Box::new(Earlier { count: 4, cards }),
        details: SessionDetails::default(),
        team: Box::default(),
        asks: vec![],
        waiting: vec![],
        busy: BusyFor::default(),
    };
    store.apply(event, 0.0);
    store
}

fn came(store: &mut Store, before: u64, messages: Vec<Message>, left: u32) {
    let event = ServerEvent::EarlierRead {
        session: SESSION,
        before: MessageId(before),
        messages,
        left,
    };
    store.apply(event, 0.0);
}

fn known(store: &Store) -> Vec<u64> {
    let messages = &store.open.as_ref().unwrap().messages;
    messages.iter().map(|message| message.id.0).collect()
}

fn ask(store: &mut Store) -> Option<ClientRequest> {
    let open = store.open_mut(SESSION).unwrap();
    open.ask_for_earlier(Wanted::OnePage)
}

#[test]
fn earlier_messages_are_asked_for_once_and_come_in_front() {
    let mut store = with_earlier(vec![]);
    let wanted = ClientRequest::ReadEarlier {
        session: SESSION,
        before: MessageId(5),
        wanted: Wanted::OnePage,
    };
    assert_eq!(ask(&mut store), Some(wanted));
    assert_eq!(ask(&mut store), None);
    let page = || vec![words(3, Role::User), words(4, Role::Assistant)];
    came(&mut store, 5, page(), 2);
    came(&mut store, 5, page(), 2);
    assert_eq!(known(&store), [3, 4, 5, 6]);
    assert!(!store.open.as_ref().unwrap().is_whole());
    assert!(ask(&mut store).is_some());
    let page = vec![words(1, Role::User), words(2, Role::Assistant)];
    came(&mut store, 3, page, 0);
    assert_eq!(known(&store), [1, 2, 3, 4, 5, 6]);
    assert!(store.open.as_ref().unwrap().is_whole());
    assert_eq!(ask(&mut store), None);
}

#[test]
fn what_is_let_go_keeps_its_agents_and_comes_back() {
    let mut store = with_earlier(vec![]);
    let work = said(4, Role::Assistant, vec![agent(SubagentState::Done)]);
    assert!(ask(&mut store).is_some());
    let let_go = |store: &mut Store, first| {
        let open = store.open_mut(SESSION).unwrap();
        open.let_go_before(MessageId(first));
    };
    let_go(&mut store, 6);
    assert_eq!(known(&store), [5, 6]);
    came(&mut store, 5, vec![words(3, Role::User), work.clone()], 2);

    let_go(&mut store, 5);
    assert_eq!(known(&store), [5, 6]);
    let open = store.open.as_ref().unwrap();
    assert_eq!((open.is_whole(), open.agents().len()), (false, 1));
    assert!(ask(&mut store).is_some());
    let everything = [1, 2, 3].map(|id| words(id, Role::User));
    let everything = everything.into_iter().chain([work]).collect();
    came(&mut store, 5, everything, 0);
    assert_eq!(known(&store), [1, 2, 3, 4, 5, 6]);
    let open = store.open.as_ref().unwrap();
    assert_eq!((open.is_whole(), open.agents().len()), (true, 1));
}

#[test]
fn agents_and_plans_are_known_before_their_messages_come() {
    let plan = Block::Tool(ToolCall {
        kind: ToolKind::Plan,
        target: "Go back".into(),
        status: ToolStatus::Passed,
        note: None,
        output: ToolOutput::Markdown("# Go back".into()),
    });
    let gap = || Block::Text(String::new());
    let going = agent(SubagentState::Working);
    let card = said(2, Role::Assistant, vec![gap(), plan.clone(), gap(), going]);
    let mut store = with_earlier(vec![card]);
    let place = PlanId {
        message: MessageId(2),
        block: 1,
    };
    let check = |store: &Store, state| {
        let open = store.open.as_ref().unwrap();
        assert_eq!(open.plan(place).unwrap().text, "# Go back");
        assert_eq!(open.plans().len(), 1);
        let states: Vec<_> = open.agents().iter().map(|agent| agent.state).collect();
        assert_eq!(states, [state]);
    };
    check(&store, SubagentState::Working);
    let updated = ServerEvent::BlockUpdated {
        session: SESSION,
        message: MessageId(2),
        index: 3,
        block: agent(SubagentState::Done),
    };
    store.apply(updated, 0.0);
    check(&store, SubagentState::Done);
    assert!(ask(&mut store).is_some());
    let text = Block::Text("First".into());
    let whole = vec![text.clone(), plan, text, agent(SubagentState::Done)];
    let page = vec![words(1, Role::User), said(2, Role::Assistant, whole)];
    came(&mut store, 5, page, 0);
    assert_eq!(known(&store), [1, 2, 5, 6]);
    check(&store, SubagentState::Done);
}
