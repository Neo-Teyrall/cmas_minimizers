use core::fmt;
use cmas_topology::{AtomicSystem, SystemState};
use super::{Domain, TopologyDomain};

pub struct SystemDomain {
    topology_domain: Vec<TopologyDomain>,
}

impl SystemDomain {
    pub fn new() -> Self {
        return Self {
            topology_domain: Vec::new(),
        };
    }

    pub fn from_state(state: &SystemState)-> Self{
        let mut new_t_domain = Vec::new();
        for t_state in state.get_states(){
            new_t_domain.push(TopologyDomain::from_topology_state(t_state));
        }
        return Self{topology_domain: new_t_domain};
    }

    pub fn from_system(system: &AtomicSystem) -> Self {
        return  Self::from_state(&system.state());
    }

    pub fn get_domain(&self, topology_index: usize, bond_index: usize) -> &Box<dyn Domain> {
        return self.topology_domain[topology_index].get_domain(bond_index);
    }

    pub fn get_mut_domain(&mut self, topology_index: usize, bond_index: usize) -> &mut Box<dyn Domain> {
        return self.topology_domain[topology_index].get_mut_domain(bond_index);
    }

    pub fn get_topology_domain(&self, index: usize) -> &TopologyDomain {
        return  &self.topology_domain[index];
    }
    
    pub fn set_length_radius(&mut self, radius: f64) {
        for domain in &mut self.topology_domain{
            domain.set_length_radius(radius);
        }
    }

    pub fn set_angle_radius(&mut self, radius: f64) {
        for domain in &mut self.topology_domain{
            domain.set_angle_radius(radius);
        }
    }

    pub fn set_dihedral_radius(&mut self, radius: f64){
        for domain in &mut self.topology_domain{
            domain.set_dihedral_radius(radius);
        }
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

