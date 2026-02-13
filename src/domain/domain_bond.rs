use core::fmt;

use cmas_topology::data_bond::{DataBond, DataType};
use cmas_utils::{error};

use crate::domain::{AngleBox, LengthBox};

use super::Domain;

pub struct DomainBond {
    length: LengthBox,
    angle: AngleBox,
    dihedral: AngleBox,

    bond_index: usize,
    topology_index: usize,

    data_type: DataType,
}

impl DomainBond {
    // --- Constructors --------------------------------------------------------

    pub fn new() -> Self {
        return Self {
            length: LengthBox::new(1.0, 0.0),
            angle: AngleBox::new(0.0, 0.0),
            dihedral: AngleBox::new(0.0, 0.0),
            bond_index: 0,
            topology_index: 0,
            data_type: DataType::BondD3,
        };
    }

    pub fn from_data_bond(data: &Box<dyn DataBond>) -> Self {
        let mut new = Self::new();

        new.bond_index = data.get_bond_index();
        new.topology_index = data.get_topology_index();

        match data.get_data_type() {
            DataType::BondD0 => {
                new.data_type = DataType::BondD0;
            }

            DataType::BondD1 => {
                new.data_type = DataType::BondD1;
                new.get_mut_length_box()
                    .set_centre(data.get_length().get_value());
            }

            DataType::BondD2 => {
                new.data_type = DataType::BondD2;
                new.get_mut_length_box()
                    .set_centre(data.get_length().get_value());
                new.get_mut_angle_box().set_center(data.get_angle().get_value());
            }

            DataType::BondD3 => {
                new.data_type = DataType::BondD3;
                new.get_mut_length_box()
                    .set_centre(data.get_length().get_value());
                new.get_mut_angle_box().set_center(data.get_angle().get_value());
                new.get_mut_dihedral_box()
                    .set_center(data.get_dihedral().get_value());
            }

            _ => error!(
                "Try to build a bond element with a wrong type of data.{:?}",
                data.get_data_type()
            ),
        }
        return new;
    }
 
    // --- Setter and getters  -------------------------------------------------

    pub fn set_length_box(&mut self, length_box: LengthBox) -> () {
        self.length = length_box;
    }

    pub fn get_length_box(&self) -> &LengthBox {
        return &self.length;
    }

    pub fn set_dihedral_box(&mut self, dihedral_box: AngleBox) -> () {
        self.dihedral = dihedral_box;
    }

}

impl Domain for DomainBond {
    fn get_data_type(&self) -> DataType {
        match self.data_type {
            DataType::BondD0 => return DataType::BondD0,
            DataType::BondD1 => return DataType::BondD1,
            DataType::BondD2 => return DataType::BondD2,
            DataType::BondD3 => return DataType::BondD3,
            _ => DataType::Unknow,
        }
    }

    fn get_indexes(&self) -> (usize, usize) {
        return (self.topology_index, self.bond_index);
    }

    fn get_length_box(&self) -> &LengthBox {
        return &self.length;
    }

    fn get_angle_box(&self) -> &AngleBox {
        return &self.angle;
    }

    fn get_dihedral_box(&self) -> &AngleBox {
        return &self.dihedral;
    }

    fn get_mut_length_box(&mut self) -> &mut LengthBox {
        return &mut self.length;
    }
    
    fn get_mut_angle_box(&mut self) -> &mut AngleBox {
        return &mut self.angle;
    }

    fn get_mut_dihedral_box(&mut self) -> &mut AngleBox {
        return &mut self.dihedral;
    }
} 



impl fmt::Display for DomainBond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(
            f,
            "dt: {:?}, ti: {}, bi: {}, l: {}, a: {}, d: {} ",
            self.data_type,
            self.topology_index,
            self.bond_index,
            self.length,
            self.angle,
            self.dihedral
        );
    }
}
