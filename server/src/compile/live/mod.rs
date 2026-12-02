pub mod changes;
pub mod compile_loop;
pub mod connection_limits;
pub mod drawing;
pub mod handlers;
pub mod inputs;
pub mod messages;
pub mod pages;
pub mod policy;
pub mod session;
pub mod socket;
pub mod thumbnails;

use std::future::Future;

use crate::compile::limits;
use crate::sharing::access::{AccessRole, Resource};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LiveTarget {
    Document(String),
    Project(String),
}

impl LiveTarget {
    pub fn key(&self) -> String {
        match self {
            Self::Document(id) => format!("document:{id}"),
            Self::Project(id) => format!("project:{id}"),
        }
    }

    pub fn resource(&self) -> Resource {
        match self {
            Self::Document(id) => Resource::Document(id.clone()),
            Self::Project(id) => Resource::Project(id.clone()),
        }
    }

    pub fn device_event(&self) -> crate::desktop::devices::DeviceEvent {
        match self {
            Self::Document(id) => crate::desktop::devices::DeviceEvent::document(id),
            Self::Project(id) => crate::desktop::devices::DeviceEvent::project(id),
        }
    }

    pub fn for_room(room_id: &str) -> Self {
        match room_id.strip_prefix("project:").and_then(|rest| rest.split_once(':')) {
            Some((project_id, _)) => Self::Project(project_id.to_string()),
            None => Self::Document(room_id.to_string()),
        }
    }
}

#[derive(Clone)]
pub struct Viewer {
    pub user_id: Option<String>,
    pub role: AccessRole,
    pub grants: Vec<String>,
    pub compile_owner: String,
}

impl Viewer {
    pub fn group(&self) -> String {
        if self.role == AccessRole::Owner {
            return "owner".to_string();
        }
        format!("{}:{}", self.role.as_str(), self.user_id.as_deref().unwrap_or("public"))
    }

    pub async fn scoped<F: Future>(&self, work: F) -> F::Output {
        limits::for_owner(self.compile_owner.clone(), crate::sharing::links::with_grants(self.grants.clone(), work)).await
    }
}
