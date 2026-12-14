//! The plugin next to a portal that only exists in this test.

use std::path::Path;
use std::sync::Arc;

use http_body_util::BodyExt;
use open_home_plugin::documents::Archive;
use open_home_plugin::protocol::{Act, Caller, Manifest};
use open_home_plugin::testing::FakeHome;
use open_home_plugin::view::axum::Router;
use open_home_plugin::view::axum::body::Body;
use open_home_plugin::view::axum::http::{Request, StatusCode};
use open_lamps::{Lamps, MODEL, view};
use serde_json::{Value, json};
use tower::ServiceExt;

const ALA: &str = r#"{"person":"Ala","all":"manage"}"#;
const JAN: &str = r#"{"person":"Jan","things":{"desk":"view"}}"#;

async fn start() -> (FakeHome, Arc<Lamps>, Router) {
    let (portal, home) = FakeHome::start(MODEL.app).await.expect("portal");
    let documents = home.documents(MODEL).await.expect("documents");
    let lamps = Lamps::start(home.clone(), documents).await.expect("lamps");
    home.attach(lamps.clone());
    let view = view(lamps.clone(), Path::new("web"));
    (portal, lamps, view)
}

async fn answer(view: &Router, caller: &str, request: Request<Body>) -> (StatusCode, Value) {
    let (mut parts, body) = request.into_parts();
    let caller = caller.parse().expect("header");
    parts.headers.insert(Caller::HEADER, caller);
    let request = Request::from_parts(parts, body);
    let answer = view.clone().oneshot(request).await.expect("answer");
    let status = answer.status();
    let body = answer.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&body).unwrap_or_default())
}

async fn list(view: &Router, caller: &str) -> Value {
    let request = Request::get("/api/lamps").body(Body::empty());
    answer(view, caller, request.expect("request")).await.1
}

async fn write(view: &Router, caller: &str, path: &str, value: Value) -> StatusCode {
    let request = Request::post(format!("/api/lamps/{path}"))
        .header("content-type", "application/json")
        .body(Body::from(value.to_string()));
    answer(view, caller, request.expect("request")).await.0
}

#[test]
fn the_manifest_names_this_version() {
    let manifest = Manifest::parse(include_str!("../open-home.json")).expect("manifest");
    assert_eq!(manifest.id.to_string(), MODEL.app);
    assert_eq!(manifest.version, MODEL.version);
}

#[tokio::test]
async fn the_portal_switches_a_lamp_and_the_page_shows_it() {
    let (portal, lamps, view) = start().await;
    let mut changes = lamps.changes();
    portal
        .act(&Act::write("desk", "on", true))
        .await
        .expect("act");
    portal.settle().await.expect("settle");
    assert_eq!(changes.recv().await.expect("change"), "desk");
    assert_eq!(list(&view, ALA).await[0]["lamp"]["on"], true);
    let desk = portal.things().into_iter().find(|thing| thing.id == "desk");
    assert_eq!(desk.expect("desk").values["on"], true);
}

#[tokio::test]
async fn a_lamp_that_is_not_there_is_an_error() {
    let (portal, ..) = start().await;
    assert!(portal.act(&Act::write("attic", "on", true)).await.is_err());
}

#[tokio::test]
async fn everybody_gets_only_what_they_may() {
    let (_portal, _, view) = start().await;
    assert_eq!(list(&view, ALA).await.as_array().expect("lamps").len(), 2);
    let seen = list(&view, JAN).await;
    assert_eq!(seen.as_array().expect("lamps").len(), 1);
    assert_eq!(seen[0]["mayChange"], false);
    let status = write(&view, JAN, "desk/on", json!(true)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(
        write(&view, ALA, "desk/on", json!(true)).await,
        StatusCode::OK
    );
    let status = write(&view, ALA, "desk/smell", json!(1)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_backup_brings_the_lamps_back() {
    let (portal, _, view) = start().await;
    write(&view, ALA, "ceiling/brightness", json!(30)).await;
    let backup = Archive::make(portal.documents(), MODEL.app, MODEL.version).await;

    let (portal, _, view) = start().await;
    portal
        .import(&backup.expect("backup"))
        .await
        .expect("import");
    portal.settle().await.expect("settle");
    assert_eq!(list(&view, ALA).await[1]["lamp"]["brightness"], 30.0);
}
