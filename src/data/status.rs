/// What happened to an item, riskiest first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    Removed,
    Changed,
    Added,
    #[default]
    Unchanged,
}

impl Status {
    pub const CHANGES: [Status; 3] = [Status::Removed, Status::Changed, Status::Added];

    pub fn word(self) -> &'static str {
        match self {
            Status::Removed => "removed",
            Status::Changed => "changed",
            Status::Added => "added",
            Status::Unchanged => "",
        }
    }

    pub fn sign(self) -> &'static str {
        match self {
            Status::Removed => "−",
            Status::Changed => "~",
            Status::Added => "+",
            Status::Unchanged => "",
        }
    }
}
