use core::fmt;

use cmas_utils::nalgebra::UnitQuaternion;
use cmas_variables::Orientation3D;
#[derive(Clone, Copy)]
pub struct OrientationBox {
    center: Orientation3D,
    radius: f64,
}

impl OrientationBox {
    pub fn new(orientation: Orientation3D, radius: f64) -> Self {
        return Self {
            center: orientation,
            radius: radius,
        };
    }

    pub fn form_joint(from: &OrientationBox, other: &OrientationBox) -> Self {
        let mut new  = Self::new(from.center, from.radius);
        new.joint(other);
        return new;
    }

    pub fn joint(&mut self, other: &OrientationBox){
        let d_cc = self.center.distance(&other.center);
        if d_cc + self.radius.min(other.radius) < self.radius.max(other.radius) {
            return;
        }
        let r_delta = d_cc + other.radius - self.radius;
        let new_radius = self.radius + r_delta / 2.0;
        let new_center = self.center.get_quaternion().lerp(&other.center.get_quaternion(), r_delta/2.0);
        self.radius = new_radius;
        self.center.set_quaternion(UnitQuaternion::from_quaternion(new_center));
    }

    pub fn set_center(&mut self, center: Orientation3D) -> () {
        self.center = center;
    }

    pub fn get_center(&self) -> Orientation3D {
        return self.center;
    }

    pub fn set_radius(&mut self, radius: f64) -> () {
        self.radius = radius;
    }

    pub fn get_radius(&self) -> f64 {
        return self.radius;
    }

    pub fn in_box(&self, quat: &Orientation3D) -> bool {
        let angle = self
            .center
            .get_quaternion()
            .angle_to(&quat.get_quaternion());
        if angle < self.radius {
            return true;
        }
        return false;
    }

    pub fn extend(&mut self, quat: &Orientation3D) -> bool {
        if self.in_box(quat) {
            return false;
        }

        let center_distance = self.center.distance(quat);
        let delta = center_distance - self.radius;
        let step = delta / 2.0;
        let new_center = self
            .center
            .get_quaternion()
            .lerp(&quat.get_quaternion(), step / center_distance);
        self.center
            .set_quaternion(UnitQuaternion::from_quaternion(new_center));

        self.radius += step;

        return true;
    }

    pub fn interpolation(&self, other: &OrientationBox, factor: f64) -> OrientationBox {
        let c = self
            .center
            .get_quaternion()
            .lerp(&other.get_center().get_quaternion(), factor);
        let r = self.radius + (other.radius - self.radius) * factor;
        return OrientationBox {
            center: Orientation3D::from_quat(UnitQuaternion::from_quaternion(c)),
            radius: r,
        };
    }
}

impl fmt::Display for OrientationBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(
            f,
            "c : {}  r : {}",
            self.center.get_quaternion(),
            self.radius
        );
    }
}
