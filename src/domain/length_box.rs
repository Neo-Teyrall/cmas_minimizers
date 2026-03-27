use core::fmt;

use cmas_variables::Length;
#[derive(Clone, Copy)]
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

    pub fn form_joint(from: &LengthBox, other: &LengthBox) -> Self {
        let mut new  = Self::new(from.center.get_value(), from.radius);
        new.joint(other);
        return new;
    }

    pub fn joint(&mut self, other: &LengthBox){
        _ =  self.extend(other.get_min());
        _ =  self.extend(other.get_max());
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

    pub fn get_radius(&self) -> f64 {
        return self.radius
    }


    pub fn set_radius(&mut self, radius:f64){
        if radius < 0.0{
            return;
        }
        self.radius = radius;
    }

    pub fn get_center(&self) -> f64{
        return self.center.get_value();
    }

    pub fn set_center(&mut self, center:f64){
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

    /// Add the value to the domain. if the value as change de domain return TRUE else return FAlSE.
    pub fn extend(&mut self, value:f64) -> bool {
        if self.in_box(value){
            return false;
        }
        let delta_to_limite;
        if value < self.center.get_value(){
            delta_to_limite = value - self.get_min();
        } else{
            delta_to_limite = value - self.get_max();
        }
        let step = delta_to_limite / 2.0;

        let new_center = self.center.get_value() + step;
        let new_radius = self.radius + step.abs();

        self.center.set_value(new_center);
        self.radius = new_radius;

        return true;
    }

    pub fn interpolate(&self, other: &LengthBox, factor: f64) -> LengthBox {
        let c = Length::from_interpolation(&self.center, &other.center, factor);
        let r = self.radius + (other.radius - self.radius) * factor;
        return LengthBox { center: c, radius: r };
    }
}

impl fmt::Display for LengthBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "c: {:.2}, r:{:.2}", self.center.get_value(), self.radius);
    }
}

