use agent::fake::TestFolder;

use super::*;
use crate::storage::MemoryKeys;

#[test]
fn what_is_chosen_stays_and_keys_never_reach_a_file() {
    let test = TestFolder::new("search");
    let keys = MemoryKeys::default();
    let load = || Search::load(Some(test.path()), Arc::new(keys.clone()));
    let mut search = load();
    let info = search.info();
    assert!(info.on && info.engine == SearchEngine::Exa && search.engine().is_some());

    let tavily = |on, key: Option<&str>| SearchUpdate {
        on,
        engine: SearchEngine::Tavily,
        api_key: key.map(Into::into),
    };
    search.update(tavily(true, None)).unwrap();
    assert!(search.engine().is_none());
    search
        .update(tavily(true, Some("tvly-0123456789abcdef")))
        .unwrap();
    assert_eq!(search.engine().unwrap().name(), "Tavily");

    let mut search = load();
    let info = search.info();
    assert_eq!(info.engine, SearchEngine::Tavily);
    assert_eq!(info.engines[1].key_hint.as_deref(), Some("tvly-0…cdef"));
    let file = std::fs::read_to_string(test.path().join(FILE)).unwrap();
    assert!(!file.contains("0123456789"), "{file}");

    search.update(tavily(false, None)).unwrap();
    assert!(search.engine().is_none());
    search.forget_key(SearchEngine::Tavily).unwrap();
    let search = load();
    assert!(!search.info().on && search.info().engines[1].key_hint.is_none());
}
