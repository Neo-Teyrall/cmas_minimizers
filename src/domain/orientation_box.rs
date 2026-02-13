
use core::fmt;

use cmas_variables::Orientation3D;

pub struct OrientationBox{
    center: Orientation3D,
    radius: f64,
}

impl OrientationBox{

    pub fn new(orientation: Orientation3D, radius: f64) -> Self {
        return Self{
            center : orientation,
            radius : radius,
        }
    }

    pub fn set_center(&mut self, center: Orientation3D) -> () {
        self.center = center;
    }

    pub fn get_center(&self) -> Orientation3D{
        return self.center
    }

    pub fn set_radius(&mut self, radius: f64) -> () {
        self.radius = radius;
    }

    pub fn get_radius(&self) -> f64{
        return self.radius
    }

    pub fn in_box(&self, quat:  &Orientation3D) -> bool {
        let angle = self.center.get_quaternion().angle_to(&quat.get_quaternion());
        if angle < self.radius {
            return true;
        }
        return false;
    }
}


impl fmt::Display for OrientationBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "c : {}  r : {}", self.center.get_quaternion(), self.radius);
    }
}

