use std::sync::{Mutex, mpsc};
use std::thread;
use std::time::Duration;

use secret_service::blocking::SecretService;
use secret_service::{EncryptionType, Error};

const MAIN: &str = "default";
const NAME_OF_A_NEW_ONE: &str = "Default keyring";
const TIME_FOR_A_PASSWORD: Duration = Duration::from_secs(90);

type Answer = Result<(), String>;

static ANSWERED: Mutex<Option<Answer>> = Mutex::new(None);

fn unlock(may_make: bool) -> Result<(), Error> {
    let safes = SecretService::connect(EncryptionType::Plain);
    let safes = safes.map_err(|_| Error::Unavailable)?;
    match safes.get_default_collection() {
        Ok(safe) => safe.ensure_unlocked(),
        Err(Error::NoResult) if may_make => {
            let made = safes.create_collection(NAME_OF_A_NEW_ONE, MAIN)?;
            made.ensure_unlocked()
        }
        Err(Error::NoResult) => Ok(()),
        Err(err) => Err(err),
    }
}

fn in_words(err: &Error) -> String {
    match err {
        Error::Prompt | Error::Locked => "the keyring of this system stayed locked".into(),
        Error::Unavailable => "no keyring is running on this system".into(),
        other => other.to_string(),
    }
}

fn once(answered: &Mutex<Option<Answer>>, ask: impl FnOnce() -> Answer) -> Answer {
    let mut answered = answered.lock().unwrap_or_else(|broken| broken.into_inner());
    answered.get_or_insert_with(ask).clone()
}

fn in_time(patience: Duration, ask: impl FnOnce() -> Answer + Send + 'static) -> Answer {
    let (tell, hear) = mpsc::channel();
    thread::spawn(move || tell.send(ask()));
    hear.recv_timeout(patience)
        .unwrap_or_else(|_| Err("the keyring of this system didn't answer".into()))
}

fn ask_to_open(may_make: bool) -> Answer {
    in_time(TIME_FOR_A_PASSWORD, move || {
        unlock(may_make).map_err(|err| in_words(&err))
    })
}

pub fn open_to_read() -> Answer {
    once(&ANSWERED, || ask_to_open(false))
}

pub fn open_to_save() -> Answer {
    let opened = ask_to_open(true);
    if opened.is_ok() {
        let mut answered = ANSWERED.lock().unwrap_or_else(|broken| broken.into_inner());
        *answered = Some(Ok(()));
    }
    opened
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_user_is_asked_for_the_password_only_once() {
        let (answered, mut asked) = (Mutex::new(None), 0);
        for _ in 0..12 {
            let answer = once(&answered, || {
                asked += 1;
                Err(in_words(&Error::Prompt))
            });
            assert!(answer.unwrap_err().contains("stayed locked"));
        }
        assert_eq!(asked, 1);
    }

    #[test]
    fn nobody_waits_for_ever_for_a_password() {
        let (_open, closed) = mpsc::channel::<Answer>();
        let answer = in_time(Duration::from_millis(20), move || {
            closed.recv().unwrap_or(Ok(()))
        });
        assert!(answer.unwrap_err().contains("didn't answer"));
        assert_eq!(in_time(Duration::from_secs(20), || Ok(())), Ok(()));
    }
}
