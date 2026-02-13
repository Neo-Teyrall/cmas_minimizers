use core::fmt;

use cmas_utils::{nalgebra::Vector3, warning};

pub struct TranslationBox{
    center : Vector3<f64>,
    radius: Vector3<f64>,
}

impl TranslationBox{
    pub fn new(center: Vector3<f64>, radius: Vector3<f64>) -> Self {
        return Self { center:center, radius:radius };
    }

    pub fn set_center(&mut self, center: Vector3<f64>) -> () {
        self.center = center;
    }

    pub fn get_center(&self) -> Vector3<f64>{
        return self.center
    }

    pub fn set_radius(&mut self, radius: Vector3<f64>) -> () {
        self.radius = radius;
    }

    pub fn get_radius(&self) -> Vector3<f64>{
        return self.radius
    }

    pub fn set_x_min(&mut self, x_min: f64){
        let x_max = self.center.x + self.radius.x;
        if x_min < x_max{
            self.set_xlimit(x_min,x_max);
        } else {
            warning!("x_min > x_max, set center at x_max");
            self.set_xlimit(x_max, x_max);
        }
    }

    pub fn set_x_max(&mut self, x_max: f64){
        let x_min = self.center.x - self.radius.x;
        if x_min < x_max {
            self.set_xlimit(x_min,x_max);
        } else {
            warning!("x_min > x_max, set center at x_min");
            self.set_xlimit(x_min, x_min);
        }
    }

    pub fn set_y_min(&mut self, y_min: f64){
        let y_max = self.center.y + self.radius.y;
        if y_min < y_max{
            self.set_ylimit(y_min, y_max);
        } else {
            warning!("y_min > y_max, set center at y_max");
            self.set_ylimit(y_max, y_max);
        }
    }

    pub fn set_y_max(&mut self, y_max: f64){
        let y_min = self.center.y - self.radius.y;
        if y_min < y_max {
            self.set_ylimit(y_min, y_max);
        } else {
            warning!("y_min > y_max, set center at y_min");
            self.set_ylimit(y_min, y_min);
        }
    }

    pub fn set_z_min(&mut self, z_min: f64){
        let z_max = self.center.z + self.radius.z;
        if z_min < z_max{
            self.set_zlimit(z_min, z_max);
        } else {
            warning!("z_min > z_max, set center at z_max");
            self.set_zlimit(z_max, z_max);
        }
    }

    pub fn set_z_max(&mut self, z_max: f64){
        let z_min = self.center.z - self.radius.z;
        if z_min < z_max {
            self.set_zlimit(z_min, z_max);
        } else {
            warning!("z_min > z_max, set center at z_min");
            self.set_zlimit(z_min, z_min);
        }
    }

    pub fn set_xlimit(&mut self, xmin: f64,xmax: f64) -> () {
        self.radius.x = xmax - xmin;
        self.center.x = xmin + (self.radius.x / 2.0);
    }

    pub fn get_xlimit(&self) -> (f64, f64){
        return (self.center.x - self.radius.x, self.center.x + self.radius.x )
    }

    pub fn set_ylimit(&mut self, ymin: f64, ymax: f64) -> () {
        self.radius.y = ymax - ymin;
        self.center.y = ymin + (self.radius.y / 2.0);
    }

    pub fn get_ylimit(&self) -> (f64, f64){
        return (self.center.y - self.radius.y, self.center.y + self.radius.y )
    }

    pub fn set_zlimit(&mut self, zmin: f64, zmax: f64) -> () {
        self.radius.z = zmax - zmin;
        self.center.z = zmin + (self.radius.z / 2.0);
    }

    pub fn get_zlimit(&self) -> (f64, f64){
        return (self.center.z - self.radius.z, self.center.z + self.radius.z )
    }

    pub fn set_min_max(&mut self, min: Vector3<f64>, max: Vector3<f64>) -> () {
        self.set_xlimit(min.x, max.x);
        self.set_xlimit(min.y, max.y);
        self.set_xlimit(min.z, max.z);
    }

    pub fn get_min_max(&self) -> (Vector3<f64>, Vector3<f64>) {
        return (self.center -self.radius, self.center + self.radius);
    }
}

impl fmt::Display for TranslationBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "c: {}, r: {}", self.center, self.radius);
    }
}

