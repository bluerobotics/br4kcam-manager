//! `/cockpit/ws`: the cameras' state as Cockpit data-lake variables. Offered to Cockpit in
//! [`cockpit_extras.json`](super::cockpit); once the operator accepts it, Cockpit turns every
//! leaf of each JSON message into a variable named by its path, e.g.
//! `external/4k-cam/<camera uuid>/lens/focus`. `api/snapshots/cockpit_variables.snap` lists
//! them all. With `?live=true`, each online camera is also asked once a second what its image
//! pipeline is using now, which the PRO state shows as it does on the PRO API.
//!
//! Cockpit makes the variable id from each key with `machinizeString` (lowercase, and every
//! character outside `a-z`, `0-9` and `-` becomes `-`), and shows the key as the name. So every
//! key is already in that form, in kebab case, and the name matches the id.
//!
//! Cockpit types a variable by its first value and keeps the last value it got. So each field
//! keeps one JSON type, and a field that stops applying (the shutter while auto exposure picks
//! it, say) is left out and keeps its last value: `exposure/mode` and `white_balance/mode` tell
//! which apply.

use std::{collections::HashMap, time::Duration};

use axum::{
    extract::{
        Query, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::Response,
};
use br4kcam_api::{
    AutopilotHealth, CameraConnectivity, LuaScriptStatus, McmHealth, SystemHealth,
    pro::{ExposureMode, ExposureWarning, MaxIso, ProState, WhiteBalance},
};
use futures::{StreamExt, stream::SplitSink};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::{broadcast::error::RecvError, mpsc};
use tracing::*;
use uuid::Uuid;

use super::{
    pro,
    ws::{self, ConnectionGuard, Keepalive, SendFailure},
};
use crate::web::{
    self, camera_state, camera_ui, connectivity,
    ws_connections::{self, ConnectionId},
};

/// First segment of every variable, under Cockpit's own `external/`.
const ROOT: &str = "4k-cam";
const LIVE_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Deserialize)]
pub struct Params {
    /// Also send what each camera's image pipeline is using now.
    #[serde(default)]
    live: bool,
}

/// One camera's variables.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
struct CameraVariables {
    connectivity: CameraConnectivity,
    /// False while MCM cannot keep the camera's video stream up.
    stream_ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    exposure: Option<Exposure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    white_balance: Option<WhiteBalance>,
    /// The camera's estimate of the light's color temperature in kelvin, in every white
    /// balance mode. Only with `?live=true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    color_temperature: Option<u32>,
    lens: Lens,
}

/// The exposure settings, in the units of the PRO API.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
struct Exposure {
    mode: ExposureMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    shutter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    iso: Option<u32>,
    /// The ISO, or `"full"`: a string either way, as Cockpit keeps a variable to one type.
    #[serde(skip_serializing_if = "Option::is_none")]
    max_iso: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_shutter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    compensation: Option<f32>,
    /// Why auto exposure cannot reach its brightness target: `"none"`, `"too_dark"` or
    /// `"too_bright"`, always set so it never keeps a stale value. Only with `?live=true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    warning: Option<&'static str>,
}

/// Lens positions in the units of the PRO API, each left out when not set up.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
struct Lens {
    #[serde(skip_serializing_if = "Option::is_none")]
    focus: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    zoom: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tilt: Option<f32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
struct SystemVariables {
    mcm: McmHealth,
    autopilot: AutopilotHealth,
    lua_script: LuaScriptStatus,
    lua_scripting_disabled: bool,
    cameras_discovered: usize,
    /// Cameras this install has set up that MCM is not listing.
    cameras_missing: usize,
    /// True when autopilot parameters no longer match the saved camera setup.
    parameters_drifted: bool,
}

/// Work done off the connection loop, ready to send.
enum Fetched {
    /// The camera's snapshot is cached.
    Camera(Uuid),
    /// What the camera's image pipeline reports, by field name.
    Isp(Uuid, HashMap<String, i64>),
}

/// Upgrade an HTTP connection to the Cockpit data-lake feed.
#[instrument(level = "debug")]
pub async fn websocket_handler(ws: WebSocketUpgrade, Query(params): Query<Params>) -> Response {
    ws.on_upgrade(move |socket| connection(socket, params.live))
}

#[instrument(level = "debug", skip_all, fields(connection_id = tracing::field::Empty, live))]
async fn connection(socket: WebSocket, live: bool) {
    let connection_id = ws_connections::register();
    Span::current().record("connection_id", connection_id);
    let _guard = ConnectionGuard(connection_id);
    let (sender, mut receiver) = socket.split();
    let mut publisher = Publisher {
        sender,
        connection_id,
        sent: HashMap::new(),
        isp: HashMap::new(),
    };
    let mut cameras_receiver = mcm_client::subscribe_cameras();
    let mut state_receiver = camera_state::subscribe_state();
    let mut health_receiver = connectivity::subscribe();
    // Bounded by the cameras one connection may subscribe to, plus a live reading each.
    let (fetched_tx, mut fetched_rx) = mpsc::channel::<Fetched>(32);
    let mut keepalive = Keepalive::new().await;

    if live {
        tokio::spawn(poll_live(connection_id, fetched_tx.clone()).instrument(Span::current()));
    }
    subscribe_cameras(connection_id, &fetched_tx).await;
    if publisher.system().await.is_err() || publisher.cameras().await.is_err() {
        return;
    }

    loop {
        let sent = tokio::select! {
            _ = web::wait_shutdown() => {
                ws::close(&mut publisher.sender).await;
                break;
            }
            message = receiver.next() => match message {
                Some(Ok(Message::Pong(_))) => {
                    keepalive.pong();
                    Ok(())
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                // Cockpit sends nothing else this needs.
                Some(Ok(_)) => Ok(()),
            },
            cameras = cameras_receiver.recv() => match cameras {
                Ok(()) | Err(RecvError::Lagged(_)) => {
                    subscribe_cameras(connection_id, &fetched_tx).await;
                    Ok(())
                }
                Err(RecvError::Closed) => break,
            },
            state = state_receiver.recv() => match state {
                Ok(event) if camera_state::connection_subscribed(connection_id, event.camera_uuid) => {
                    publisher.camera(event.camera_uuid).await
                }
                Ok(_) => Ok(()),
                Err(RecvError::Lagged(samples)) => {
                    camera_state::record_state_events_lagged(samples);
                    // The cache is ahead of the missed events, so it catches up.
                    publisher.cameras().await
                }
                Err(RecvError::Closed) => break,
            },
            health = health_receiver.recv() => match health {
                Ok(()) | Err(RecvError::Lagged(_)) => publisher.system().await,
                Err(RecvError::Closed) => break,
            },
            Some(fetched) = fetched_rx.recv() => match fetched {
                Fetched::Camera(camera_uuid) => publisher.camera(camera_uuid).await,
                Fetched::Isp(camera_uuid, info) => publisher.isp(camera_uuid, info).await,
            },
            beat = keepalive.next() => keepalive.handle(beat, &mut publisher.sender, connection_id).await,
        };
        if sent.is_err() {
            break;
        }
    }
}

/// Subscribes to every camera MCM lists that this connection has not yet, and has their
/// snapshot fetched so their variables are complete from the start.
async fn subscribe_cameras(connection_id: ConnectionId, fetched_tx: &mpsc::Sender<Fetched>) {
    for camera_uuid in mcm_client::cameras().await.into_keys() {
        if camera_state::connection_subscribed(connection_id, camera_uuid) {
            continue;
        }
        if !camera_state::subscribe(connection_id, camera_uuid) {
            warn!(%connection_id, %camera_uuid, "Cockpit WebSocket is at the camera cap");
            continue;
        }
        let fetched_tx = fetched_tx.clone();
        tokio::spawn(
            async move {
                camera_state::snapshot(camera_uuid).await;
                // Closed once the connection is gone, with nothing left to tell.
                let _ = fetched_tx.send(Fetched::Camera(camera_uuid)).await;
            }
            .instrument(Span::current()),
        );
    }
}

/// Reads every online camera's image pipeline each [`LIVE_INTERVAL`], until the connection
/// is gone. The cameras are read at the same time, and a read that takes longer than the
/// interval is dropped, so one slow camera delays no other.
async fn poll_live(connection_id: ConnectionId, fetched_tx: mpsc::Sender<Fetched>) {
    let mut interval = tokio::time::interval(LIVE_INTERVAL);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    while !fetched_tx.is_closed() {
        interval.tick().await;
        let reads = camera_state::connection_cameras(connection_id)
            .into_iter()
            .filter(|&camera_uuid| {
                camera_ui::get(camera_uuid).connectivity == CameraConnectivity::Online
            })
            .map(|camera_uuid| async move {
                let info = tokio::time::timeout(LIVE_INTERVAL, pro::isp_readings(camera_uuid))
                    .await
                    .ok()?
                    .ok()?;
                Some(Fetched::Isp(camera_uuid, info))
            });
        for fetched in futures::future::join_all(reads).await.into_iter().flatten() {
            if fetched_tx.send(fetched).await.is_err() {
                return;
            }
        }
    }
}

struct Publisher {
    sender: SplitSink<WebSocket, Message>,
    connection_id: ConnectionId,
    /// Last message sent under each key, so only changes go out.
    sent: HashMap<String, Value>,
    /// Last image pipeline reading of each camera, with `?live=true`.
    isp: HashMap<Uuid, HashMap<String, i64>>,
}

impl Publisher {
    async fn publish(&mut self, key: String, message: Value) -> Result<(), SendFailure> {
        if self.sent.get(&key) == Some(&message) {
            return Ok(());
        }
        ws::send_text(&mut self.sender, self.connection_id, message.to_string()).await?;
        self.sent.insert(key, message);
        Ok(())
    }

    async fn camera(&mut self, camera_uuid: Uuid) -> Result<(), SendFailure> {
        let ui = camera_ui::get(camera_uuid);
        let variables = camera_variables(
            ui.connectivity,
            ui.stream_error.is_none(),
            pro::cached_state(
                &camera_state::cached_state_event(camera_uuid),
                self.isp.get(&camera_uuid),
            )
            .as_ref(),
            self.isp.contains_key(&camera_uuid),
        );
        self.publish(
            camera_uuid.to_string(),
            camera_message(camera_uuid, &variables),
        )
        .await
    }

    async fn cameras(&mut self) -> Result<(), SendFailure> {
        for camera_uuid in camera_state::connection_cameras(self.connection_id) {
            self.camera(camera_uuid).await?;
        }
        Ok(())
    }

    async fn isp(
        &mut self,
        camera_uuid: Uuid,
        info: HashMap<String, i64>,
    ) -> Result<(), SendFailure> {
        self.isp.insert(camera_uuid, info);
        self.camera(camera_uuid).await
    }

    async fn system(&mut self) -> Result<(), SendFailure> {
        let health = connectivity::system_health().await;
        self.publish(
            "system".to_string(),
            system_message(&system_variables(&health)),
        )
        .await
    }
}

fn camera_message(camera_uuid: Uuid, variables: &CameraVariables) -> Value {
    json!({ ROOT: { camera_uuid.to_string(): variables } })
}

fn system_message(variables: &SystemVariables) -> Value {
    json!({ ROOT: { "system": variables } })
}

fn camera_variables(
    connectivity: CameraConnectivity,
    stream_ok: bool,
    state: Option<&ProState>,
    live: bool,
) -> CameraVariables {
    CameraVariables {
        connectivity,
        stream_ok,
        exposure: state.map(|state| Exposure {
            mode: state.mode,
            shutter: state.shutter.clone(),
            iso: state.iso,
            max_iso: state.max_iso.map(|max_iso| match max_iso {
                MaxIso::Iso(iso) => iso.to_string(),
                MaxIso::Full(_) => "full".to_string(),
            }),
            max_shutter: state.max_shutter.clone(),
            compensation: state.exposure_compensation,
            warning: live.then_some(match state.exposure_warning {
                None => "none",
                Some(ExposureWarning::TooDark) => "too_dark",
                Some(ExposureWarning::TooBright) => "too_bright",
            }),
        }),
        white_balance: state.map(|state| state.white_balance),
        color_temperature: state.and_then(|state| state.color_temperature),
        lens: Lens {
            focus: state.and_then(|state| state.focus),
            zoom: state.and_then(|state| state.zoom),
            tilt: state.and_then(|state| state.tilt),
        },
    }
}

fn system_variables(health: &SystemHealth) -> SystemVariables {
    SystemVariables {
        mcm: health.mcm,
        autopilot: health.autopilot,
        lua_script: health.lua_script,
        lua_scripting_disabled: health.lua_scripting_disabled,
        cameras_discovered: health.cameras_discovered,
        cameras_missing: health.expected_missing.len(),
        parameters_drifted: health
            .parameter_drifts
            .as_ref()
            .is_some_and(|drifts| !drifts.is_empty()),
    }
}

#[cfg(test)]
mod tests {
    use br4kcam_api::pro::WhiteBalanceScene;

    use super::*;

    /// Cockpit's `machinizeString`, which it applies to every key to make the variable id.
    fn machinize(key: &str) -> String {
        let mut out = String::new();
        for character in key.to_lowercase().trim().chars() {
            let character = if character.is_ascii_alphanumeric() || character == '-' {
                character
            } else {
                '-'
            };
            if character != '-' || !out.ends_with('-') {
                out.push(character);
            }
        }
        out.trim_matches('-').to_string()
    }

    /// Cockpit's variables for `message`: `external/` and the path of each leaf, as
    /// `generic-websocket.ts` names them, with the type Cockpit gives it. Panics on a key that
    /// Cockpit would change, as the name shown would then differ from the id.
    fn variables(message: &Value) -> Vec<String> {
        fn walk(value: &Value, path: String, out: &mut Vec<String>) {
            match value {
                Value::Object(object) => object.iter().for_each(|(key, value)| {
                    assert_eq!(machinize(key), *key, "{path}/{key} is not a Cockpit id");
                    walk(value, format!("{path}/{key}"), out)
                }),
                Value::String(_) => out.push(format!("{path}: string")),
                Value::Number(_) => out.push(format!("{path}: number")),
                Value::Bool(_) => out.push(format!("{path}: boolean")),
                Value::Null | Value::Array(_) => panic!("{path} is not a Cockpit variable"),
            }
        }
        let mut out = vec![];
        walk(message, "external".to_string(), &mut out);
        out
    }

    /// The names are what operators bind widgets and actions to: renaming one breaks them.
    #[test]
    fn cockpit_variables() {
        let camera_uuid = Uuid::nil();
        let state = ProState {
            mode: ExposureMode::Shutter,
            shutter: Some("1/250".to_string()),
            iso: Some(800),
            max_iso: Some(MaxIso::Iso(6400)),
            max_shutter: Some("1/30".to_string()),
            exposure_compensation: Some(0.0),
            exposure_warning: None,
            color_temperature: None,
            white_balance: WhiteBalance::Temperature {
                kelvin: Some(5600),
                scene: Some(WhiteBalanceScene::BlueWater),
            },
            focus: Some(50.0),
            zoom: Some(1.5),
            tilt: Some(-10.0),
        };
        let health = SystemHealth {
            parameter_drifts: Some(vec![]),
            ..Default::default()
        };

        let scene = Some(WhiteBalanceScene::BlueWater);
        // Each white balance mode sends other variables, so all of them are in the snapshot.
        let white_balances = [
            WhiteBalance::Auto { scene },
            WhiteBalance::Manual {
                red: Some(100),
                green: Some(120),
                blue: Some(140),
                scene,
            },
            WhiteBalance::Temperature {
                kelvin: Some(5600),
                scene,
            },
        ];
        let mut all = white_balances
            .into_iter()
            .map(|white_balance| {
                let state = ProState {
                    white_balance,
                    ..state.clone()
                };
                camera_message(
                    camera_uuid,
                    &camera_variables(CameraConnectivity::Online, true, Some(&state), false),
                )
            })
            .chain([
                // With the image pipeline's readings, as with `?live=true`.
                camera_message(
                    camera_uuid,
                    &camera_variables(
                        CameraConnectivity::Online,
                        true,
                        Some(&ProState {
                            exposure_warning: Some(ExposureWarning::TooDark),
                            color_temperature: Some(5847),
                            ..state.clone()
                        }),
                        true,
                    ),
                ),
                system_message(&system_variables(&health)),
            ])
            .flat_map(|message| variables(&message))
            .collect::<Vec<_>>();
        all.sort();
        all.dedup();

        insta::with_settings!({
            snapshot_path => "../../../../../../../api/snapshots",
            prepend_module_to_snapshot => false,
        }, {
            insta::assert_snapshot!("cockpit_variables", all.join("\n"));
        });
    }

    #[test]
    fn camera_without_a_cached_state_still_tells_its_connectivity() {
        let message = camera_message(
            Uuid::nil(),
            &camera_variables(CameraConnectivity::Unreachable, false, None, false),
        );
        assert_eq!(
            variables(&message),
            [
                "external/4k-cam/00000000-0000-0000-0000-000000000000/connectivity: string",
                "external/4k-cam/00000000-0000-0000-0000-000000000000/stream-ok: boolean",
            ]
        );
    }
}
