use crate::{AppState, automation, profiles, series, settings, tmdb};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateRequest {
    pub media_type: String,
    pub tmdb_id: i64,
    pub quality_profile_id: Option<i64>,
    pub client_request_id: Option<String>,
    pub client_name: Option<String>,
    pub monitored: Option<bool>,
    pub monitor_mode: Option<String>,
    pub requested_seasons: Option<Vec<i32>>,
    pub monitor_future_seasons: Option<bool>,
    pub requested_by: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct MediaRequestRow {
    pub id: i64,
    pub media_type: String,
    pub tmdb_id: i64,
    pub media_id: Option<i64>,
    pub quality_profile_id: Option<i64>,
    pub client_request_id: Option<String>,
    pub client_name: Option<String>,
    pub monitored: bool,
    pub monitor_mode: Option<String>,
    pub requested_seasons: Option<String>,
    pub monitor_future_seasons: bool,
    pub requested_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct MediaRequestView {
    #[serde(flatten)]
    pub request: MediaRequestRow,
    pub status: String,
    pub title: Option<String>,
    pub availability_status: Option<String>,
    pub seasons: Vec<series::SeasonAvailability>,
}

#[derive(Debug, Serialize)]
pub struct PublicStatus {
    pub inventory_sync: serde_json::Value,
    pub status: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Deserialize)]
struct TmdbMovieDetails {
    id: i64,
    title: String,
    #[serde(default)]
    original_title: String,
    #[serde(default)]
    overview: String,
    release_date: Option<String>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
}
#[derive(Debug, Deserialize)]
struct TmdbSeriesDetails {
    id: i64,
    name: String,
    #[serde(default)]
    original_name: String,
    #[serde(default)]
    overview: String,
    first_air_date: Option<String>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
}

pub async fn status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<PublicStatus>, (StatusCode, String)> {
    authorize(&state, &headers).await?;
    Ok(Json(PublicStatus {
        inventory_sync: serde_json::json!({
            "protocol":1,
            "revision":sqlx::query_scalar::<_,String>("SELECT revision FROM inventory_sync_state WHERE id=1").fetch_optional(&state.db).await.map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR,"Inventory state unavailable".into()))?,
            "check_hours":crate::settings::get_value(&state.db,"library.inventory_check_hours").await.ok().flatten().and_then(|v|v.parse::<u64>().ok()).unwrap_or(1).clamp(1,168),
            "full_days":crate::settings::get_value(&state.db,"library.inventory_full_days").await.ok().flatten().and_then(|v|v.parse::<u64>().ok()).unwrap_or(7).clamp(1,365)
        }),
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    }))
}

pub async fn create_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateRequest>,
) -> Result<(StatusCode, Json<MediaRequestView>), (StatusCode, String)> {
    authorize(&state, &headers).await?;
    let view = create_request_internal(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

/// Profiles are deliberately exposed through the authenticated public API so native
/// clients can offer Oberiz's real choices without depending on its internal UI API.
pub async fn list_quality_profiles(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<profiles::QualityProfile>>, (StatusCode, String)> {
    authorize(&state, &headers).await?;
    let mut items = profiles::list_profiles_internal(&state.db, "movie").await?;
    items.extend(profiles::list_profiles_internal(&state.db, "series").await?);
    Ok(Json(
        items
            .into_iter()
            .filter(|profile| profile.enabled)
            .collect(),
    ))
}

pub(crate) async fn create_request_internal(
    state: &AppState,
    payload: CreateRequest,
) -> Result<MediaRequestView, (StatusCode, String)> {
    if !matches!(payload.media_type.as_str(), "movie" | "series") {
        return Err((
            StatusCode::BAD_REQUEST,
            "media_type debe ser movie o series".into(),
        ));
    }
    let client_name = payload
        .client_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let client_request_id = payload
        .client_request_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let (Some(client_name), Some(client_request_id)) = (client_name, client_request_id)
        && let Some((id,media_type,media_id))=sqlx::query_as::<_,(i64,String,Option<i64>)>("SELECT id,media_type,media_id FROM media_requests WHERE client_name=? AND client_request_id=? ORDER BY id DESC LIMIT 1")
            .bind(client_name).bind(client_request_id).fetch_optional(&state.db).await.map_err(internal)? {
            // A manual deletion of a movie/series must not make the client idempotency key permanent.
            // Discard only an orphaned request; healthy retries still return the original request.
            let exists=match media_id {
                None=>true,
                Some(media_id) if media_type=="movie"=>sqlx::query_scalar::<_,i64>("SELECT COUNT(*) FROM movies WHERE id=?").bind(media_id).fetch_one(&state.db).await.map_err(internal)? > 0,
                Some(media_id)=>sqlx::query_scalar::<_,i64>("SELECT COUNT(*) FROM series WHERE id=?").bind(media_id).fetch_one(&state.db).await.map_err(internal)? > 0,
            };
            // A Cinetta series can be extended later (for example T1 is already in the
            // library and the user asks for T2). Replace only its remote request so the
            // current season selection is applied again; movies and ordinary retries stay
            // fully idempotent.
            if exists && !(payload.media_type=="series" && payload.requested_seasons.is_some()) { return load_view(state,id).await; }
            // Deleting the old row here, before ensure_series's TMDB refresh
            // even runs, used to mean a network failure partway through left
            // the client's request gone with nothing to replace it — not an
            // idempotent extend, just data loss. The row is now left alone;
            // the INSERT below upserts onto it (same id preserved) only
            // once every step up to that point has actually succeeded.
        }
    let monitored = payload.monitored.unwrap_or(true);
    // An absent field and a client that explicitly sent an empty/all-invalid
    // list used to collapse to the same thing (None) here, and the absent
    // case's "no seasons specified" meaning — fall through to monitor_mode,
    // defaulting to "all" — then silently applied to the explicit case too.
    // A client that meant "none of these seasons" (or sent a typo'd/zeroed
    // list) could end up monitoring, and automation searching for, the
    // entire backlog instead of being told the request was invalid.
    if let Some(seasons) = payload.requested_seasons.as_ref()
        && !seasons.is_empty()
        && !seasons.iter().any(|season| *season > 0)
    {
        return Err((
            StatusCode::BAD_REQUEST,
            "requested_seasons no contiene ningún número de temporada válido (>0)".into(),
        ));
    }
    let requested_seasons = payload
        .requested_seasons
        .as_ref()
        .map(|seasons| {
            seasons
                .iter()
                .copied()
                .filter(|season| *season > 0)
                .collect::<Vec<_>>()
        })
        .filter(|seasons| !seasons.is_empty());
    let monitor_future_seasons = payload.monitor_future_seasons.unwrap_or(false);
    let monitor_mode = if payload.media_type == "series" && requested_seasons.is_some() {
        if monitor_future_seasons {
            "future"
        } else {
            "none"
        }
    } else if payload.media_type == "series" {
        // Validated here too, not only on the internal series API: an
        // unrecognized mode reaching apply_monitor_mode_internal's fallback
        // arm there is treated as "all" — monitor and search for every
        // episode — rather than rejected, so a typo must be caught before
        // it gets that far.
        match payload.monitor_mode.as_deref() {
            Some(mode) => series::validate_monitor_mode(mode)?,
            None => "all",
        }
    } else {
        payload.monitor_mode.as_deref().unwrap_or("all")
    };
    let (media_id, media_created) = if payload.media_type == "movie" {
        ensure_movie(
            state,
            payload.tmdb_id,
            payload.quality_profile_id,
            monitored,
        )
        .await?
    } else {
        ensure_series(
            state,
            payload.tmdb_id,
            payload.quality_profile_id,
            monitored,
            monitor_mode,
            requested_seasons.as_deref(),
            monitor_future_seasons,
        )
        .await?
    };
    let requested_seasons_json = requested_seasons
        .map(|seasons| serde_json::to_string(&seasons))
        .transpose()
        .map_err(internal)?;
    // An upsert, not a plain INSERT: when client_name/client_request_id
    // match an existing row (via the UNIQUE index from migration 0018 —
    // NULLs never match each other, so requests without an idempotency key
    // always insert fresh), this updates that row in place instead of
    // requiring a separate DELETE beforehand. Same id preserved across an
    // "extend seasons" request, and no window where the old row is gone but
    // the new one doesn't exist yet.
    let insert_result = sqlx::query_scalar::<_,i64>(r#"
        INSERT INTO media_requests(media_type,tmdb_id,media_id,quality_profile_id,client_request_id,client_name,monitored,monitor_mode,requested_seasons,monitor_future_seasons,requested_by,media_created)
        VALUES(?,?,?,?,?,?,?,?,?,?,?,?)
        ON CONFLICT(client_name,client_request_id) DO UPDATE SET
          media_type=excluded.media_type,tmdb_id=excluded.tmdb_id,media_id=excluded.media_id,
          quality_profile_id=excluded.quality_profile_id,monitored=excluded.monitored,
          monitor_mode=excluded.monitor_mode,requested_seasons=excluded.requested_seasons,
          monitor_future_seasons=excluded.monitor_future_seasons,requested_by=excluded.requested_by,
          media_created=CASE WHEN media_requests.media_id IS excluded.media_id THEN max(media_requests.media_created,excluded.media_created) ELSE excluded.media_created END,
          updated_at=CURRENT_TIMESTAMP
        RETURNING id
    "#).bind(&payload.media_type).bind(payload.tmdb_id).bind(media_id).bind(payload.quality_profile_id)
        .bind(client_request_id).bind(client_name).bind(monitored).bind(monitor_mode).bind(requested_seasons_json).bind(monitor_future_seasons).bind(&payload.requested_by).bind(media_created)
        .fetch_one(&state.db).await;
    let id = match insert_result {
        Ok(id) => id,
        Err(error) => {
            // A third request can still race both of these: it inserts
            // between this one's ON CONFLICT check and its own commit. The
            // UNIQUE index rejects that one outright rather than letting a
            // duplicate through, and returning the winner it describes —
            // rather than erroring — keeps a genuine race idempotent too,
            // not just sequential retries.
            let is_duplicate_key = client_name.is_some()
                && client_request_id.is_some()
                && error
                    .as_database_error()
                    .is_some_and(|e| e.is_unique_violation());
            if !is_duplicate_key {
                return Err(internal(error));
            }
            sqlx::query_scalar::<_, i64>(
                "SELECT id FROM media_requests WHERE client_name=? AND client_request_id=? ORDER BY id DESC LIMIT 1",
            )
            .bind(client_name)
            .bind(client_request_id)
            .fetch_one(&state.db)
            .await
            .map_err(internal)?
        }
    };

    let bg = state.clone();
    let media_type = payload.media_type.clone();
    tokio::spawn(async move {
        let _ = automation::run_media_cycle(&bg, &media_type, media_id).await;
    });
    load_view(state, id).await
}

pub async fn list_requests(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<MediaRequestView>>, (StatusCode, String)> {
    authorize(&state, &headers).await?;
    let rows=sqlx::query_as::<_,MediaRequestRow>(r#"
        SELECT id,media_type,tmdb_id,media_id,quality_profile_id,client_request_id,client_name,monitored,monitor_mode,requested_seasons,monitor_future_seasons,requested_by,created_at,updated_at
        FROM media_requests ORDER BY id DESC LIMIT 250
    "#).fetch_all(&state.db).await.map_err(internal)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(to_view(&state, row).await?);
    }
    Ok(Json(out))
}

pub async fn get_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<MediaRequestView>, (StatusCode, String)> {
    authorize(&state, &headers).await?;
    Ok(Json(load_view(&state, id).await?))
}

/// `DELETE /api/v1/requests/{id}`: a client (Atlariz) cancels a request it made.
///
/// Only what the request itself added is undone, and only when no other request needs the same title:
/// - downloads still in progress for it are removed from qBittorrent together with their partial data;
/// - the movie/series stops being searched; if nothing of it was imported yet it is removed from Oberiz,
///   otherwise it stays (with its files) but unmonitored.
///
/// Never touched: files already imported into the library, finished or seeding downloads, a title that
/// already existed in Oberiz before the request (`media_created=0`) and titles other requests still use.
/// If qBittorrent cannot remove a download, nothing is changed and the error is returned (the client retries).
pub async fn delete_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    authorize(&state, &headers).await?;
    Ok(Json(cancel_request_internal(&state, id).await?))
}

pub(crate) async fn cancel_request_internal(
    state: &AppState,
    id: i64,
) -> Result<serde_json::Value, (StatusCode, String)> {
    let row = sqlx::query_as::<_, (String, Option<i64>, bool)>(
        "SELECT media_type,media_id,media_created FROM media_requests WHERE id=?",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .map_err(internal)?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Petición no encontrada".into()))?;
    let (media_type, media_id, media_created) = row;
    let others = match media_id {
        Some(media_id) => sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM media_requests WHERE media_type=? AND media_id=? AND id<>?",
        )
        .bind(&media_type)
        .bind(media_id)
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(internal)?,
        None => 0,
    };
    let table = if media_type == "movie" {
        "movies"
    } else {
        "series"
    };
    let title = match media_id {
        Some(media_id) => sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(format!(
            "SELECT {} FROM {table} WHERE id=?",
            if media_type == "movie" {
                "title"
            } else {
                "name"
            }
        )))
        .bind(media_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal)?,
        None => None,
    };
    let mut media = "kept";
    let mut cancelled = 0usize;
    if let Some(media_id) = media_id.filter(|_| media_created && others == 0) {
        // 1. Downloads still in progress (never finished, never imported): qBittorrent first; on any failure
        //    nothing else changes so the cancellation can be retried as a whole.
        let jobs = sqlx::query_as::<_, (i64, Option<String>)>("SELECT id,qb_hash FROM download_jobs WHERE media_type=? AND media_id=? AND status IN ('queued','downloading')")
            .bind(&media_type).bind(media_id).fetch_all(&state.db).await.map_err(internal)?;
        for (job, hash) in &jobs {
            if let Some(hash) = hash.as_deref().filter(|h| !h.trim().is_empty()) {
                state
                    .download_client
                    .delete_torrent(state, hash, true)
                    .await?;
            }
            sqlx::query("UPDATE download_jobs SET status='cancelled',last_error=NULL,updated_at=CURRENT_TIMESTAMP WHERE id=?")
                .bind(job).execute(&state.db).await.map_err(internal)?;
            cancelled += 1;
        }
        if cancelled > 0 {
            crate::qbittorrent::invalidate_torrent_cache(state).await;
        }
        // 2. The title: kept with its files but unmonitored, or removed when nothing of it was imported.
        let imported = if media_type == "movie" {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM media_files WHERE media_type='movie' AND media_id=? AND file_exists=1")
                .bind(media_id).fetch_one(&state.db).await.map_err(internal)?
        } else {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM series_episodes WHERE series_id=? AND has_file=1",
            )
            .bind(media_id)
            .fetch_one(&state.db)
            .await
            .map_err(internal)?
        } > 0;
        if imported {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "UPDATE {table} SET monitored=0,updated_at=CURRENT_TIMESTAMP WHERE id=?"
            )))
            .bind(media_id)
            .execute(&state.db)
            .await
            .map_err(internal)?;
            media = "unmonitored";
        } else {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "DELETE FROM {table} WHERE id=?"
            )))
            .bind(media_id)
            .execute(&state.db)
            .await
            .map_err(internal)?;
            sqlx::query("DELETE FROM automation_state WHERE media_type=? AND media_id=?")
                .bind(&media_type)
                .bind(media_id)
                .execute(&state.db)
                .await
                .map_err(internal)?;
            crate::rejections::forget_media(&state.db, &media_type, media_id).await;
            media = "removed";
        }
    }
    sqlx::query("DELETE FROM media_requests WHERE id=?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal)?;
    let detail = match media {
        "removed" => format!("Petición anulada por el cliente; título quitado de Oberiz ({cancelled} descarga(s) en curso eliminada(s))."),
        "unmonitored" => format!("Petición anulada por el cliente; título conservado con sus archivos y sin vigilar ({cancelled} descarga(s) en curso eliminada(s))."),
        _ => "Petición anulada por el cliente; el título ya existía o lo usa otra petición y no se ha tocado.".to_owned(),
    };
    crate::history::record(
        &state.db,
        "request.cancelled",
        title.as_deref().unwrap_or("Petición"),
        Some(&detail),
        "info",
    )
    .await;
    Ok(
        serde_json::json!({"id": id, "deleted": true, "media": media, "cancelled_downloads": cancelled}),
    )
}

async fn load_view(state: &AppState, id: i64) -> Result<MediaRequestView, (StatusCode, String)> {
    let row=sqlx::query_as::<_,MediaRequestRow>(r#"
        SELECT id,media_type,tmdb_id,media_id,quality_profile_id,client_request_id,client_name,monitored,monitor_mode,requested_seasons,monitor_future_seasons,requested_by,created_at,updated_at
        FROM media_requests WHERE id=?
    "#).bind(id).fetch_optional(&state.db).await.map_err(internal)?
        .ok_or_else(||(StatusCode::NOT_FOUND,"Petición no encontrada".into()))?;
    to_view(state, row).await
}

async fn to_view(
    state: &AppState,
    row: MediaRequestRow,
) -> Result<MediaRequestView, (StatusCode, String)> {
    let Some(media_id) = row.media_id else {
        return Ok(MediaRequestView {
            request: row,
            status: "pending".into(),
            title: None,
            availability_status: None,
            seasons: Vec::new(),
        });
    };
    let active=sqlx::query_scalar::<_,i64>("SELECT COUNT(*) FROM download_jobs WHERE media_type=? AND media_id=? AND status IN ('queued','downloading','completed')")
        .bind(&row.media_type).bind(media_id).fetch_one(&state.db).await.map_err(internal)?;
    if row.media_type == "movie" {
        let title = sqlx::query_scalar::<_, String>("SELECT title FROM movies WHERE id=?")
            .bind(media_id)
            .fetch_optional(&state.db)
            .await
            .map_err(internal)?;
        let available=sqlx::query_scalar::<_,i64>("SELECT COUNT(*) FROM media_files WHERE media_type='movie' AND media_id=? AND file_exists=1")
            .bind(media_id).fetch_one(&state.db).await.map_err(internal)? > 0;
        let searched = automation_has_started(state, "movie", media_id).await?;
        let status = if available {
            "available"
        } else if active > 0 {
            "downloading"
        } else if searched {
            "searching"
        } else {
            "pending"
        };
        Ok(MediaRequestView {
            request: row,
            status: status.into(),
            title,
            availability_status: Some(if available { "complete" } else { "missing" }.into()),
            seasons: Vec::new(),
        })
    } else {
        let title = sqlx::query_scalar::<_, String>("SELECT name FROM series WHERE id=?")
            .bind(media_id)
            .fetch_optional(&state.db)
            .await
            .map_err(internal)?;
        let missing=sqlx::query_scalar::<_,i64>(r#"SELECT COUNT(*) FROM series_episodes WHERE series_id=? AND monitored=1 AND has_file=0 AND (air_date IS NULL OR air_date<=date('now','localtime'))"#)
            .bind(media_id).fetch_one(&state.db).await.map_err(internal)?;
        let files = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM series_episodes WHERE series_id=? AND has_file=1",
        )
        .bind(media_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal)?;
        let searched = automation_has_started(state, "series", media_id).await?;
        // Availability checked before any active job. A seeding torrent for
        // one episode used to report the whole
        // series as "downloading" even once every requested episode had
        // already been imported, instead of "available" — acquisition
        // status and ongoing-seeding housekeeping are different things, and
        // a caller of this public API has no way to tell them apart from
        // "downloading" alone.
        let seasons = series::season_availability(state, media_id).await?;
        let availability = if files == 0 {
            "missing"
        } else if seasons.iter().any(|s| s.missing_aired_episodes > 0) {
            "partially_available"
        } else if !seasons.is_empty() && seasons.iter().all(|s| s.availability == "complete") {
            "complete"
        } else {
            "up_to_date"
        };
        let status = if missing == 0 && files > 0 && availability == "complete" {
            "available"
        } else if active > 0 {
            "downloading"
        } else if missing > 0 && searched {
            "searching"
        } else if missing > 0 {
            "pending"
        } else {
            "monitoring"
        };
        Ok(MediaRequestView {
            request: row,
            status: status.into(),
            title,
            availability_status: Some(availability.into()),
            seasons,
        })
    }
}

pub(crate) async fn authorize(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(), (StatusCode, String)> {
    let enabled = settings::get_value(&state.db, "api.enabled")
        .await
        .map_err(internal)?
        .map(|v| v == "true")
        .unwrap_or(false);
    if !enabled {
        return Err((StatusCode::FORBIDDEN, "Public API is disabled".into()));
    }
    let expected_hash = settings::get_value(&state.db, "api.key_hash")
        .await
        .map_err(internal)?
        .unwrap_or_default();
    if expected_hash.is_empty() {
        return Err((
            StatusCode::PRECONDITION_REQUIRED,
            "Public API key is not configured".into(),
        ));
    }
    let provided = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if provided.is_empty() || settings::hash_api_key(provided) != expected_hash {
        return Err((StatusCode::UNAUTHORIZED, "Invalid API key".into()));
    }
    Ok(())
}

async fn ensure_movie(
    state: &AppState,
    tmdb_id: i64,
    profile_id: Option<i64>,
    monitored: bool,
) -> Result<(i64, bool), (StatusCode, String)> {
    // Checked before either branch, not only before creating a new movie:
    // that used to let a series profile be silently applied to an existing
    // movie through this same endpoint, since the update path returned
    // before this check was ever reached.
    if let Some(id) = profile_id {
        let p = profiles::get_quality_profile_by_id(&state.db, id).await?;
        if p.media_type != "movie" {
            return Err((
                StatusCode::BAD_REQUEST,
                "Quality Profile is not for movies".into(),
            ));
        }
    }
    if let Some(id) = sqlx::query_scalar::<_, i64>("SELECT id FROM movies WHERE tmdb_id=?")
        .bind(tmdb_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal)?
    {
        sqlx::query("UPDATE movies SET monitored=?,quality_profile_id=COALESCE(?,quality_profile_id),updated_at=CURRENT_TIMESTAMP WHERE id=?")
            .bind(monitored).bind(profile_id).bind(id).execute(&state.db).await.map_err(internal)?;
        return Ok((id, false));
    }
    let credential = settings::get_value(&state.db, "tmdb.api_key")
        .await
        .map_err(internal)?
        .unwrap_or_default();
    if credential.is_empty() {
        return Err((
            StatusCode::PRECONDITION_REQUIRED,
            "TMDB no está configurado".into(),
        ));
    }
    let response = tmdb::apply_tmdb_auth(
        state
            .http
            .get(format!("https://api.themoviedb.org/3/movie/{tmdb_id}"))
            .query(&[("language", "es-ES")]),
        &credential,
    )
    .send()
    .await
    .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    if !response.status().is_success() {
        return Err((
            StatusCode::BAD_GATEWAY,
            format!("TMDB returned {}", response.status()),
        ));
    }
    let item = response
        .json::<TmdbMovieDetails>()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    let year = item
        .release_date
        .as_deref()
        .and_then(|x| x.get(0..4))
        .and_then(|x| x.parse::<i32>().ok());
    let profile_id = match profile_id {
        Some(v) => Some(v),
        None => profiles::default_profile_id(&state.db, "movie")
            .await
            .map_err(internal)?,
    };
    sqlx::query_scalar::<_,i64>(r#"
        INSERT INTO movies(tmdb_id,title,original_title,year,overview,poster_path,backdrop_path,monitored,quality_profile_id)
        VALUES(?,?,?,?,?,?,?,?,?) RETURNING id
    "#).bind(item.id).bind(item.title).bind(item.original_title).bind(year).bind(item.overview)
        .bind(item.poster_path.map(|p|format!("https://image.tmdb.org/t/p/w500{p}")))
        .bind(item.backdrop_path.map(|p|format!("https://image.tmdb.org/t/p/w1280{p}")))
        .bind(monitored).bind(profile_id).fetch_one(&state.db).await.map_err(internal)
        .map(|id| (id, true))
}

async fn ensure_series(
    state: &AppState,
    tmdb_id: i64,
    profile_id: Option<i64>,
    monitored: bool,
    monitor_mode: &str,
    requested_seasons: Option<&[i32]>,
    monitor_future_seasons: bool,
) -> Result<(i64, bool), (StatusCode, String)> {
    // Checked before either branch, not only before creating a new series:
    // see the identical comment in ensure_movie above.
    if let Some(id) = profile_id {
        let p = profiles::get_quality_profile_by_id(&state.db, id).await?;
        if p.media_type != "series" {
            return Err((
                StatusCode::BAD_REQUEST,
                "Quality Profile is not for series".into(),
            ));
        }
    }
    if let Some(id) = sqlx::query_scalar::<_, i64>("SELECT id FROM series WHERE tmdb_id=?")
        .bind(tmdb_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal)?
    {
        sqlx::query("UPDATE series SET monitored=?,quality_profile_id=COALESCE(?,quality_profile_id),monitor_mode=?,updated_at=CURRENT_TIMESTAMP WHERE id=?")
            .bind(monitored).bind(profile_id).bind(monitor_mode).bind(id).execute(&state.db).await.map_err(internal)?;
        series::refresh_series_metadata_internal(state, id).await?;
        if let Some(seasons) = requested_seasons {
            apply_requested_seasons(state, id, seasons, monitor_future_seasons).await?;
        }
        return Ok((id, false));
    }
    let credential = settings::get_value(&state.db, "tmdb.api_key")
        .await
        .map_err(internal)?
        .unwrap_or_default();
    if credential.is_empty() {
        return Err((
            StatusCode::PRECONDITION_REQUIRED,
            "TMDB no está configurado".into(),
        ));
    }
    let response = tmdb::apply_tmdb_auth(
        state
            .http
            .get(format!("https://api.themoviedb.org/3/tv/{tmdb_id}"))
            .query(&[("language", "es-ES")]),
        &credential,
    )
    .send()
    .await
    .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    if !response.status().is_success() {
        return Err((
            StatusCode::BAD_GATEWAY,
            format!("TMDB returned {}", response.status()),
        ));
    }
    let item = response
        .json::<TmdbSeriesDetails>()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    let year = item
        .first_air_date
        .as_deref()
        .and_then(|x| x.get(0..4))
        .and_then(|x| x.parse::<i32>().ok());
    let profile_id = match profile_id {
        Some(v) => Some(v),
        None => profiles::default_profile_id(&state.db, "series")
            .await
            .map_err(internal)?,
    };
    let id=sqlx::query_scalar::<_,i64>(r#"
        INSERT INTO series(tmdb_id,name,original_name,year,overview,poster_path,backdrop_path,monitored,quality_profile_id,monitor_mode)
        VALUES(?,?,?,?,?,?,?,?,?,?) RETURNING id
    "#).bind(item.id).bind(item.name).bind(item.original_name).bind(year).bind(item.overview)
        .bind(item.poster_path.map(|p|format!("https://image.tmdb.org/t/p/w500{p}")))
        .bind(item.backdrop_path.map(|p|format!("https://image.tmdb.org/t/p/w1280{p}")))
        .bind(monitored).bind(profile_id).bind(monitor_mode).fetch_one(&state.db).await.map_err(internal)?;
    series::refresh_series_metadata_internal(state, id).await?;
    if let Some(seasons) = requested_seasons {
        apply_requested_seasons(state, id, seasons, monitor_future_seasons).await?;
    }
    Ok((id, true))
}

async fn automation_has_started(
    state: &AppState,
    media_type: &str,
    media_id: i64,
) -> Result<bool, (StatusCode, String)> {
    Ok(sqlx::query_scalar::<_,i64>("SELECT COUNT(*) FROM automation_state WHERE media_type=? AND media_id=? AND last_search_at IS NOT NULL")
        .bind(media_type).bind(media_id).fetch_one(&state.db).await.map_err(internal)? > 0)
}

async fn apply_requested_seasons(
    state: &AppState,
    series_id: i64,
    seasons: &[i32],
    monitor_future: bool,
) -> Result<(), (StatusCode, String)> {
    let future_only = sqlx::query_scalar::<_, String>("SELECT monitor_mode FROM series WHERE id=?")
        .bind(series_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal)?
        == "future";
    let mut tx = state.db.begin().await.map_err(internal)?;
    sqlx::query("UPDATE series_seasons SET monitored=0,monitor_override=0,follow_future_episodes=0,follow_future_since=NULL,updated_at=CURRENT_TIMESTAMP WHERE series_id=? AND season_number>0")
        .bind(series_id).execute(&mut *tx).await.map_err(internal)?;
    sqlx::query("UPDATE series_episodes SET monitored=0,monitor_override=0,updated_at=CURRENT_TIMESTAMP WHERE series_id=? AND season_number>0")
        .bind(series_id).execute(&mut *tx).await.map_err(internal)?;
    for season in seasons {
        sqlx::query("UPDATE series_seasons SET monitored=1,monitor_override=1,updated_at=CURRENT_TIMESTAMP WHERE series_id=? AND season_number=?")
            .bind(series_id).bind(season).execute(&mut *tx).await.map_err(internal)?;
        sqlx::query("UPDATE series_episodes SET monitored=1,monitor_override=1,updated_at=CURRENT_TIMESTAMP WHERE series_id=? AND season_number=?")
            .bind(series_id).bind(season).execute(&mut *tx).await.map_err(internal)?;
        // Explicit seasons include already-aired episodes. Following future
        // seasons must not turn the requested season into future-only episodes.
    }
    if monitor_future {
        sqlx::query("UPDATE series_seasons SET monitor_override=NULL WHERE series_id=? AND season_number>0 AND monitor_override=0")
            .bind(series_id).execute(&mut *tx).await.map_err(internal)?;
        sqlx::query("UPDATE series_episodes SET monitor_override=NULL WHERE series_id=? AND season_number>0 AND monitor_override=0 AND air_date IS NOT NULL AND air_date>=date('now','localtime')")
            .bind(series_id).execute(&mut *tx).await.map_err(internal)?;
    }
    tx.commit().await.map_err(internal)?;
    if monitor_future || future_only {
        series::apply_monitor_mode_internal(state, series_id, "future").await?;
    }
    Ok(())
}

fn internal<E: std::fmt::Display>(e: E) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

#[cfg(test)]
mod requested_season_tests {
    use super::*;
    use std::sync::Arc;
    use tokio::sync::Mutex;

    async fn fixture() -> AppState {
        let db = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&db).await.unwrap();
        let state = AppState {
            db,
            http: reqwest::Client::new(),
            automation_runtime: crate::automation::AutomationRuntime::default(),
            download_client: Arc::new(crate::download_client::QBittorrentClient),
            torrent_list_cache: Arc::new(Mutex::new(None)),
            grab_lock: Arc::new(Mutex::new(())),
        };
        sqlx::query("INSERT INTO series(id,tmdb_id,name,original_name,monitor_mode) VALUES(1,1,'Requested show','Requested show','future')")
            .execute(&state.db).await.unwrap();
        for season in 1..=3 {
            sqlx::query("INSERT INTO series_seasons(id,series_id,season_number,name,episode_count) VALUES(?,1,?,'Season',6)")
                .bind(season).bind(season).execute(&state.db).await.unwrap();
            for episode in 1..=6 {
                sqlx::query("INSERT INTO series_episodes(series_id,season_id,season_number,episode_number,name,air_date,has_file) VALUES(1,?,?,?,'Episode',date('now','localtime',?),?)")
                    .bind(season).bind(season).bind(episode)
                    .bind(if season == 3 { "+30 days" } else { "-10 days" })
                    .bind(season == 2 && episode == 1)
                    .execute(&state.db).await.unwrap();
            }
        }
        state
    }

    #[tokio::test]
    async fn requested_season_and_future_preserve_partial_inventory() {
        let state = fixture().await;
        // Equivalent to Cinetta accepting season 2 and future seasons.
        apply_requested_seasons(&state, 1, &[2], true)
            .await
            .unwrap();
        for _ in 0..2 {
            let counts: (i64, i64, i64) = sqlx::query_as("SELECT COUNT(*),SUM(has_file),SUM(monitored AND NOT has_file) FROM series_episodes WHERE series_id=1 AND season_number=2 AND monitored=1")
                .fetch_one(&state.db).await.unwrap();
            assert_eq!(counts, (6, 1, 5));
            let monitored: Vec<(i32, i64)> = sqlx::query_as("SELECT season_number,SUM(monitored) FROM series_episodes WHERE series_id=1 GROUP BY season_number ORDER BY season_number")
                .fetch_all(&state.db).await.unwrap();
            assert_eq!(monitored, vec![(1, 0), (2, 6), (3, 6)]);
            let seasons = series::season_availability(&state, 1).await.unwrap();
            let second = seasons.iter().find(|s| s.season_number == 2).unwrap();
            assert_eq!(second.available_episodes, 1);
            assert_eq!(second.missing_aired_episodes, 5);
            // Metadata refresh must not undo the accepted selection.
            series::apply_monitor_mode_internal(&state, 1, "future")
                .await
                .unwrap();
        }
        // Episodes learned later inherit the full selected season, including
        // unknown dates. A manual per-episode exclusion remains authoritative.
        sqlx::query("INSERT INTO series_episodes(series_id,season_id,season_number,episode_number,name,air_date,monitor_override) VALUES(1,2,2,7,'New episode',NULL,NULL)")
            .execute(&state.db).await.unwrap();
        sqlx::query("UPDATE series_episodes SET monitored=0,monitor_override=0 WHERE series_id=1 AND season_number=2 AND episode_number=6")
            .execute(&state.db).await.unwrap();
        series::apply_monitor_mode_internal(&state, 1, "future")
            .await
            .unwrap();
        let flags: Vec<(i32, bool)> = sqlx::query_as("SELECT episode_number,monitored FROM series_episodes WHERE series_id=1 AND season_number=2 AND episode_number>=6 ORDER BY episode_number")
            .fetch_all(&state.db).await.unwrap();
        assert_eq!(flags, vec![(6, false), (7, true)]);
    }

    #[tokio::test]
    async fn explicit_season_without_future_does_not_follow_other_seasons() {
        let state = fixture().await;
        sqlx::query("UPDATE series SET monitor_mode='none' WHERE id=1")
            .execute(&state.db)
            .await
            .unwrap();
        apply_requested_seasons(&state, 1, &[2], false)
            .await
            .unwrap();
        let monitored: Vec<(i32, i64)> = sqlx::query_as("SELECT season_number,SUM(monitored) FROM series_episodes WHERE series_id=1 GROUP BY season_number ORDER BY season_number")
            .fetch_all(&state.db).await.unwrap();
        assert_eq!(monitored, vec![(1, 0), (2, 6), (3, 0)]);
    }
}

#[cfg(test)]
mod cancel_tests {
    use super::*;
    use crate::qbittorrent::QBittorrentTorrent;
    use async_trait::async_trait;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tokio::sync::Mutex;

    #[derive(Default)]
    struct Fake {
        deleted: Mutex<Vec<(String, bool)>>,
        fail: AtomicBool,
    }

    #[async_trait]
    impl crate::download_client::DownloadClient for Fake {
        async fn list_torrents(
            &self,
            _: &AppState,
        ) -> Result<Vec<QBittorrentTorrent>, (StatusCode, String)> {
            Ok(vec![])
        }
        async fn add_magnet(
            &self,
            _: &AppState,
            _: &str,
            _: &str,
            _: &str,
            _: &str,
            _: Option<i64>,
        ) -> Result<String, (StatusCode, String)> {
            panic!("no adds")
        }
        async fn add_torrent_file(
            &self,
            _: &AppState,
            _: Vec<u8>,
            _: &str,
            _: &str,
            _: &str,
            _: Option<i64>,
            _: Option<&str>,
            _: bool,
        ) -> Result<String, (StatusCode, String)> {
            panic!("no adds")
        }
        async fn export_torrent_file(
            &self,
            _: &AppState,
            _: &str,
        ) -> Result<Vec<u8>, (StatusCode, String)> {
            panic!("no export")
        }
        async fn delete_torrent(
            &self,
            _: &AppState,
            hash: &str,
            delete_files: bool,
        ) -> Result<(), (StatusCode, String)> {
            if self.fail.load(Ordering::SeqCst) {
                return Err((StatusCode::BAD_GATEWAY, "qBittorrent unavailable".into()));
            }
            self.deleted
                .lock()
                .await
                .push((hash.to_owned(), delete_files));
            Ok(())
        }
    }

    async fn fixture() -> (AppState, Arc<Fake>) {
        let db = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&db).await.unwrap();
        let fake = Arc::new(Fake::default());
        let state = AppState {
            db,
            http: reqwest::Client::new(),
            automation_runtime: crate::automation::AutomationRuntime::default(),
            download_client: fake.clone(),
            torrent_list_cache: Arc::new(Mutex::new(None)),
            grab_lock: Arc::new(Mutex::new(())),
        };
        (state, fake)
    }

    async fn exec(state: &AppState, sql: &str) {
        sqlx::query(sqlx::AssertSqlSafe(sql.to_string()))
            .execute(&state.db)
            .await
            .unwrap();
    }
    async fn count(state: &AppState, sql: &str) -> i64 {
        sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql.to_string()))
            .fetch_one(&state.db)
            .await
            .unwrap()
    }
    async fn text(state: &AppState, sql: &str) -> String {
        sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(sql.to_string()))
            .fetch_one(&state.db)
            .await
            .unwrap()
    }

    async fn movie_request(state: &AppState, request: i64, movie: i64, created: bool) {
        exec(
            state,
            &format!(
                "INSERT OR IGNORE INTO movies(id,tmdb_id,title) VALUES({movie},{},'Peli {movie}')",
                1000 + movie
            ),
        )
        .await;
        exec(state, &format!("INSERT INTO media_requests(id,media_type,tmdb_id,media_id,media_created) VALUES({request},'movie',{},{movie},{})", 1000 + movie, i64::from(created))).await;
    }

    async fn job(
        state: &AppState,
        id: i64,
        kind: &str,
        media: i64,
        status: &str,
        hash: Option<&str>,
    ) {
        sqlx::query("INSERT INTO download_jobs(id,media_type,media_id,release_title,indexer_id,status,qb_hash) VALUES(?,?,?,'Release','idx',?,?)")
            .bind(id).bind(kind).bind(media).bind(status).bind(hash).execute(&state.db).await.unwrap();
    }

    #[tokio::test]
    async fn a_request_that_created_the_movie_removes_it_and_only_its_unfinished_downloads() {
        let (state, fake) = fixture().await;
        movie_request(&state, 1, 10, true).await;
        job(&state, 1, "movie", 10, "downloading", Some("aaa")).await;
        job(&state, 2, "movie", 10, "queued", None).await;
        job(&state, 3, "movie", 10, "seeding", Some("ccc")).await;
        let result = cancel_request_internal(&state, 1).await.unwrap();
        assert_eq!(result["media"], "removed");
        assert_eq!(result["cancelled_downloads"], 2);
        assert_eq!(
            *fake.deleted.lock().await,
            vec![("aaa".to_owned(), true)],
            "only the unfinished torrent, with its partial data"
        );
        assert_eq!(
            count(&state, "SELECT COUNT(*) FROM movies WHERE id=10").await,
            0
        );
        assert_eq!(
            count(&state, "SELECT COUNT(*) FROM media_requests").await,
            0
        );
        assert_eq!(
            text(
                &state,
                "SELECT group_concat(status) FROM (SELECT status FROM download_jobs ORDER BY id)"
            )
            .await,
            "cancelled,cancelled,seeding"
        );
        assert_eq!(
            cancel_request_internal(&state, 1).await.unwrap_err().0,
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn an_imported_movie_keeps_its_files_and_is_only_unmonitored() {
        let (state, fake) = fixture().await;
        movie_request(&state, 1, 10, true).await;
        exec(&state, "INSERT INTO media_files(media_type,media_id,path,file_exists) VALUES('movie',10,'/library/Peli 10 (2020)/peli.mkv',1)").await;
        let result = cancel_request_internal(&state, 1).await.unwrap();
        assert_eq!(result["media"], "unmonitored");
        assert_eq!(
            count(&state, "SELECT monitored FROM movies WHERE id=10").await,
            0
        );
        assert_eq!(
            count(
                &state,
                "SELECT COUNT(*) FROM media_files WHERE media_id=10 AND file_exists=1"
            )
            .await,
            1
        );
        assert!(fake.deleted.lock().await.is_empty());
    }

    #[tokio::test]
    async fn a_title_that_already_existed_or_another_request_uses_is_never_touched() {
        let (state, fake) = fixture().await;
        // Already followed in Oberiz before the request.
        movie_request(&state, 1, 10, false).await;
        job(&state, 1, "movie", 10, "downloading", Some("aaa")).await;
        assert_eq!(
            cancel_request_internal(&state, 1).await.unwrap()["media"],
            "kept"
        );
        assert_eq!(
            count(&state, "SELECT monitored FROM movies WHERE id=10").await,
            1
        );
        assert_eq!(
            text(&state, "SELECT status FROM download_jobs WHERE id=1").await,
            "downloading"
        );
        // Two requests for one title: the first cancellation keeps everything, the last one cleans up.
        movie_request(&state, 2, 20, true).await;
        movie_request(&state, 3, 20, true).await;
        job(&state, 2, "movie", 20, "downloading", Some("bbb")).await;
        assert_eq!(
            cancel_request_internal(&state, 2).await.unwrap()["media"],
            "kept"
        );
        assert_eq!(
            count(&state, "SELECT COUNT(*) FROM movies WHERE id=20").await,
            1
        );
        assert_eq!(
            cancel_request_internal(&state, 3).await.unwrap()["media"],
            "removed"
        );
        assert_eq!(*fake.deleted.lock().await, vec![("bbb".to_owned(), true)]);
    }

    #[tokio::test]
    async fn when_qbittorrent_fails_nothing_changes_and_it_can_be_retried() {
        let (state, fake) = fixture().await;
        movie_request(&state, 1, 10, true).await;
        job(&state, 1, "movie", 10, "downloading", Some("aaa")).await;
        fake.fail.store(true, Ordering::SeqCst);
        assert_eq!(
            cancel_request_internal(&state, 1).await.unwrap_err().0,
            StatusCode::BAD_GATEWAY
        );
        assert_eq!(
            count(&state, "SELECT COUNT(*) FROM media_requests WHERE id=1").await,
            1
        );
        assert_eq!(
            count(&state, "SELECT COUNT(*) FROM movies WHERE id=10").await,
            1
        );
        assert_eq!(
            text(&state, "SELECT status FROM download_jobs WHERE id=1").await,
            "downloading"
        );
        fake.fail.store(false, Ordering::SeqCst);
        assert_eq!(
            cancel_request_internal(&state, 1).await.unwrap()["media"],
            "removed"
        );
    }

    #[tokio::test]
    async fn series_are_removed_without_files_and_unmonitored_with_imported_episodes() {
        let (state, _) = fixture().await;
        for (series, request, with_file) in [(1, 1, false), (2, 2, true)] {
            exec(&state, &format!("INSERT INTO series(id,tmdb_id,name,original_name,monitor_mode) VALUES({series},{},'Serie {series}','Serie','all')", 500 + series)).await;
            exec(&state, &format!("INSERT INTO series_seasons(id,series_id,season_number,name,episode_count) VALUES({series},{series},1,'T1',1)")).await;
            exec(&state, &format!("INSERT INTO series_episodes(series_id,season_id,season_number,episode_number,name,has_file) VALUES({series},{series},1,1,'E1',{})", i64::from(with_file))).await;
            exec(&state, &format!("INSERT INTO media_requests(id,media_type,tmdb_id,media_id,media_created) VALUES({request},'series',{},{series},1)", 500 + series)).await;
        }
        assert_eq!(
            cancel_request_internal(&state, 1).await.unwrap()["media"],
            "removed"
        );
        assert_eq!(
            count(&state, "SELECT COUNT(*) FROM series WHERE id=1").await,
            0
        );
        assert_eq!(
            cancel_request_internal(&state, 2).await.unwrap()["media"],
            "unmonitored"
        );
        assert_eq!(
            count(&state, "SELECT monitored FROM series WHERE id=2").await,
            0
        );
        assert_eq!(
            count(
                &state,
                "SELECT COUNT(*) FROM series_episodes WHERE series_id=2 AND has_file=1"
            )
            .await,
            1
        );
    }

    #[tokio::test]
    async fn the_route_requires_the_api_key() {
        let (state, _) = fixture().await;
        movie_request(&state, 1, 10, true).await;
        crate::settings::set_value(&state.db, "api.enabled", "true")
            .await
            .unwrap();
        crate::settings::set_value(
            &state.db,
            "api.key_hash",
            &crate::settings::hash_api_key("test-only-key"),
        )
        .await
        .unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/api/v1/requests/1",
            listener.local_addr().unwrap()
        );
        let served = state.clone();
        let task = tokio::spawn(async move {
            axum::serve(
                listener,
                crate::routes::public::router(served.clone()).with_state(served),
            )
            .await
            .unwrap()
        });
        let client = reqwest::Client::new();
        assert_eq!(
            client.delete(&url).send().await.unwrap().status(),
            reqwest::StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            client
                .delete(&url)
                .header("x-api-key", "wrong")
                .send()
                .await
                .unwrap()
                .status(),
            reqwest::StatusCode::UNAUTHORIZED
        );
        let ok = client
            .delete(&url)
            .header("x-api-key", "test-only-key")
            .send()
            .await
            .unwrap();
        assert_eq!(ok.status(), reqwest::StatusCode::OK);
        assert_eq!(
            ok.json::<serde_json::Value>().await.unwrap()["media"],
            "removed"
        );
        assert_eq!(
            client
                .delete(&url)
                .header("x-api-key", "test-only-key")
                .send()
                .await
                .unwrap()
                .status(),
            reqwest::StatusCode::NOT_FOUND
        );
        task.abort();
    }

    #[tokio::test]
    async fn requests_made_before_the_column_are_marked_created_only_when_written_together() {
        let (state, _) = fixture().await;
        exec(&state, "INSERT INTO movies(id,tmdb_id,title,created_at) VALUES(1,1,'Nueva','2026-12-01 10:00:00'),(2,2,'Antigua','2026-01-01 10:00:00')").await;
        exec(&state, "INSERT INTO media_requests(id,media_type,tmdb_id,media_id,created_at) VALUES(1,'movie',1,1,'2026-12-01 10:00:03'),(2,'movie',2,2,'2026-12-01 10:00:03')").await;
        let backfill = include_str!("../migrations/0026_request_media_created.sql");
        let update = &backfill[backfill.find("UPDATE media_requests").unwrap()..];
        exec(&state, update).await;
        assert_eq!(
            count(
                &state,
                "SELECT media_created FROM media_requests WHERE id=1"
            )
            .await,
            1
        );
        assert_eq!(
            count(
                &state,
                "SELECT media_created FROM media_requests WHERE id=2"
            )
            .await,
            0
        );
    }
}
