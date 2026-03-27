use core::fmt;
use crate::domain::{Domain, SystemDomain};
use cmas_topology::data_bond::{DataBond, DataType};
use cmas_topology::topology_element::ElementIndex;
use cmas_topology::{AtomicSystem, SystemState};
use cmas_utils::{
    rand::{self, RngCore},
    warning,
};

use super::{sampler::SamplerLocker, Sampler};

pub struct DomainedSampler {
    domain: SystemDomain,
    datas_index: Vec<ElementIndex>,
    lockers: SamplerLocker,
}

impl DomainedSampler {
    pub fn from_domain(domain: SystemDomain) -> Self {
        let mut data_index = Vec::new();
        for element in domain.iter_domain() {
            data_index.push(element.get_indexes().clone());
        }
        
        return Self {
            domain,
            datas_index: data_index,
            lockers: SamplerLocker {
                length: true,
                angle: true,
                dihedral: true,
                translation: true,
                orientation: true,
            },
        };
    }
 
    pub fn remove_index(&mut self, index: &ElementIndex) {
         self.datas_index.retain(|a|!(a.topology == index.topology && a.element == index.element) );
    }

    // --- Locker --------------------------------------------------------------

    pub fn set_lock_length(&mut self, lock_length: bool) {
        self.lockers.length = lock_length;
    }

    pub fn set_lock_angle(&mut self, lock_angle: bool) {
        self.lockers.angle = lock_angle;
    }

    pub fn set_lock_dihedral(&mut self, lock_dihedral: bool) {
        self.lockers.dihedral = lock_dihedral;
    }

    pub fn set_lock_translation(&mut self, lock_translation: bool) {
        self.lockers.translation = lock_translation;
    }

    pub fn set_lock_orientation(&mut self, lock_orientation: bool) {
        self.lockers.orientation = lock_orientation;
    }

    fn sample_bond_d1(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        domain: &dyn Domain,
        lockers: &SamplerLocker,
    ) {
        if !lockers.length {
            let length_domain = domain.get_length_box();
            data.perturb_uniform_length(rng, length_domain.get_min(), length_domain.get_max());
        }
    }

    fn sample_bond_d2(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        domain: &dyn Domain,
        lockers: &SamplerLocker,
    ) {
        if !lockers.length {
            let length_domain = domain.get_length_box();
            data.perturb_uniform_length(rng, length_domain.get_min(), length_domain.get_max());
        }

        if !lockers.angle {
            let angle_domain = domain.get_angle_box();
            data.perturb_uniform_angle(rng, angle_domain.get_center(), angle_domain.get_radius());
        }
    }

    fn sample_bond_d3(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        domain: &dyn Domain,
        lockers: &SamplerLocker,
    ) {
        if !lockers.length {
            let length_domain = domain.get_length_box();
            data.perturb_uniform_length(rng, length_domain.get_min(), length_domain.get_max());
        }

        if !lockers.angle {
            let angle_domain = domain.get_angle_box();
            data.perturb_uniform_angle(rng, angle_domain.get_center(), angle_domain.get_radius());
        }

        if !lockers.dihedral {
            let dihedral_domain = domain.get_dihedral_box();
            data.perturb_uniform_dihedral(
                rng,
                dihedral_domain.get_center(),
                dihedral_domain.get_radius(),
            );
        }
    }

    fn sample_position(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        domain: &dyn Domain,
        lockers: &SamplerLocker,
    ) {
        if !lockers.translation {
            let translation_domain = domain.get_translation_box().get_min_max();
            data.perturb_uniform_translation(
                rng,
                translation_domain.0.x,
                translation_domain.1.x,
                translation_domain.0.y,
                translation_domain.1.y,
                translation_domain.0.z,
                translation_domain.1.z,
            );
        }
    }

    fn sample_orientation(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        domain: &dyn Domain,
        lockers: &SamplerLocker,
    ) {
        if !lockers.orientation {
            let orientation_domain = domain.get_orientation_box();
            data.perturb_gaussian_orientation(
                rng,
                &orientation_domain.get_center(),
                orientation_domain.get_radius(),
            );
        }
    }

    fn sample_data(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        domain: &dyn Domain,
        lockers: &SamplerLocker,
    ) {
        match data.get_data_type() {
            DataType::BondD0 => (),
            DataType::BondD1 => Self::sample_bond_d1(rng, data, domain, lockers),
            DataType::BondD2 => Self::sample_bond_d2(rng, data, domain, lockers),
            DataType::BondD3 => Self::sample_bond_d3(rng, data, domain, lockers),
            DataType::P3D => Self::sample_position(rng, data, domain, lockers),
            DataType::R3D => {
                Self::sample_orientation(rng, data, domain, lockers);
            }
            DataType::Unknow => warning!("Unknow type imposible te sample"),
        }
    }
    pub fn set_domain(&mut self, domain: SystemDomain) {
        self.domain = domain;
    }
}

impl Sampler for DomainedSampler {
    /// Modification de l’état dans la topology
    fn perturb(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem) {
        for data_index in &self.datas_index {
            let topo = system.get_mut_topology(data_index.topology);
            let element = topo.get_mut_bond(data_index.element);
            let data = element.get_mut_bond_data();
            let domain = self
                .domain
                .get_domain(data_index.topology, data_index.element);
            Self::sample_data(rdg, data, domain, &self.lockers);
        }
        system.update();
    }

    /// creation d’un etat et modification de ce dernier.
    fn sample(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem) -> SystemState {
        let mut state = system.state();
        for data_index in &self.datas_index {
            let data = state
                .get_mut_state(data_index.topology)
                .get_mut_data_bond(data_index.element);
            let domain = self
                .domain
                .get_domain(data_index.topology, data_index.element);
            Self::sample_data(rdg, data.as_mut(), domain, &self.lockers);
        }
        return state;
    }

    fn sample_on_set(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        set: Vec<usize>,
    ) -> SystemState {
        let mut state = system.state();
        for index in set {
            let data_index = &self.datas_index[index];
            let data = state
                .get_mut_state(data_index.topology)
                .get_mut_data_bond(data_index.element);
            let domain = self
                .domain
                .get_domain(data_index.topology, data_index.element);
            Self::sample_data(rdg, data.as_mut(), domain, &self.lockers);
        }
        return state;
    }

    fn perturb_on_set(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem, set: Vec<usize>) {
        for index in set {
            let data_index = &self.datas_index[index];
            let topo = system.get_mut_topology(data_index.topology);
            let element = topo.get_mut_bond(data_index.element);
            let data = element.get_mut_bond_data();
            let domain = self
                .domain
                .get_domain(data_index.topology, data_index.element);
            Self::sample_data(rdg, data, domain, &self.lockers);
        }
        system.update();
    }

    fn perturb_on_n_set(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem, n_set: usize) {
        let set = rand::seq::index::sample(rdg, self.datas_index.len(), n_set).into_vec();
        self.perturb_on_set(rdg, system, set);
    }

    fn sample_on_n_set(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        n_set: usize,
    ) -> SystemState {
        let set = rand::seq::index::sample(rdg, self.datas_index.len(), n_set).into_vec();
        return self.sample_on_set(rdg, system, set);
    }
}

impl fmt::Display for DomainedSampler {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut out = String::new();
        for index in &self.datas_index{
            //let d = self.domain.get_domain(index.topology, index.element);
            out += format!("{}:{}, ", index.topology, index.element).as_str();
        } 
        write!(f, "{out}")
    }
}
