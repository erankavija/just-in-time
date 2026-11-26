//! The event-log family: pages of the log, newest first, for the server's
//! feed and a later `jit` reader.

use super::CommandExecutor;
use crate::domain::event_log::{EventCursor, EventPage};
use crate::storage::IssueStore;
use anyhow::Result;

/// Most events one page returns; a larger request is cut to it.
pub const EVENT_PAGE_LIMIT: usize = 500;

impl<S: IssueStore> CommandExecutor<S> {
    /// The event-log family.
    pub fn events(&self) -> EventOps<'_, S> {
        EventOps { exec: self }
    }
}

/// Event-log operations of a [`CommandExecutor`].
pub struct EventOps<'a, S: IssueStore> {
    exec: &'a CommandExecutor<S>,
}

impl<S: IssueStore> EventOps<'_, S> {
    /// The newest `limit` events (at most [`EVENT_PAGE_LIMIT`]) before
    /// `before`, or before the log's end, through
    /// [`IssueStore::read_event_page`].
    ///
    /// # Errors
    ///
    /// As [`IssueStore::read_event_page`].
    pub fn page(&self, limit: usize, before: Option<EventCursor>) -> Result<EventPage> {
        self.exec
            .storage
            .read_event_page(limit.min(EVENT_PAGE_LIMIT), before)
    }
}
