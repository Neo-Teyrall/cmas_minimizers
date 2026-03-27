use core::fmt;
use std::f64::consts::PI;

use cmas_utils::{math_utils::norm_mpi_pi_angle, warning};
use cmas_variables::Angle;
#[derive(Clone, Copy)]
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

    pub fn form_joint(from: &AngleBox, other: &AngleBox) -> Self {
        let mut new  = Self::new(from.center.get_value(), from.radius);
        new.joint(other);
        return new;
    }

    pub fn joint(&mut self, other: &AngleBox){
        _ =  self.extend(&Angle::new(other.get_center() - other.get_radius()));
        _ =  self.extend(&Angle::new(other.get_center() + other.get_radius()));
    }

    pub fn get_center(&self) -> f64 {
        return self.center.get_value();
    }

    pub fn get_radius(&self) -> f64 {
        return self.radius;
    }

    pub fn set_center(&mut self, center: f64) {
        self.center.set_value(norm_mpi_pi_angle(center));
    }

    pub fn get_min(&self) -> f64{
        return  self.get_center() - self.get_radius();
    }

    pub fn get_max(&self) -> f64{
        return  self.get_center() + self.get_radius();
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

    /// Add the value to the domain. if the value as change de domain return TRUE else return FAlSE.
    pub fn extend(&mut self, angle: &Angle) -> bool {
        if self.in_box(angle.get_value()) {
            return false;
        }

        let delta_to_limite: f64;
        let distance_to_min = angle.distance(&Angle::new(self.center.get_value() - self.radius));
        let distance_to_max = angle.distance(&Angle::new(self.center.get_value() + self.radius));

        let step;
        if distance_to_min < distance_to_max {
            delta_to_limite = distance_to_min;
            step = -(delta_to_limite / 2.0);
        } else {
            delta_to_limite = distance_to_max;
            step = delta_to_limite / 2.0;
        }

        let new_center = self.center.get_value() + step;
        let new_radius = self.radius + step.abs();

        self.center.set_value(new_center);
        self.radius = new_radius;

        return true;
    }

    pub fn interpolate(&self, other: &AngleBox, factor: f64) -> AngleBox {
        let c = Angle::from_interpolation(&self.center, &other.center, factor);
        let r = self.radius + (other.radius - self.radius) * factor;
        return AngleBox {
            center: c,
            radius: r,
        };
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
