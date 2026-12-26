//! The route `cielr acp` serves without `--route`: the one the last `cielr acp --login <route>`
//! chose, else the first subscription that is signed in, else ChatGPT. A key costs money with each
//! request, so nothing but the user picks its route.

use std::fs;
use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use super::chatgpt::has_plan_use;
use super::login;
use super::store::Store;
use crate::identity::NAME;
use crate::mcp::config::write;
use crate::status::{self, ClaudeEnv, Route, Sources, State};

/// The file in cielR's folder that holds the id of the chosen route.
const FILE: &str = "default-route";

/// How long a terminal that has nothing to ask stays open. T3 Code shows an error when one ends before
/// it is drawn.
const READ_WAIT: Duration = Duration::from_secs(2);

pub fn read(home: &Path, claude: &ClaudeEnv) -> Route {
    chosen(home)
        .or_else(|| subscription(home, claude))
        .unwrap_or(Route::ChatGpt)
}

/// Chooses `route`, which a thread uses, if `read` found it by itself. Then a later sign-in to
/// another one does not change what the client serves.
pub fn keep(home: &Path, route: Route) {
    if chosen(home).is_none() && subscription(home, &ClaudeEnv::from_process()) == Some(route) {
        // The next thread tries again.
        let _ = save(home, route);
    }
}

fn chosen(home: &Path) -> Option<Route> {
    let id = fs::read_to_string(home.join(FILE)).ok()?;
    Route::parse(id.trim())
}

/// The first subscription that is signed in.
fn subscription(home: &Path, claude: &ClaudeEnv) -> Option<Route> {
    let file = Store::new(home).read().unwrap_or_default();
    let chatgpt = file.chatgpt.as_ref().is_some_and(|chatgpt| {
        let current = chatgpt.current.and_then(|id| chatgpt.registration(id));
        current.is_some_and(|account| account.tokens.is_some() && has_plan_use(account))
    });
    let claude = || {
        status::read_any_version(home, Route::Claude, claude)
            .is_some_and(|cache| cache.state == State::Ready)
    };
    if chatgpt {
        Some(Route::ChatGpt)
    } else {
        claude().then_some(Route::Claude)
    }
}

/// `cielr acp --login <route>`.
pub fn main(route: Route) -> ExitCode {
    login::exit_code(login::in_home(|home| {
        sign_in(home, route, &Sources::default())
    }))
}

/// Signs `route` in and makes it the default. One that is ready needs no sign-in, unless it was
/// chosen before: then the user wants another account.
fn sign_in(home: &Path, route: Route, sources: &Sources) -> Result<(), String> {
    let claude = ClaudeEnv::from_process();
    let ready = || {
        status::refresh(home, route, &claude, sources)
            .is_ok_and(|cache| cache.state == State::Ready)
    };
    if chosen(home) != Some(route) && ready() {
        println!("{NAME} is signed in already ({}).", route.label());
        thread::sleep(READ_WAIT);
    } else {
        login::sign_in_route(home, route, sources)?;
    }
    save(home, route).map_err(|error| format!("{NAME} could not save the route: {error}"))
}

fn save(home: &Path, route: Route) -> io::Result<()> {
    write(home, FILE, route.id().as_bytes())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Duration;

    use super::{chosen, keep, read, save, sign_in};
    use crate::auth::store::{KeyEntry, Secret, Store};
    use crate::model::testkit::{FakeServer, run};
    use crate::status::tests::{self as status, PLAN_USE, listed, models_answer, sources};
    use crate::status::{ClaudeEnv, Route};
    use crate::tools::test_support::Scratch;

    #[test]
    fn a_subscription_is_found_and_kept_and_a_key_has_to_be_chosen() {
        let scratch = Scratch::new();
        let home = scratch.path("home");
        let route = || read(&home, &ClaudeEnv::default());
        status::sign_in(&home, PLAN_USE);
        keep(&home, Route::Claude);
        assert_eq!(chosen(&home), None, "nobody signed in to it");
        keep(&home, Route::ChatGpt);
        assert_eq!(chosen(&home), Some(Route::ChatGpt));

        save(&home, Route::Claude).unwrap();
        keep(&home, Route::ChatGpt);
        assert_eq!(route(), Route::Claude, "a choice stays");

        fs::write(home.join(super::FILE), "gone").unwrap();
        let store = Store::new(&home);
        let locked = store.lock().unwrap();
        let mut file = store.read().unwrap();
        file.chatgpt = None;
        file.anthropic = Some(KeyEntry {
            key: Secret::new("key"),
        });
        locked.write(&file).unwrap();
        assert_eq!(route(), Route::ChatGpt, "not the key's");
        keep(&home, Route::Anthropic);
        assert_eq!(chosen(&home), None);
        save(&home, Route::Anthropic).unwrap();
        assert_eq!(route(), Route::Anthropic);
    }

    #[test]
    fn a_route_that_is_ready_is_chosen_without_another_sign_in() {
        let scratch = Scratch::new();
        let home = scratch.path("home");
        status::sign_in(&home, PLAN_USE);
        run(Duration::from_secs(10), async {
            let server = FakeServer::start(vec![models_answer(vec![listed("gpt-6-luna")])]).await;
            let (from, sources) = (home.clone(), sources(&server));
            let signed_in =
                tokio::task::spawn_blocking(move || sign_in(&from, Route::ChatGpt, &sources));
            signed_in.await.unwrap().unwrap();
        });
        assert_eq!(chosen(&home), Some(Route::ChatGpt));
    }
}
