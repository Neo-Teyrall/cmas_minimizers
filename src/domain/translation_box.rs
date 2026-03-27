use core::fmt;

use cmas_utils::{nalgebra::Vector3, warning};

#[derive(Clone, Copy)]
pub struct TranslationBox{
    center : Vector3<f64>,
    radius: Vector3<f64>,
}

impl TranslationBox{
    pub fn new(center: Vector3<f64>, radius: Vector3<f64>) -> Self {
        return Self { center:center, radius:radius };
    }

    pub fn form_joint(from: &TranslationBox, other: &TranslationBox) -> Self {
        let mut new  = Self::new(from.center, from.radius);
        new.joint(other);
        return new;
    }

    pub fn joint(&mut self, other: &TranslationBox){
        let (min, max) = other.get_min_max();
        self.extend(&min);
        self.extend(&max);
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

    pub fn in_box(self, value: &Vector3<f64>) -> bool {
        
        if self.x_in_box(value.x) {
            return  false;
        }
        if self.y_in_box(value.y) {
            return  false;
        }
        if self.z_in_box(value.z) {
            return  false;
        }
        return  true;
    }


     fn x_in_box(self, x: f64) -> bool {
        let (min, max) = self.get_xlimit();
        if x <min && max < x {
            return  false;
        }
        return  true;
    }


     fn y_in_box(self, y: f64) -> bool {
        let (min, max) = self.get_ylimit();
        if y <min && max < y {
            return  false;
        }
        return  true;
    }

    fn z_in_box(self, z: f64) -> bool {
        let (min, max) = self.get_zlimit();
        if z < min && max < z {
            return  false;
        }
        return  true;
    }
    pub fn extend(&mut self, value : &Vector3<f64>) -> bool{
        return self.x_extend(value.x) || self.y_extend(value.y) || self.z_extend(value.z);
    }

    pub fn x_extend(&mut self, value:f64) -> bool {
        if self.x_in_box(value){
            return false;
        }
        let (min, max) = self.get_xlimit();
        if value < self.center.x{
            self.set_xlimit(value, max);
        } else{
            self.set_xlimit(min, - value);
        }

        return true;
    }


    pub fn y_extend(&mut self, value:f64) -> bool {
        if self.y_in_box(value){
            return false;
        }
        let (min, max) = self.get_ylimit();
        if value < self.center.y{
            self.set_ylimit(value, max);
        } else{
            self.set_ylimit(min, - value);
        }

        return true;
    }


    pub fn z_extend(&mut self, value:f64) -> bool {
        if self.z_in_box(value){
            return false;
        }
        let (min, max) = self.get_zlimit();
        if value < self.center.z{
            self.set_zlimit(value, max);
        } else{
            self.set_zlimit(min, - value);
        }

        return true;
    }

    pub fn interpolation(&self, other: &TranslationBox, factor: f64) -> TranslationBox{
        let c = self.center + (other.center - self.center) * factor;
        let r = self.radius + (other.radius - self.radius) * factor;
        return  TranslationBox { center: c, radius: r };
    }
}

impl fmt::Display for TranslationBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "c: {}, r: {}", self.center, self.radius);
    }
}

