
use std::fmt::Display;

use cmas_topology::data_bond::DataType;

use cmas_utils::error;

use super::{AngleBox, LengthBox, OrientationBox, TranslationBox};

pub trait Domain: Send + Sync + Display {
    fn get_data_type(&self) -> DataType {
        return  DataType::Unknow;
    }
 
    fn get_length_box(&self) -> &LengthBox {
        error!("Domain : get_length_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_mut_length_box(&mut self) ->&mut LengthBox {
        error!("Domain : get_mut_length_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_angle_box(&self) -> &AngleBox {
        error!("Domain : get_angle_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_mut_angle_box(&mut self) -> &mut AngleBox {
        error!("Domain : get_mut_angle_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_dihedral_box(&self) -> &AngleBox {
        error!("Domain : get_dihedral_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_mut_dihedral_box(&mut self) -> &mut AngleBox {
        error!("Domain : get_mut_dihedral_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_orientation_box(&self) -> &OrientationBox{
        error!("Domain : get_orientation_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_mut_orientation_box(&mut self) -> &mut OrientationBox{
        error!("Domain : get_mut_orientation_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_translation_box(&self) -> &TranslationBox{
        error!("Domain : get_translation_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_mut_translation_box(&mut self) -> &mut TranslationBox{
        error!("Domain : get_mut_translation_box is not implemented for {:?}", self.get_data_type());
    }

    fn get_indexes(&self) -> (usize, usize) {
        error!("Domain : get_index in not implemented for {:?}", self.get_data_type());
    }

}

