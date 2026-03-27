use super::{Domain, TopologyDomain};
use std::io::Write;
use cmas_topology::{data_bond::DataType, AtomicSystem, SystemState};
use cmas_utils::nalgebra::{Vector3};
use core::fmt;
use std::{fs::{self, File}, path::Path};

#[derive(Clone)]
pub struct SystemDomain {
    topology_domain: Vec<TopologyDomain>,
}

impl SystemDomain {
    pub fn new() -> Self {
        return Self {
            topology_domain: Vec::new(),
        };
    }

    pub fn from_state(state: &SystemState) -> Self {
        let mut new_t_domain = Vec::new();
        for t_state in state.get_states() {
            new_t_domain.push(TopologyDomain::from_topology_state(t_state));
        }
        return Self {
            topology_domain: new_t_domain,
        };
    }

    pub fn from_system(system: &AtomicSystem) -> Self {
        return Self::from_state(&system.state());
    }

    pub fn inerpolate(&self, other: &Self, factor: f64) -> Self {
        let mut new_t_domain = Vec::new();
        for (from_t_state, to_t_state) in self
            .topology_domain
            .iter()
            .zip(other.topology_domain.iter())
        {
            new_t_domain.push(from_t_state.interpolate(to_t_state, factor));
        }
        return Self {
            topology_domain: new_t_domain,
        };
    }

    pub fn from_joint(from: &SystemDomain, other: &SystemDomain) -> Self {
        let mut new = from.clone();
        new.joint(other);
        return new;
    }

    pub fn joint(&mut self, other: &SystemDomain) {
        for (s_domain, o_domain) in self
            .topology_domain
            .iter_mut()
            .zip(other.topology_domain.iter())
        {
            s_domain.joint(o_domain);
        }
    }

    pub fn iter_domain(&self) -> impl Iterator<Item = &Box<dyn Domain>> {
        return self
            .topology_domain
            .iter()
            .flat_map(|t| t.get_domains().iter());
    }

    pub fn get_domain(&self, topology_index: usize, bond_index: usize) -> &dyn Domain {
        return self.topology_domain[topology_index].get_domain(bond_index);
    }

    pub fn get_mut_domain(&mut self, topology_index: usize, bond_index: usize) -> &mut dyn Domain {
        return self.topology_domain[topology_index].get_mut_domain(bond_index);
    }

    pub fn get_topology_domain(&self, index: usize) -> &TopologyDomain {
        return &self.topology_domain[index];
    }

    pub fn set_length_radius(&mut self, radius: f64) {
        for domain in &mut self.topology_domain {
            domain.set_length_radius(radius);
        }
    }

    pub fn set_angle_radius(&mut self, radius: f64) {
        for domain in &mut self.topology_domain {
            domain.set_angle_radius(radius);
        }
    }

    pub fn set_dihedral_radius(&mut self, radius: f64) {
        for domain in &mut self.topology_domain {
            domain.set_dihedral_radius(radius);
        }
    }

    pub fn set_translation_radius(&mut self, radius: Vector3<f64>) {
        for domain in &mut self.topology_domain {
            domain.set_translation_radius(radius);
        }
    }

    pub fn set_orientation_radius(&mut self, radius: f64) {
        for domain in &mut self.topology_domain {
            domain.set_orientation_radius(radius);
        }
    }

    pub fn extend(&mut self, state: &SystemState) -> bool {
        let mut has_extend = false;
        for (domain, t_state) in self
            .topology_domain
            .iter_mut()
            .zip(state.get_states().iter())
        {
            has_extend |= domain.extend(t_state);
        }
        return has_extend;
    }

    pub fn in_domain(&self, state: &SystemState) -> bool {
        for i in state.get_states() {
            if !self.topology_domain[i.get_topology_index()].in_domain(i){
                return false;
            }
        }
        return true;
    }

    pub fn save_to_csv(&self, path: &Path, id: &str){
        if let Some(parent) = path.parent(){
            _ = fs::create_dir_all(parent);
        }
        
        if let Ok(mut fichier) = File::create(path){
            _ = fichier.write(self.to_csv(id, true).as_bytes());
        }else {
            cmas_utils::warning!("Imposible de creer le fichier {}", path.to_str().unwrap());
        }
    }

    pub fn to_csv(&self, id: &str, header: bool) -> String {
        let mut out = String::new();

        if header {
            out += "id,t_id,e_id,type,center,radius\n";
        }

        for topology_domain in self.topology_domain.iter() {
            for topology_element in topology_domain.get_domains().iter() {
                match topology_element.get_data_type() {
                    DataType::BondD0 => (),
                    DataType::BondD1 => {
                        out += format!(
                            "{},{},{},{},{},{}\n",
                            id,
                            topology_element.get_indexes().topology,
                            topology_element.get_indexes().element,
                            "l",
                            topology_element.get_length_box().get_center(),
                            topology_element.get_length_box().get_radius()
                        )
                            .as_str();
                    }
                    DataType::BondD2 => {
                        out += format!(
                            "{},{},{},{},{},{}\n",
                            id,
                            topology_element.get_indexes().topology,
                            topology_element.get_indexes().element,
                            "l",
                            topology_element.get_length_box().get_center(),
                            topology_element.get_length_box().get_radius()
                        )
                            .as_str();
                        out += format!(
                            "{},{},{},{},{},{}\n",
                            id,
                            topology_element.get_indexes().topology,
                            topology_element.get_indexes().element,
                            "a",
                            topology_element.get_angle_box().get_center(),
                            topology_element.get_angle_box().get_radius()
                        )
                            .as_str();
                    },
                    DataType::BondD3 => {
                        out += format!(
                            "{},{},{},{},{},{}\n",
                            id,
                            topology_element.get_indexes().topology,
                            topology_element.get_indexes().element,
                            "l",
                            topology_element.get_length_box().get_center(),
                            topology_element.get_length_box().get_radius()
                        )
                            .as_str();
                        out += format!(
                            "{},{},{},{},{},{}\n",
                            id,
                            topology_element.get_indexes().topology,
                            topology_element.get_indexes().element,
                            "a",
                            topology_element.get_angle_box().get_center(),
                            topology_element.get_angle_box().get_radius()
                        )
                            .as_str();
                        out += format!(
                            "{},{},{},{},{},{}\n",
                            id,
                            topology_element.get_indexes().topology,
                            topology_element.get_indexes().element,
                            "d",
                            topology_element.get_dihedral_box().get_center(),
                            topology_element.get_dihedral_box().get_radius()
                        )
                            .as_str();
                    },
                    DataType::P3D => 
                        out += format!(
                            "{},{},{},{},({};{};{}),({};{};{})\n",
                            id,
                            topology_element.get_indexes().topology,
                            topology_element.get_indexes().element,
                            "t",
                            topology_element.get_translation_box().get_center().x,
                            topology_element.get_translation_box().get_center().y,
                            topology_element.get_translation_box().get_center().z,
                            topology_element.get_translation_box().get_radius().x,
                            topology_element.get_translation_box().get_radius().y,
                            topology_element.get_translation_box().get_radius().z,
                        )
                        .as_str()
                     ,
                    DataType::R3D => out += format!(
                        "{},{},{},{},({};{};{};{}),{}\n",
                        id,
                        topology_element.get_indexes().topology,
                        topology_element.get_indexes().element,
                        "o",
                        topology_element.get_orientation_box().get_center().get_quaternion().i,
                        topology_element.get_orientation_box().get_center().get_quaternion().j,
                        topology_element.get_orientation_box().get_center().get_quaternion().k,
                        topology_element.get_orientation_box().get_center().get_quaternion().w,
                        topology_element.get_orientation_box().get_radius(),
                    )
                        .as_str(),
                    DataType::Unknow => (),
                }
            }
        }

        return out;
    }
}
impl fmt::Display for SystemDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        for domain in &self.topology_domain {
            out += format!("{}\n", domain).as_str();
        }
        return write!(f, "{}", out);
    }
}
