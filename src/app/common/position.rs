use crate::app::common::map_spec::MapSpec;
use crate::app::common::min;
use crate::app::common::v_screen::{MAP_PADDING_F32, SCREEN_WIDTH, SCREEN_WIDTH_CLIPPED};
use crate::app::game::encounter::map::zone::zone_id::ZoneId;
use micromath::vector::{F32x2, Vector, Vector2d};
use micromath::F32Ext;

#[derive(Copy, Clone, Debug)]
pub struct Position {
    x: f32,
    y: f32,
    zone: ZoneId,
    map_spec: MapSpec,
}

impl Position {
    pub fn new(x: f32, y: f32, map_spec: MapSpec) -> Self {
        let (x, y, zone) = aligned(x, y, map_spec);
        Position {
            x,
            y,
            zone,
            map_spec,
        }
    }

    pub fn x(&self) -> f32 {
        self.x
    }
    pub fn y(&self) -> f32 {
        self.y
    }
    pub fn zone(&self) -> ZoneId {
        self.zone
    }
    pub fn map_spec(&self) -> &MapSpec {
        &self.map_spec
    }

    pub fn vec(&self) -> F32x2 {
        F32x2 {
            x: self.x,
            y: self.y,
        }
    }

    pub fn change(&mut self, x: f32, y: f32) {
        let (x, y, zone) = aligned(x, y, self.map_spec);
        self.x = x;
        self.y = y;
        self.zone = zone;
    }

    pub fn is_in_reach(&self, other: Position) -> bool {
        self.zone.same_or_aligned(other.zone, &self.map_spec)
    }

    pub fn best_distance(&self, other: Position) -> f32 {
        let my_point = self.vec();
        let other_point = other.vec();
        let direct = my_point.distance(other_point);
        let cross_border1 = {
            let negative_other = self.get_negative_vector(other_point);
            my_point.distance(negative_other)
        };
        let cross_border2 = {
            let negative_my = self.get_negative_vector(my_point);
            other_point.distance(negative_my)
        };
        min(direct, min(cross_border1, cross_border2))
    }

    pub fn best_direction(&self, to: Position) -> F32x2 {
        let from_point = self.vec();
        let to_point = to.vec();

        let direct = to_point - from_point;

        let cross_border1 = {
            let negative_to = self.get_negative_vector(to_point);
            negative_to - from_point
        };
        let cross_border2 = {
            let negative_from = self.get_negative_vector(from_point);
            to_point - negative_from
        };

        let cross_border = if cross_border1.magnitude() < cross_border2.magnitude() {
            cross_border1
        } else {
            cross_border2
        };

        let result = if cross_border.magnitude() < direct.magnitude() {
            cross_border
        } else {
            direct
        };

        result
    }

    fn get_negative_vector(&self, other_point: F32x2) -> Vector2d<f32> {
        let negative_other_y = other_point.y - self.map_spec.end();
        let negative_other = F32x2 {
            x: other_point.x,
            y: negative_other_y,
        };
        negative_other
    }
}

fn aligned(x: f32, y: f32, map_spec: MapSpec) -> (f32, f32, ZoneId) {
    let new_x = if x < MAP_PADDING_F32 {
        MAP_PADDING_F32
    } else if x > SCREEN_WIDTH - MAP_PADDING_F32 {
        SCREEN_WIDTH - MAP_PADDING_F32
    } else {
        x
    };
    let new_y = if y >= 0.0 {
        y % map_spec.end()
    } else {
        let minus = (y % map_spec.end()).abs();
        map_spec.end() - minus
    };

    let zone_id = map_spec.get_zone_id(new_y);
    (new_x, new_y, zone_id)
}
