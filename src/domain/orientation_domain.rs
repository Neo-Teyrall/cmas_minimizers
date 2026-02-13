use std::fmt;

use cmas_topology::data_bond::{DataBond, DataType};
use cmas_utils::error;
use cmas_variables::Orientation3D;

use super::{Domain, OrientationBox};

pub struct OrientationDomain {
    orientation_box: OrientationBox,

    bond_index: usize,
    topology_index: usize,
}

impl OrientationDomain {
    pub fn new() -> Self {
        return Self {
            orientation_box: OrientationBox::new(Orientation3D::zero(), 0.0),
            bond_index: 0,
            topology_index: 0,
        };
    }

    pub fn from_data_bond(data: &Box<dyn DataBond>) -> Self{
        if data.get_data_type() != DataType::R3D{
            error!("Impossible to build a orientation domain base on {:?}", data.get_data_type());
        }
        let mut new = Self::new();
        new.orientation_box.set_center(data.get_orientation());
        new.bond_index = data.get_bond_index();
        new.topology_index = data.get_topology_index();
        return new;
    }
}

impl Domain for OrientationDomain {

    fn get_orientation_box(&self) -> &OrientationBox {
        return  &self.orientation_box;
    }

    fn get_mut_orientation_box(&mut self) -> &mut OrientationBox {
        return &mut self.orientation_box;
    }

    fn get_data_type(&self) -> DataType {
        return DataType::R3D;
    }

    fn get_indexes(&self) -> (usize, usize) {
        return (self.topology_index, self.bond_index);
    }

}



impl fmt::Display for OrientationDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(
            f,
            "dt: {:?}, ti: {}, bi: {}, t: {},",
            self.get_data_type(),
            self.topology_index,
            self.bond_index,
            self.orientation_box,
        );
    }
}
