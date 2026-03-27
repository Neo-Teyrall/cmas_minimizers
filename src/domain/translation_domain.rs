use core::fmt;

use cmas_topology::data_bond::{DataBond, DataType};
use cmas_topology::topology_element::ElementIndex;
use cmas_utils::{error, nalgebra::Vector3};

use super::{Domain, TranslationBox};
#[derive(Clone, Copy)]
pub struct TranslationDomain {
    translation_box: TranslationBox,
    index: ElementIndex,
    
}

impl TranslationDomain {
    pub fn new() -> Self {
        return Self {
            translation_box: TranslationBox::new(Vector3::zeros(), Vector3::zeros()),
            index: ElementIndex::default(),
        };
    }

    pub fn from_data_bond(data: &dyn DataBond) -> Self {
        if data.get_data_type() != DataType::P3D{
            error!("Impossible to build a translation domain base on {:?}", data.get_data_type());
        }
        let mut new = Self::new();

        new.translation_box.set_center(data.get_translation());
        new.index.element = data.get_bond_index();
        new.index.topology = data.get_topology_index();
        return  new;
    }

    pub fn from_domain(data: &dyn Domain) -> Self {
        if data.get_data_type() != DataType::P3D{
            error!("Impossible to build a translation domain base on {:?}", data.get_data_type());
        }
        let mut new = Self::new();

        new.translation_box = data.get_translation_box().clone();
        new.index = data.get_indexes();
        return  new;
    }


    pub fn interpolate(from: &dyn Domain, other: &dyn Domain, factor: f64) -> Self {
        if from.get_data_type() != DataType::P3D{
            error!("Wrong type of domain use to interpolate {:?} instead of {:?}", from.get_data_type(), DataType::P3D)
        }
        if from.get_data_type() != other.get_data_type() {
            error!(
                "Try to interpolate a the domain of {:?} with {:?}",
                from.get_data_type(),
                other.get_data_type()
            );
        }
        let mut new = Self::new();
        new.translation_box = from
            .get_translation_box()
            .interpolation(other.get_translation_box(), factor);
        new.index = from.get_indexes().clone();
        return new;
    }


    pub fn from_joint(from: &dyn Domain, other: &dyn Domain) -> Self {
        
        let mut new = Self::from_domain(from);
        new.joint(other);
        return new;
    }

    


}

impl Domain for TranslationDomain {

    fn get_indexes(&self) -> ElementIndex {
        return self.index;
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

    fn extend(&mut self, data: &dyn DataBond)-> bool {
        if self.get_data_type() != data.get_data_type() {
            error!(
                "Try to extand a the domain of {:?} with {:?}",
                self.get_data_type(),
                data.get_data_type()
            );
        }
        return self.translation_box.extend(&data.get_translation());
    }

    fn joint(&mut self, other: &dyn Domain) {
        if self.get_data_type() != other.get_data_type() {
            error!(
                "Impossible to joint {:?} and {:?}, the type are different",
                self.get_data_type(),
                other.get_data_type()
            );
        }
        self.translation_box.joint(other.get_translation_box());
    }

    fn in_domain(&self, other: &dyn DataBond) -> bool {
        if self.get_data_type() != other.get_data_type() {
            error!(
                "Impossible test domain {:?} contain {:?}, the type are different",
                self.get_data_type(),
                other.get_data_type()
            );
        }

        return self.translation_box.in_box(&other.get_translation());
    }

}


impl fmt::Display for TranslationDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(
            f,
            "dt: {:?}, ti: {}, bi: {}, t: {},",
            self.get_data_type(),
            self.index.topology,
            self.index.element,
            self.translation_box,
        );
    }
}
