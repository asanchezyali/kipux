//! Real-time event bus (SDD §8). A single `tokio::broadcast` channel carries
//! project-scoped events; subscribers filter by the project they're viewing.

use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Event {
    pub project_id: Uuid,
    /// SSE event name, e.g. "tx-added" or "budget-alert".
    pub name: &'static str,
    /// Rendered HTML fragment (single line — Maud emits no newlines).
    pub data: String,
}

pub type Bus = tokio::sync::broadcast::Sender<Event>;

/// Fire-and-forget publish (ignores "no subscribers").
pub fn publish(bus: &Bus, event: Event) {
    let _ = bus.send(event);
}
