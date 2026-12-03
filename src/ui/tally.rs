//! Count changes by status.

use crate::data::Status;

/// How many are removed, changed and added.
pub(super) fn tally(statuses: impl Iterator<Item = Status> + Clone) -> [(Status, usize); 3] {
    Status::CHANGES
        .map(|status| (status, statuses.clone().filter(|found| *found == status).count()))
}
