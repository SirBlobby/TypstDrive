use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, Weak};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::policy;

const LOOKUPS_PER_OWNER: usize = 4;

struct OwnerLimits {
    connections: AtomicUsize,
    lookups: Arc<Semaphore>,
}

static OWNERS: LazyLock<Mutex<HashMap<String, Weak<OwnerLimits>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static RUNNING_LOOKUPS: LazyLock<Arc<Semaphore>> =
    LazyLock::new(|| Arc::new(Semaphore::new(std::thread::available_parallelism().map_or(2, |count| count.get()))));

fn max_connections(signed_in: bool) -> usize {
    if signed_in { policy::max_per_user() } else { policy::max_per_address() }
}

fn limits_of(owner: &str) -> Arc<OwnerLimits> {
    let mut owners = OWNERS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(existing) = owners.get(owner).and_then(Weak::upgrade) {
        return existing;
    }
    owners.retain(|_, limits| limits.strong_count() > 0);
    let limits = Arc::new(OwnerLimits {
        connections: AtomicUsize::new(0),
        lookups: Arc::new(Semaphore::new(LOOKUPS_PER_OWNER)),
    });
    owners.insert(owner.to_string(), Arc::downgrade(&limits));
    limits
}

pub struct LookupPermit {
    _owner_permit: OwnedSemaphorePermit,
    _permit: OwnedSemaphorePermit,
}

pub struct ConnectionSlot {
    limits: Arc<OwnerLimits>,
}

impl Drop for ConnectionSlot {
    fn drop(&mut self) {
        self.limits.connections.fetch_sub(1, Ordering::Relaxed);
    }
}

impl ConnectionSlot {
    pub fn acquire(owner: &str, signed_in: bool) -> Option<Self> {
        let limits = limits_of(owner);
        let highest = max_connections(signed_in);
        limits.connections.try_update(Ordering::Relaxed, Ordering::Relaxed, |open| (open < highest).then_some(open + 1)).ok()?;
        Some(Self { limits })
    }

    pub async fn lookup(&self) -> Option<LookupPermit> {
        let owner_permit = self.limits.lookups.clone().acquire_owned().await.ok()?;
        let permit = RUNNING_LOOKUPS.clone().acquire_owned().await.ok()?;
        Some(LookupPermit { _owner_permit: owner_permit, _permit: permit })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_limited_for_each_owner_and_given_back() {
        let limit = max_connections(true);
        let slots: Vec<ConnectionSlot> = (0..limit).filter_map(|_| ConnectionSlot::acquire("user:limit-test", true)).collect();
        assert_eq!(slots.len(), limit);
        assert!(ConnectionSlot::acquire("user:limit-test", true).is_none());
        assert!(ConnectionSlot::acquire("user:someone-else", true).is_some());
        drop(slots);
        assert!(ConnectionSlot::acquire("user:limit-test", true).is_some());
    }
}
