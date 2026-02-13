use core::fmt;
use std::f64::consts::PI;

use cmas_utils::{math_utils::norm_mpi_pi_angle, warning};
use cmas_variables::Angle;

pub struct AngleBox {
    center: Angle,
    radius: f64,
}

impl AngleBox {
    pub fn new(center: f64, radius: f64) -> Self {
        let center = norm_mpi_pi_angle(center);
        return Self {
            center: Angle::new(center),
            radius: radius,
        };
    }

    pub fn get_center(&self) -> f64 {
        return self.center.get_value();
    }

    pub fn get_radius(&self) -> f64{
        return self.radius;
    }

    pub fn set_center(&mut self, center: f64) {
        self.center.set_value(norm_mpi_pi_angle(center));
    }

    pub fn set_radius(&mut self, radius: f64) {
        if PI < radius {
            warning!("AngleBox:  le rayon renseigner est plus grand que PI, le rayon est  mis a jour a sa valeur maximal.");
            self.radius = PI;
            return;
        }
        if radius < 0.0 {
            warning!("AngleBox:  le rayon est négatif, la valeur a  été mis a 0.");
            self.radius = 0.0;
        }
        self.radius = radius;
    }

    pub fn in_box(&self, value: f64) -> bool {
        let max = norm_mpi_pi_angle(self.center.get_value() + self.radius);
        let min = norm_mpi_pi_angle(self.center.get_value() - self.radius);

        if max < min {
            if value < max || min < value {
                return true;
            }
            return false;
        } else {
            if min < value && value < max {
                return true;
            }
            return false;
        }
    }
}

impl fmt::Display for AngleBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(
            f,
            "(min: {:.3}, max: {:.3}, c: {:.3} r: {:.3})",
            norm_mpi_pi_angle(self.center.get_value() - self.radius),
            norm_mpi_pi_angle(self.center.get_value() + self.radius),
            self.center.get_value(),
            self.radius
        );
    }
}
