use std::fmt;

use cmas_topology::data_bond::{DataBond, DataType};
use cmas_topology::topology_element::ElementIndex;
use cmas_utils::error;
use cmas_variables::Orientation3D;

use super::{Domain, OrientationBox};
#[derive(Clone, Copy)]
pub struct OrientationDomain {
    orientation_box: OrientationBox,
    index: ElementIndex,
}

impl OrientationDomain {
    pub fn new() -> Self {
        return Self {
            orientation_box: OrientationBox::new(Orientation3D::zero(), 0.0),
            index: ElementIndex::default(),
        };
    }

    pub fn from_data_bond(data: &dyn DataBond) -> Self {
        if data.get_data_type() != DataType::R3D {
            error!(
                "Impossible to build a orientation domain base on {:?}",
                data.get_data_type()
            );
        }
        let mut new = Self::new();
        new.orientation_box.set_center(data.get_orientation());
        new.index.element = data.get_bond_index();
        new.index.topology = data.get_topology_index();
        return new;
    }

    pub fn from_domain(data: &dyn Domain) -> Self {
        if data.get_data_type() != DataType::R3D {
            error!(
                "Impossible to build a orientation domain base on {:?}",
                data.get_data_type()
            );
        }

        let mut new = Self::new();
        new.orientation_box = data.get_orientation_box().clone();
        new.index = data.get_indexes();
        return new;
    }

    pub fn interpolate(from: &dyn Domain, other: &dyn Domain, factor: f64) -> Self {
        if from.get_data_type() != DataType::R3D {
            error!(
                "Wrong type of domain use to interpolate {:?} instead of {:?}",
                from.get_data_type(),
                DataType::R3D
            )
        }
        if from.get_data_type() != other.get_data_type() {
            error!(
                "Try to interpolate a the domain of {:?} with {:?}",
                from.get_data_type(),
                other.get_data_type()
            );
        }
        let mut new = Self::new();
        new.orientation_box = from
            .get_orientation_box()
            .interpolation(other.get_orientation_box(), factor);
        new.index = from.get_indexes().clone();
        return new;
    }


    pub fn from_joint(from: &dyn Domain, other: &dyn Domain) -> Self {
        
        let mut new = Self::from_domain(from);
        new.joint(other);
        return new;
    }

}

impl Domain for OrientationDomain {
    fn get_orientation_box(&self) -> &OrientationBox {
        return &self.orientation_box;
    }

    fn get_mut_orientation_box(&mut self) -> &mut OrientationBox {
        return &mut self.orientation_box;
    }

    fn get_data_type(&self) -> DataType {
        return DataType::R3D;
    }

    fn get_indexes(&self) -> ElementIndex {
        return self.index;
    }

    fn extend(&mut self, data: &dyn DataBond) -> bool {
        if self.get_data_type() != data.get_data_type() {
            error!(
                "Try to extand a the domain of {:?} with {:?}",
                self.get_data_type(),
                data.get_data_type()
            );
        }
        return self.orientation_box.extend(&data.get_orientation());
    }

    fn joint(&mut self, other: &dyn Domain) {
        if self.get_data_type() != other.get_data_type() {
            error!(
                "Impossible to joint {:?} and {:?}, the type are different",
                self.get_data_type(),
                other.get_data_type()
            );
        }
        self.orientation_box.joint(other.get_orientation_box());
    }

    fn in_domain(&self, other: &dyn DataBond) -> bool {
        if self.get_data_type() != other.get_data_type() {
            error!(
                "Impossible test domain {:?} contain {:?}, the type are different",
                self.get_data_type(),
                other.get_data_type()
            );
        }

        return self.orientation_box.in_box(&other.get_orientation());
    }

}

impl fmt::Display for OrientationDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(
            f,
            "dt: {:?}, ti: {}, bi: {}, t: {},",
            self.get_data_type(),
            self.index.topology,
            self.index.element,
            self.orientation_box,
        );
    }
}
