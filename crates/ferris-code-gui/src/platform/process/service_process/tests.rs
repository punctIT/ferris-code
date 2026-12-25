use crate::platform::process::service_process::group::examples::{
    give_up_at_once, until_input_ends,
};
use crate::platform::process::service_process::*;

fn wait_for_the_end(service: &ServiceProcess) {
    let start = Instant::now();
    loop {
        let mut state = service.0.lock().unwrap();
        if state.child.as_mut().unwrap().try_wait().unwrap().is_some() {
            return;
        }
        drop(state);
        assert!(start.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn it_leaves_by_itself_when_the_app_closes() {
    let service = ServiceProcess::new(Box::new(until_input_ends));
    service.keep_running();
    let first = service.id();
    assert!(first.is_some());
    service.keep_running();
    assert_eq!(service.id(), first);
    let asked = Instant::now();
    service.stop();
    assert!(asked.elapsed() < TIME_TO_LEAVE);
    service.keep_running();
    assert_eq!(service.id(), None);
}

#[test]
fn it_comes_back_after_a_crash() {
    let service = ServiceProcess::new(Box::new(until_input_ends));
    service.keep_running();
    let first = service.id();
    let mut state = service.0.lock().unwrap();
    state.child.as_mut().unwrap().kill().unwrap();
    state.started = Some(Instant::now() - Duration::from_secs(2));
    drop(state);
    wait_for_the_end(&service);
    service.keep_running();
    assert_ne!(service.id(), first);
    service.stop();
}

#[test]
fn it_is_not_started_over_and_over() {
    let service = ServiceProcess::new(Box::new(give_up_at_once));
    service.keep_running();
    let first = service.id();
    wait_for_the_end(&service);
    service.0.lock().unwrap().started = Some(Instant::now());
    for _ in 0..5 {
        service.keep_running();
    }
    assert_eq!(service.id(), first);
    service.stop();
}
