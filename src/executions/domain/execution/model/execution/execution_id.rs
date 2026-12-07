use std::num::NonZeroU64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExecutionId(NonZeroU64);

impl ExecutionId {
    pub fn get(self) -> u64 {
        self.0.get()
    }

    pub fn new(value: u64) -> Option<Self> {
        NonZeroU64::new(value).map(Self)
    }
}
