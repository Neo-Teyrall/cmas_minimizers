use core::fmt;

use cmas_topology::data_bond::{DataBond, DataType};
use cmas_topology::topology_element::ElementIndex;
use cmas_utils::error;

use crate::domain::{AngleBox, LengthBox};

use super::Domain;

#[derive(Clone, Copy)]
pub struct DomainBond {
    length: LengthBox,
    angle: AngleBox,
    dihedral: AngleBox,

    index: ElementIndex,

    data_type: DataType,
}

impl DomainBond {
    // --- Constructors --------------------------------------------------------

    pub fn new() -> Self {
        return Self {
            length: LengthBox::new(1.0, 0.0),
            angle: AngleBox::new(0.0, 0.0),
            dihedral: AngleBox::new(0.0, 0.0),
            index: ElementIndex::default(),
            data_type: DataType::BondD3,
        };
    }

    pub fn from_data_bond(data: &dyn DataBond) -> Self {
        let mut new = Self::new();

        new.index.topology = data.get_topology_index();
        new.index.element = data.get_index();

        match data.get_data_type() {
            DataType::BondD0 => {
                new.data_type = DataType::BondD0;
            }

            DataType::BondD1 => {
                new.data_type = DataType::BondD1;
                new.get_mut_length_box()
                    .set_center(data.get_length().get_value());
            }

            DataType::BondD2 => {
                new.data_type = DataType::BondD2;
                new.get_mut_length_box()
                    .set_center(data.get_length().get_value());
                new.get_mut_angle_box()
                    .set_center(data.get_angle().get_value());
            }

            DataType::BondD3 => {
                new.data_type = DataType::BondD3;
                new.get_mut_length_box()
                    .set_center(data.get_length().get_value());
                new.get_mut_angle_box()
                    .set_center(data.get_angle().get_value());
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

    pub fn from_domain(data: &dyn Domain) -> Self {
        let mut new = Self::new();

        new.index = data.get_indexes();

        match data.get_data_type() {
            DataType::BondD0 => {
                new.data_type = DataType::BondD0;
            }

            DataType::BondD1 => {
                new.data_type = DataType::BondD1;
                new.set_length_box(data.get_length_box().clone());
            }

            DataType::BondD2 => {
                new.data_type = DataType::BondD2;
                new.set_length_box(data.get_length_box().clone());
                new.set_angle_box(data.get_angle_box().clone());
            }

            DataType::BondD3 => {
                new.data_type = DataType::BondD3;
                new.set_length_box(data.get_length_box().clone());
                new.set_angle_box(data.get_angle_box().clone());
                new.set_dihedral_box(data.get_dihedral_box().clone());
            }

            _ => error!(
                "Try to build a bond element with a wrong type of data.{:?}",
                data.get_data_type()
            ),
        }
        return new;
    }

    pub fn from_joint(from: &dyn Domain, other: &dyn Domain) -> Self {
        if from.get_data_type() != other.get_data_type() {
            error!(
                "Impossible to joint {:?} and {:?}, the type are different",
                from.get_data_type(),
                other.get_data_type()
            );
        }

        let mut new = Self::from_domain(from);
        new.joint(other);
        return new;
    }

    // --- Setter and getters  -------------------------------------------------

    pub fn set_length_box(&mut self, length_box: LengthBox) -> () {
        self.length = length_box;
    }

    pub fn get_length_box(&self) -> &LengthBox {
        return &self.length;
    }

    pub fn set_angle_box(&mut self, angle_box: AngleBox) -> () {
        self.angle = angle_box;
    }

    pub fn set_dihedral_box(&mut self, dihedral_box: AngleBox) -> () {
        self.dihedral = dihedral_box;
    }

    pub fn interpolate(from: &dyn Domain, other: &dyn Domain, factor: f64) -> Self {
        if other.get_data_type() != from.get_data_type() {
            error!(
                "Try to interpolate a the domain of {:?} with {:?}",
                from.get_data_type(),
                other.get_data_type()
            );
        }

        let mut new = Self::new();
        match other.get_data_type() {
            DataType::BondD0 => {
                new.data_type = DataType::BondD0;
            }
            DataType::BondD1 => {
                new.data_type = DataType::BondD1;
                new.length = from
                    .get_length_box()
                    .interpolate(other.get_length_box(), factor);
            }
            DataType::BondD2 => {
                new.data_type = DataType::BondD2;
                new.length = from
                    .get_length_box()
                    .interpolate(other.get_length_box(), factor);
                new.angle = from
                    .get_angle_box()
                    .interpolate(other.get_angle_box(), factor);
            }
            DataType::BondD3 => {
                new.data_type = DataType::BondD3;
                new.length = from
                    .get_length_box()
                    .interpolate(other.get_length_box(), factor);
                new.angle = from
                    .get_angle_box()
                    .interpolate(other.get_angle_box(), factor);
                new.dihedral = from
                    .get_dihedral_box()
                    .interpolate(other.get_dihedral_box(), factor);
            }
            _ => error!("The Interpolation faile cause an unknow type of data is use"),
        }
        new.index = from.get_indexes().clone();
        return new;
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

    fn get_indexes(&self) -> ElementIndex {
        return self.index;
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

    fn in_domain(&self, other: &dyn DataBond) -> bool {
        if self.data_type != other.get_data_type() {
            error!(
                "Try to verify if in domain between tow dfferent domain ({:?}, {:?})",
                self.data_type,
                other.get_data_type()
            );
        }
        match self.data_type {
            DataType::BondD0 => return true,
            DataType::BondD1 => return self.length.in_box(other.get_length().get_value()),
            DataType::BondD2 => {
                return self.length.in_box(other.get_length().get_value())
                    && self.angle.in_box(other.get_angle().get_value())
            }
            DataType::BondD3 => {
                return self.length.in_box(other.get_length().get_value())
                    && self.angle.in_box(other.get_angle().get_value())
                    && self.dihedral.in_box(other.get_dihedral().get_value())
            },
            _ => error!("Test in_domain for an unknow type {:?}", self.data_type)
        }
    }

    fn extend(&mut self, data: &dyn DataBond) -> bool {
        if self.data_type != data.get_data_type() {
            error!(
                "Try to extand a the domain of {:?} with {:?}",
                self.data_type,
                data.get_data_type()
            );
        }

        match data.get_data_type() {
            DataType::BondD0 => return false,
            DataType::BondD1 => return self.length.extend(data.get_length().get_value()),
            DataType::BondD2 => {
                return self.length.extend(data.get_length().get_value())
                    || self.angle.extend(data.get_angle())
            }
            DataType::BondD3 => {
                let mut has_extend = false;
                has_extend |= self.length.extend(data.get_length().get_value());
                has_extend |= self.angle.extend(data.get_angle());
                has_extend |= self.dihedral.extend(data.get_dihedral());

                return  has_extend;
            }

            _ => error!(" The domain extand fail, wrong data type"),
        }
    }

    fn joint(&mut self, other: &dyn Domain) {
        if self.get_data_type() != other.get_data_type() {
            error!(
                "Impossible to joint {:?} and {:?}, the type are different",
                self.get_data_type(),
                other.get_data_type()
            );
        }

        match self.get_data_type() {
            DataType::BondD0 => (),
            DataType::BondD1 => self.length.joint(other.get_length_box()),
            DataType::BondD2 => {
                self.length.joint(other.get_length_box());
                self.angle.joint(other.get_angle_box());
            }
            DataType::BondD3 => {
                self.length.joint(other.get_length_box());
                self.angle.joint(other.get_angle_box());
                self.dihedral.joint(other.get_dihedral_box());
            }
            _ => error!(
                "Try to joint domain of not supported type ({:?})",
                self.get_data_type()
            ),
        }
    }
}

impl fmt::Display for DomainBond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(
            f,
            "dt: {:?}, ti: {}, bi: {}, l: {}, a: {}, d: {} ",
            self.data_type,
            self.index.topology,
            self.index.element,
            self.length,
            self.angle,
            self.dihedral
        );
    }
}
