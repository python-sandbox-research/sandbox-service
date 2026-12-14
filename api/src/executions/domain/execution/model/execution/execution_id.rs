use uuid::{Uuid, Variant, Version};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExecutionId(Uuid);

impl ExecutionId {
    pub fn new(value: Uuid) -> Option<Self> {
        (value.get_variant() == Variant::RFC4122 && value.get_version() == Some(Version::Custom))
            .then_some(Self(value))
    }

    pub fn get(self) -> Uuid {
        self.0
    }
}
