use crate::app::common::map_spec::MapSpec;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct ZoneId(i32);

impl ZoneId {
    pub fn new(idx: i32) -> Self {
        Self(idx)
    }
    pub fn location_idx(&self) -> i32 {
        self.0
    }
    pub(crate) fn same_or_aligned(&self, other: ZoneId, map_spec: &MapSpec) -> bool {
        if self.0 == other.0 {
            return true;
        }

        if (self.0 - other.0).abs() == 1 {
            return true;
        }

        if (self.0 - other.0).abs() == map_spec.zones() - 1 {
            return true;
        }

        return false;
    }
}
