use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use open_home_plugin::documents::{Documents, DocumentsError, Model};
use open_home_plugin::protocol::{Act, Action, Failure, FailureCode, Kind, Property, Thing};
use open_home_plugin::{App, Home, StartError};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::{Mutex, broadcast};

/// The plugin and the schema of its documents. A step is added when the form of a document changes.
pub const MODEL: Model = Model {
    app: "open-lamps",
    version: env!("CARGO_PKG_VERSION"),
    steps: &[],
};

/// Id, title and area of every lamp.
pub const LAMPS: [(&str, &str, &str); 2] = [
    ("desk", "Desk lamp", "Study"),
    ("ceiling", "Ceiling", "Kitchen"),
];

const COLLECTION: &str = "lamps";
const CHANGES_KEPT: usize = 64;
const DIMMEST: f64 = 1.0;

/// What is kept about a lamp.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lamp {
    pub on: bool,
    pub brightness: f64,
}

impl Default for Lamp {
    fn default() -> Self {
        Self {
            on: false,
            brightness: 60.0,
        }
    }
}

/// The lamps of this plugin, and the home that was told about them.
pub struct Lamps {
    home: Home,
    documents: Arc<dyn Documents>,
    known: Mutex<BTreeMap<String, Lamp>>,
    changes: broadcast::Sender<String>,
}

impl std::fmt::Debug for Lamps {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Lamps").finish_non_exhaustive()
    }
}

impl Lamps {
    /// Reads what was kept and shows every lamp to the home.
    pub async fn start(home: Home, documents: Arc<dyn Documents>) -> Result<Arc<Self>, StartError> {
        let lamps = Arc::new(Self {
            home,
            documents,
            known: Mutex::default(),
            changes: broadcast::channel(CHANGES_KEPT).0,
        });
        lamps.refresh().await?;
        Ok(lamps)
    }

    /// Every lamp with its id.
    pub async fn all(&self) -> BTreeMap<String, Lamp> {
        self.known.lock().await.clone()
    }

    /// The id of a lamp, each time one changes.
    pub fn changes(&self) -> broadcast::Receiver<String> {
        self.changes.subscribe()
    }

    /// Changes one property, keeps it and tells the home. Access was checked before.
    pub async fn write(&self, id: &str, property: &str, value: Value) -> Result<(), Failure> {
        let mut known = self.known.lock().await;
        let mut lamp = known.get(id).cloned().ok_or_else(|| missing("lamp"))?;
        match (property, &value) {
            ("on", Value::Bool(on)) => lamp.on = *on,
            ("brightness", Value::Number(level)) => {
                lamp.brightness = level.as_f64().unwrap_or(DIMMEST).clamp(DIMMEST, 100.0);
            }
            _ => return Err(missing("property")),
        }
        let kept = serde_json::to_value(&lamp).map_err(Failure::failed)?;
        let kept = self.documents.put(COLLECTION, id, kept).await;
        kept.map_err(Failure::failed)?;
        known.insert(id.to_owned(), lamp);
        let lit = lit(&known);
        drop(known);
        self.home
            .set(id, [(property.to_owned(), value)].into())
            .await?;
        self.home.measure("lamps_on", lit).await?;
        let _ = self.changes.send(id.to_owned());
        Ok(())
    }

    async fn refresh(&self) -> Result<(), StartError> {
        let mut known = self.known.lock().await;
        for (id, title, area) in LAMPS {
            let kept = self.documents.get(COLLECTION, id).await?;
            let kept = kept.map(serde_json::from_value).transpose();
            let lamp: Lamp = kept
                .map_err(|error| DocumentsError::Database(error.to_string()))?
                .unwrap_or_default();
            self.home.put(&describe(id, title, area, &lamp)).await?;
            known.insert(id.to_owned(), lamp);
            let _ = self.changes.send(id.to_owned());
        }
        self.home.measure("lamps_on", lit(&known)).await?;
        Ok(())
    }
}

/// A lamp in the words of the home. The portal draws its controls and its widgets from this.
fn describe(id: &str, title: &str, area: &str, lamp: &Lamp) -> Thing {
    let brightness = Property::level(DIMMEST).titled("Brightness").writable();
    Thing::new(id, title)
        .area(area)
        .is(Kind::LIGHT)
        .view(format!("/?lamp={id}"))
        .property("on", Property::on_off().writable(), json!(lamp.on))
        .property("brightness", brightness, json!(lamp.brightness))
}

fn lit(lamps: &BTreeMap<String, Lamp>) -> f64 {
    let lit = lamps.values().filter(|lamp| lamp.on).count();
    u32::try_from(lit).unwrap_or(u32::MAX).into()
}

fn missing(what: &str) -> Failure {
    Failure::new(FailureCode::NotFound, format!("there is no such {what}"))
}

#[async_trait]
impl App for Lamps {
    async fn act(&self, act: Act) -> Result<Value, Failure> {
        let Action::Write { property, value } = act.action else {
            return Err(missing("action"));
        };
        self.write(&act.thing, &property, value).await?;
        Ok(Value::Null)
    }

    /// The documents came from a backup, so all of them are read again.
    async fn reload(&self) {
        if let Err(error) = self.refresh().await {
            tracing::warn!(%error, "the lamps were not shown again");
        }
    }
}
