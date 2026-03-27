use cmas_topology::data_bond::DataType;
use cmas_topology::TopologyState;
use cmas_utils::error;
use cmas_utils::nalgebra::Vector3;
use core::fmt;

use crate::domain::Domain;

use super::{DomainBond, OrientationDomain, TranslationDomain};

pub struct TopologyDomain {
    domain: Vec<Box<dyn Domain>>,
    index: usize,
}

impl Clone for TopologyDomain {
    fn clone(&self) -> Self {
        let mut new_domain: Vec<Box<dyn Domain>> = Vec::new();

        for d in &self.domain {
            match d.get_data_type() {
                DataType::BondD0 | DataType::BondD1 | DataType::BondD2 | DataType::BondD3 => {
                    new_domain.push(Box::new(DomainBond::from_domain(d.as_ref())))
                }
                DataType::P3D => new_domain.push(Box::new(TranslationDomain::from_domain(d.as_ref()))),
                DataType::R3D => new_domain.push(Box::new(OrientationDomain::from_domain(d.as_ref()))),
                DataType::Unknow => (),
            }
        }
        return Self {
            domain: new_domain,
            index: self.get_index(),
        };
    }
}

impl TopologyDomain {
    pub fn from_topology_state(state: &TopologyState) -> Self {
        let mut new_domaine: Vec<Box<dyn Domain>> = Vec::new();
        for data in state.get_data_bonds() {
            match data.get_data_type() {
                DataType::BondD0 | DataType::BondD1 | DataType::BondD2 | DataType::BondD3 => {
                    new_domaine.push(Box::new(DomainBond::from_data_bond(data.as_ref())))
                }
                DataType::P3D => {
                    new_domaine.push(Box::new(TranslationDomain::from_data_bond(data.as_ref())))
                }
                DataType::R3D => {
                    new_domaine.push(Box::new(OrientationDomain::from_data_bond(data.as_ref())))
                }
                _ => error!(
                    "Topology domain : from topology state the data type is not cover {:?}",
                    data.get_data_type()
                ),
            }
        }
        let new = Self {
            domain: new_domaine,
            index: state.get_topology_index(),
        };
        return new;
    }

    pub fn interpolate(&self, other: &TopologyDomain, factor: f64) -> TopologyDomain {
        let mut new_domain: Vec<Box<dyn Domain>> = Vec::new();
        for (from_d, to_d) in self.domain.iter().zip(other.domain.iter()) {
            match from_d.get_data_type() {
                DataType::BondD0 | DataType::BondD1 | DataType::BondD2 | DataType::BondD3 => {
                    new_domain.push(Box::new(DomainBond::interpolate(
                        from_d.as_ref(),
                        to_d.as_ref(),
                        factor,
                    )))
                }
                DataType::P3D => {
                    new_domain.push(Box::new(TranslationDomain::interpolate(
                        from_d.as_ref(),
                        to_d.as_ref(),
                        factor,
                    )));
                }
                DataType::R3D => {
                    new_domain.push(Box::new(OrientationDomain::interpolate(
                        from_d.as_ref(),
                        to_d.as_ref(),
                        factor,
                    )));
                }
                _ => error!("TopologyDomain: impossible to interpolate the data type {:?}, option not parametred ", from_d.get_data_type()),
            }
        }
        let new = Self {
            domain: new_domain,
            index: self.index.clone(),
        };
        return new;
    }

    pub fn form_joint(from: &TopologyDomain, other: &TopologyDomain) -> Self {
        let mut new = from.clone();
        new.joint(other);
        return new;
    }

    pub fn joint(&mut self, other: &TopologyDomain){
        for (s_domain, o_domain) in self.domain.iter_mut().zip(other.domain.iter()){
            s_domain.joint(o_domain.as_ref());
        }
    }

    pub fn get_domains(&self) -> &Vec<Box<dyn Domain>> {
        return &self.domain;
    }

    pub fn get_domain(&self, index: usize) -> &dyn Domain {
        return self.domain[index].as_ref();
    }

    pub fn get_mut_domain(&mut self, index: usize) -> &mut dyn Domain {
        return self.domain[index].as_mut();
    }

    pub fn get_index(&self) -> usize {
        return self.index;
    }

    pub fn set_length_radius(&mut self, radius: f64) {
        for data in &mut self.domain {
            match data.get_data_type() {
                DataType::BondD1 | DataType::BondD2 | DataType::BondD3 => {
                    data.get_mut_length_box().set_radius(radius);
                }
                _ => (),
            }
        }
    }

    pub fn set_angle_radius(&mut self, radius: f64) {
        for data in &mut self.domain {
            match data.get_data_type() {
                DataType::BondD2 | DataType::BondD3 => {
                    data.get_mut_angle_box().set_radius(radius);
                }
                _ => (),
            }
        }
    }

    pub fn set_dihedral_radius(&mut self, radius: f64) {
        for data in &mut self.domain {
            match data.get_data_type() {
                DataType::BondD3 => {
                    data.get_mut_dihedral_box().set_radius(radius);
                }
                _ => (),
            }
        }
    }

    pub fn set_translation_radius(&mut self, radius: Vector3<f64>) {
        for data in &mut self.domain {
            match data.get_data_type() {
                DataType::P3D => {
                    data.get_mut_translation_box().set_radius(radius);
                }
                _ => (),
            }
        }
    }

    pub fn set_orientation_radius(&mut self, radius: f64) {
        for data in &mut self.domain {
            match data.get_data_type() {
                DataType::R3D => {
                    data.get_mut_orientation_box().set_radius(radius);
                }
                _ => (),
            }
        }
    }

    pub fn extend(&mut self, state: &TopologyState) -> bool {
        let mut has_extend = false;
        for (data, domain) in state.get_data_bonds().iter().zip(self.domain.iter_mut()) {
            has_extend |= domain.extend(data.as_ref());
        }
        return has_extend;
    }

    pub fn in_domain(&self, state: &TopologyState) -> bool {
        for i in state.get_data_bonds(){
            if !self.get_domain(i.get_index()).in_domain(i.as_ref()){
                return  false;
            }
        }
        return true;
    }
}

impl fmt::Display for TopologyDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        for domain in &self.domain {
            out += format!("{}\n", domain).as_str();
        }
        return write!(f, "{}", out);
    }
}
