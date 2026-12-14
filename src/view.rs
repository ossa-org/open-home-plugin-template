use std::convert::Infallible;
use std::path::Path;
use std::sync::Arc;

use futures::Stream;
use open_home_plugin::protocol::{Failure, FailureCode, Level};
use open_home_plugin::view::axum::extract::{Path as Segment, State};
use open_home_plugin::view::axum::response::sse::{Event, KeepAlive, Sse};
use open_home_plugin::view::axum::routing::{get, post};
use open_home_plugin::view::axum::{Json, Router};
use open_home_plugin::view::{Person, Problem, files};
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;

use crate::{LAMPS, Lamps};

/// The page of the plugin and what it asks. `web` is the folder of the page.
pub fn view(lamps: Arc<Lamps>, web: &Path) -> Router {
    Router::new()
        .route("/api/lamps", get(list))
        .route("/api/lamps/{id}/{property}", post(write))
        .route("/api/changes", get(changes))
        .with_state(lamps)
        .merge(files(web))
}

/// Only the lamps that this person may see, each with whether they may change it.
async fn list(State(lamps): State<Arc<Lamps>>, Person(caller): Person) -> Json<Vec<Value>> {
    let known = lamps.all().await;
    let seen = LAMPS
        .into_iter()
        .filter(|(id, ..)| caller.may(id, Level::View))
        .filter_map(|(id, title, area)| {
            let lamp = known.get(id)?;
            let is_open = caller.may(id, Level::Control);
            Some(json!({ "id": id, "title": title, "area": area, "lamp": lamp, "mayChange": is_open }))
        });
    Json(seen.collect())
}

async fn write(
    State(lamps): State<Arc<Lamps>>,
    Person(caller): Person,
    Segment((id, property)): Segment<(String, String)>,
    Json(value): Json<Value>,
) -> Result<(), Problem> {
    if !caller.may(&id, Level::Control) {
        let refused = Failure::new(FailureCode::Refused, "you may not change this lamp");
        return Err(refused.into());
    }
    Ok(lamps.write(&id, &property, value).await?)
}

/// The id of each lamp that changes, also when somebody else changed it.
async fn changes(
    State(lamps): State<Arc<Lamps>>,
    Person(caller): Person,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let start = (lamps.changes(), caller);
    let events = futures::stream::unfold(start, |(mut changes, caller)| async move {
        loop {
            match changes.recv().await {
                Ok(id) if caller.may(&id, Level::View) => {
                    return Some((Ok(Event::default().data(id)), (changes, caller)));
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return None,
            }
        }
    });
    Sse::new(events).keep_alive(KeepAlive::default())
}
