use core::fmt;

use cmas_topology::data_bond::{DataBond, DataType};
use cmas_utils::{error, nalgebra::Vector3};

use super::{Domain, TranslationBox};

pub struct TranslationDomain {
    translation_box: TranslationBox,

    bond_index: usize,
    topology_index: usize,
}

impl TranslationDomain {
    pub fn new() -> Self {
        return Self {
            translation_box: TranslationBox::new(Vector3::zeros(), Vector3::zeros()),
            bond_index: 0,
            topology_index: 0,
        };
    }

    pub fn from_data_bond(data: &Box<dyn DataBond>) -> Self {
        if data.get_data_type() != DataType::P3D{
            error!("Impossible to build a translation domain base on {:?}", data.get_data_type());
        }
        let mut new = Self::new();

        new.translation_box.set_center(data.get_translation());
        new.bond_index = data.get_bond_index();
        new.topology_index = data.get_topology_index();
        return  new;
    }
}

impl Domain for TranslationDomain {

    fn get_indexes(&self) -> (usize, usize){
        return (self.topology_index, self.bond_index);
    }

    fn get_data_type(&self) -> DataType {
        return  DataType::P3D;
    }

    fn get_translation_box(&self) -> &TranslationBox {
        return &self.translation_box;
    }

    fn get_mut_translation_box(&mut self) -> &mut TranslationBox {
        return &mut self.translation_box;
    }

} 


impl fmt::Display for TranslationDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(
            f,
            "dt: {:?}, ti: {}, bi: {}, t: {},",
            self.get_data_type(),
            self.topology_index,
            self.bond_index,
            self.translation_box,
        );
    }
}
