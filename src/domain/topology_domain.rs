use core::fmt;
use cmas_topology::TopologyState;
use cmas_topology::data_bond::DataType;
use cmas_utils::error;

use crate::domain::Domain;

use super::{DomainBond, OrientationDomain, TranslationDomain};

pub struct TopologyDomain {
    domain: Vec<Box<dyn Domain>>,
    index: usize,
}

impl TopologyDomain {
    pub fn from_topology_state(state: &TopologyState) -> Self {
        let mut new_domaine: Vec<Box<dyn Domain>> = Vec::new();
        for data in state.get_data_bonds() {
            match data.get_data_type() {
                DataType::BondD0 | DataType::BondD1 | DataType::BondD2 | DataType::BondD3 => {
                    new_domaine.push(Box::new(DomainBond::from_data_bond(data)))
                }
                DataType::P3D => {
                    new_domaine.push(Box::new(TranslationDomain::from_data_bond(data)))
                }
                DataType::R3D => {
                    new_domaine.push(Box::new(OrientationDomain::from_data_bond(data)))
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

    pub fn get_domains(&self) -> &Vec<Box<dyn Domain>> {
        return &self.domain;
    }

    pub fn get_domain(&self, index: usize) -> &Box<dyn Domain> {
        return &self.domain[index];
    }

    pub fn get_mut_domain(&mut self, index: usize) -> &mut Box<dyn Domain> {
        return &mut self.domain[index];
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
