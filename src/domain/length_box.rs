use core::fmt;

use cmas_variables::Length;

pub struct LengthBox {
    center: Length,
    radius: f64,
}

impl LengthBox {
    pub fn new(center: f64, radius: f64)  -> Self {
        return Self {
            center: Length::new(center),
            radius: radius,
        };
    }

    pub fn set_min(&mut self, min: f64) {
        self.set_limite(min, self.center.get_value() + self.radius);
    }
 
    pub fn get_min(&self) -> f64 {
        return  self.center.get_value() - self.radius;
    }

    pub fn set_max(&mut self, max: f64) {
        self.set_limite( self.center.get_value()- self.radius, max);
    }

    pub fn get_max(&self) -> f64{
        return  self.center.get_value() + self.radius;
    }

    pub fn get_limite(&self) -> (f64, f64){
        return (self.get_min(), self.get_max());
    }

    pub fn set_limite(&mut self, min : f64,max: f64){
        let mut new_min = min;
        if min < 0.0{
            new_min = 0.0;
        }

        let delta = ((max - new_min)/ 2.0).abs();
        self.center.set_value( new_min + delta);
        self.radius = delta;
        self.set_min(min);
        self.set_max(max);
    }
 
    pub fn set_domain(&mut self, center: f64,radius:f64){
        self.center.set_value(center);
        self.radius = radius;
    }

    pub fn set_radius(&mut self, radius:f64){
        if radius < 0.0{
            return;
        }
        self.radius = radius;
    }

    pub fn set_centre(&mut self, center:f64){
        if center < 0.0{
            return;
        }
        self.center.set_value(center);
    }

    pub fn in_box(&self, value: f64) -> bool {
        if self.center.get_value() - self.radius <= value && value <= self.center.get_value() + self.radius {
            return true;
        }
        return false;
    }
}

impl fmt::Display for LengthBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "c: {:.2}, r:{:.2}", self.center.get_value(), self.radius);
    }
}

