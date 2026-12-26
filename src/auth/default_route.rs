//! The route `cielr acp` serves without `--route`: the one the last `cielr acp --login <route>`
//! chose, else the first that is signed in, else ChatGPT.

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
use crate::session::private_dir;
use crate::status::{self, ClaudeEnv, Route, Sources, State};

/// The file in cielR's folder that holds the id of the chosen route.
const FILE: &str = "default-route";

/// How long a terminal that has nothing to ask stays open. T3 Code shows an error when one ends before
/// it is drawn.
const READ_WAIT: Duration = Duration::from_secs(2);

pub fn read(home: &Path, claude: &ClaudeEnv) -> Route {
    let chosen = fs::read_to_string(home.join(FILE)).ok();
    (chosen.and_then(|id| Route::parse(id.trim())))
        .or_else(|| signed_in(home, claude))
        .unwrap_or(Route::ChatGpt)
}

/// A key in the environment does not count: nobody chose to pay for cielR with it.
fn signed_in(home: &Path, claude: &ClaudeEnv) -> Option<Route> {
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
    } else if claude() {
        Some(Route::Claude)
    } else if file.openai.is_some() {
        Some(Route::OpenAi)
    } else {
        file.anthropic.map(|_| Route::Anthropic)
    }
}

/// `cielr acp --login <route>`.
pub fn main(route: Route) -> ExitCode {
    login::exit_code(login::in_home(|home| {
        sign_in(home, route, &Sources::default())
    }))
}

/// Signs `route` in and makes it the default. Another route than the
/// one served so far that is ready needs no sign-in.
fn sign_in(home: &Path, route: Route, sources: &Sources) -> Result<(), String> {
    let claude = ClaudeEnv::from_process();
    let ready = || {
        status::refresh(home, route, &claude, sources)
            .is_ok_and(|cache| cache.state == State::Ready)
    };
    if read(home, &claude) != route && ready() {
        println!("{NAME} is signed in already ({}).", route.label());
        thread::sleep(READ_WAIT);
    } else {
        login::sign_in_route(home, route, sources)?;
    }
    save(home, route).map_err(|error| format!("{NAME} could not save the route: {error}"))
}

fn save(home: &Path, route: Route) -> io::Result<()> {
    private_dir(home)?;
    fs::write(home.join(FILE), route.id())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::read;
    use crate::auth::store::{KeyEntry, Secret, Store};
    use crate::status::{ClaudeEnv, Route};

    #[test]
    fn the_chosen_route_comes_before_one_that_is_signed_in() {
        let home = std::env::temp_dir().join(format!("cielr-default-route-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let route = || read(&home, &ClaudeEnv::default());
        assert!(route() == Route::ChatGpt, "nothing is signed in");

        let store = Store::new(&home);
        let locked = store.lock().unwrap();
        let mut file = store.read().unwrap();
        file.anthropic = Some(KeyEntry {
            key: Secret::new("key"),
        });
        locked.write(&file).unwrap();
        assert!(route() == Route::Anthropic, "the only one");

        super::save(&home, Route::OpenAi).unwrap();
        assert!(route() == Route::OpenAi, "the chosen one");
        fs::write(home.join(super::FILE), "gone").unwrap();
        assert!(route() == Route::Anthropic);
        fs::remove_dir_all(&home).unwrap();
    }
}
