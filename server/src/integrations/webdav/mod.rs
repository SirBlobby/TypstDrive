pub mod app_passwords;
mod content;
mod resolve;
mod xml;

use axum::body::Bytes;
use axum::extract::{OriginalUri, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};

use resolve::Resource;
use xml::Entry;
use crate::accounts::client_info::ClientInfo;
use crate::AppState;

const PREFIX: &str = "/dav";
const ALLOWED: &str = "OPTIONS, GET, HEAD, PUT, DELETE, MKCOL, MOVE, PROPFIND, PROPPATCH, LOCK, UNLOCK";

fn segments_of(path: &str) -> Vec<String> {
    path.strip_prefix(PREFIX).unwrap_or(path).split('/').filter(|segment| !segment.is_empty()).map(xml::decode_segment).collect()
}

fn href_for(segments: &[String], collection: bool) -> String {
    let mut href = format!("{PREFIX}/");
    href.push_str(&segments.iter().map(|segment| xml::encode_segment(segment)).collect::<Vec<_>>().join("/"));
    if collection && !segments.is_empty() {
        href.push('/');
    }
    href
}

fn plain(status: StatusCode, message: &str) -> Response {
    (status, message.to_string()).into_response()
}

fn error_response((status, message): (StatusCode, String)) -> Response {
    plain(status, &message)
}

fn unauthorized() -> Response {
    let mut response = plain(StatusCode::UNAUTHORIZED, "Sign in with your email and an app password from Settings, Security");
    response.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Basic realm=\"Typserif\", charset=\"UTF-8\""));
    response
}

fn xml_response(status: StatusCode, body: String) -> Response {
    (status, [(header::CONTENT_TYPE, "application/xml; charset=utf-8")], body).into_response()
}

async fn entry_for(state: &AppState, segments: &[String], resource: Resource) -> Entry {
    let size = match &resource {
        Resource::File { size, .. } => Some(*size as usize),
        Resource::Document { .. } | Resource::ProjectFile { .. } => content::read(state, &resource).await.ok().map(|data| data.len()),
        _ => None,
    };
    Entry { href: href_for(segments, resource.is_collection()), resource, size }
}

async fn propfind(state: &AppState, owner_id: &str, segments: Vec<String>, headers: &HeaderMap) -> Response {
    let Some(resource) = resolve::resolve(state, owner_id, &segments).await else {
        return plain(StatusCode::NOT_FOUND, "Not found");
    };
    let depth = headers.get("Depth").and_then(|value| value.to_str().ok()).unwrap_or("1");
    let mut entries = vec![entry_for(state, &segments, resource.clone()).await];
    if depth != "0" && resource.is_collection() {
        for child in resolve::children(state, owner_id, &resource).await {
            let mut child_segments = segments.clone();
            child_segments.push(child.name().to_string());
            entries.push(entry_for(state, &child_segments, child).await);
        }
    }
    xml_response(StatusCode::MULTI_STATUS, xml::multistatus(&entries))
}

async fn get(state: &AppState, owner_id: &str, segments: Vec<String>, head: bool) -> Response {
    let Some(resource) = resolve::resolve(state, owner_id, &segments).await else {
        return plain(StatusCode::NOT_FOUND, "Not found");
    };
    match content::read(state, &resource).await {
        Ok(data) => {
            let length = data.len().to_string();
            let body = if head { Vec::new() } else { data };
            (StatusCode::OK, [(header::CONTENT_TYPE, xml::content_type(&resource)), (header::CONTENT_LENGTH, length)], body).into_response()
        }
        Err(error) => error_response(error),
    }
}

fn folder_id_of(resource: &Resource) -> Option<Option<String>> {
    match resource {
        Resource::Folder { id, .. } => Some(id.clone()),
        _ => None,
    }
}

async fn parent_folder(state: &AppState, owner_id: &str, segments: &[String]) -> Result<(Option<String>, String), Response> {
    let (name, parent) = segments.split_last().ok_or_else(|| plain(StatusCode::METHOD_NOT_ALLOWED, "Not allowed on the drive itself"))?;
    let parent = resolve::resolve(state, owner_id, parent).await.ok_or_else(|| plain(StatusCode::CONFLICT, "The parent folder does not exist"))?;
    let folder_id = folder_id_of(&parent).ok_or_else(|| plain(StatusCode::FORBIDDEN, "Projects are read-only over WebDAV"))?;
    Ok((folder_id, name.clone()))
}

async fn put(state: &AppState, owner_id: &str, segments: Vec<String>, body: Bytes) -> Response {
    if let Some(existing) = resolve::resolve(state, owner_id, &segments).await {
        return match content::write_existing(state, owner_id, &existing, body.to_vec()).await {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(error) => error_response(error),
        };
    }
    let (folder_id, name) = match parent_folder(state, owner_id, &segments).await {
        Ok(found) => found,
        Err(response) => return response,
    };
    match content::create(state, owner_id, folder_id.as_deref(), &name, body.to_vec()).await {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(error) => error_response(error),
    }
}

async fn mkcol(state: &AppState, owner_id: &str, segments: Vec<String>) -> Response {
    if resolve::resolve(state, owner_id, &segments).await.is_some() {
        return plain(StatusCode::METHOD_NOT_ALLOWED, "Already exists");
    }
    let (folder_id, name) = match parent_folder(state, owner_id, &segments).await {
        Ok(found) => found,
        Err(response) => return response,
    };
    match content::create_folder(state, owner_id, folder_id.as_deref(), &name).await {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(error) => error_response(error),
    }
}

async fn delete(state: &AppState, owner_id: &str, segments: Vec<String>) -> Response {
    let Some(resource) = resolve::resolve(state, owner_id, &segments).await.filter(|_| !segments.is_empty()) else {
        return plain(StatusCode::NOT_FOUND, "Not found");
    };
    match content::delete(state, owner_id, &resource).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => error_response(error),
    }
}

async fn move_item(state: &AppState, owner_id: &str, segments: Vec<String>, headers: &HeaderMap) -> Response {
    let Some(resource) = resolve::resolve(state, owner_id, &segments).await.filter(|_| !segments.is_empty()) else {
        return plain(StatusCode::NOT_FOUND, "Not found");
    };
    let Some(destination) = headers.get("Destination").and_then(|value| value.to_str().ok()) else {
        return plain(StatusCode::BAD_REQUEST, "Missing Destination");
    };
    let destination_path = destination.split_once("://").map(|(_, rest)| rest.split_once('/').map(|(_, path)| format!("/{path}")).unwrap_or_default()).unwrap_or_else(|| destination.to_string());
    let target_segments = segments_of(&destination_path);
    let overwrite = headers.get("Overwrite").and_then(|value| value.to_str().ok()) != Some("F");
    if let Some(existing) = resolve::resolve(state, owner_id, &target_segments).await {
        if !overwrite {
            return plain(StatusCode::PRECONDITION_FAILED, "The destination exists");
        }
        if let Err(error) = content::delete(state, owner_id, &existing).await {
            return error_response(error);
        }
    }
    let (folder_id, name) = match parent_folder(state, owner_id, &target_segments).await {
        Ok(found) => found,
        Err(response) => return response,
    };
    match content::move_to(state, &resource, folder_id.as_deref(), &name).await {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(error) => error_response(error),
    }
}

fn lock(segments: &[String]) -> Response {
    let token = format!("opaquelocktoken:{}", uuid::Uuid::new_v4());
    let mut response = xml_response(StatusCode::OK, xml::lock_response(&token, &href_for(segments, false)));
    if let Ok(value) = HeaderValue::from_str(&format!("<{token}>")) {
        response.headers_mut().insert("Lock-Token", value);
    }
    response
}

pub async fn handle(State(state): State<AppState>, client: ClientInfo, method: Method, OriginalUri(uri): OriginalUri, headers: HeaderMap, body: Bytes) -> Response {
    if method == Method::OPTIONS {
        return (StatusCode::OK, [("DAV", "1, 2"), ("Allow", ALLOWED), ("MS-Author-Via", "DAV")]).into_response();
    }
    let owner_id = match app_passwords::authenticate(&state, &headers, &client).await {
        Ok(user_id) => user_id,
        Err((StatusCode::TOO_MANY_REQUESTS, message)) => return plain(StatusCode::TOO_MANY_REQUESTS, &message),
        Err(_) => return unauthorized(),
    };
    let segments = segments_of(uri.path());
    match method.as_str() {
        "PROPFIND" => propfind(&state, &owner_id, segments, &headers).await,
        "PROPPATCH" => xml_response(StatusCode::MULTI_STATUS, xml::empty_proppatch(&href_for(&segments, false))),
        "GET" => get(&state, &owner_id, segments, false).await,
        "HEAD" => get(&state, &owner_id, segments, true).await,
        "PUT" => put(&state, &owner_id, segments, body).await,
        "MKCOL" => mkcol(&state, &owner_id, segments).await,
        "DELETE" => delete(&state, &owner_id, segments).await,
        "MOVE" => move_item(&state, &owner_id, segments, &headers).await,
        "LOCK" => lock(&segments),
        "UNLOCK" => StatusCode::NO_CONTENT.into_response(),
        _ => plain(StatusCode::METHOD_NOT_ALLOWED, "Not supported"),
    }
}
