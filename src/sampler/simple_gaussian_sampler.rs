// --- The simple sampler ------------------------------------------------------

use core::fmt;

use cmas_utils::warning;
use cmas_utils::rand;
use cmas_topology::{AtomicSystem, SystemState};
use cmas_topology::data_bond::{DataBond, DataType};
use cmas_utils::rand::{seq::index::sample, RngCore};
use cmas_topology::topology_element::ElementIndex;

use crate::domain::SystemDomain;

use super::Sampler;
use super::sampler::SamplerLocker;
use super::sampler::SamplerSigma;


/// This struct get state and randomise the value over all the value;
pub struct SimpleGaussianSampler {
    datas_index: Vec<ElementIndex>,
    sigmas: SamplerSigma,
    lockers: SamplerLocker,
}

impl Clone for SimpleGaussianSampler{
    fn clone(&self) -> Self {
        return Self { datas_index: self.datas_index.clone(), sigmas: self.sigmas.clone(), lockers: self.lockers.clone() };
    }
}
impl SimpleGaussianSampler {


    pub fn from_domain(domain: SystemDomain) -> Self {
        let mut data_index = Vec::new();
        for element in domain.iter_domain() {
            data_index.push(element.get_indexes().clone());
        }
        let sigma = SamplerSigma {
            length: 0.0,
            angle: 0.0,
            dihedral: 0.0,
            rotation: 0.0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        
        return Self {
            datas_index: data_index,
            sigmas: sigma,
            lockers: SamplerLocker {
                length: true,
                angle: true,
                dihedral: true,
                translation: true,
                orientation: true,
            },
        };
    }
    

    // --- Constructeur --------------------------------------------------------

    pub fn new(
        //  system: &Rc<RefCell<AtomicSystem>>,
        data_index: Vec<ElementIndex>,
        length_sigma: f64,
        angle_sigma: f64,
        dihedral_sigma: f64,
        rotation_sigma: f64,
        x_sigma: f64,
        y_sigma: f64,
        z_sigma: f64,
    ) -> Self {
        let sigma = SamplerSigma {
            length: length_sigma,
            angle: angle_sigma,
            dihedral: dihedral_sigma,
            rotation: rotation_sigma,
            x: x_sigma,
            y: y_sigma,
            z: z_sigma,
        };

        let locker = SamplerLocker {
            length: false,
            angle: false,
            dihedral: false,
            translation: false,
            orientation: false,
        };

        return Self {
            //system: system.clone(),
            datas_index: data_index,
            sigmas: sigma,
            lockers: locker,
        };
    }

    pub fn remove_index(&mut self, index: &ElementIndex) {
        self.datas_index.retain(|a|!(a.topology == index.topology && a.element == index.element) );
    }

    // --- Locker --------------------------------------------------------------

    pub fn set_length_sigma(&mut self, sigma: f64) -> () {
        self.sigmas.length = sigma;
    }

    pub fn set_angle_sigma(&mut self, sigma: f64) -> () {
        self.sigmas.angle = sigma;
    }
    pub fn set_dihedral_sigma(&mut self, sigma: f64) -> () {
        self.sigmas.dihedral = sigma;
    }


    pub fn set_x_sigma(&mut self, sigma: f64) -> () {
        self.sigmas.x = sigma;
    }

    pub fn set_y_sigma(&mut self, sigma: f64) -> () {
        self.sigmas.y = sigma;
    }
    pub fn set_z_sigma(&mut self, sigma: f64) -> () {
        self.sigmas.z = sigma;
    }


    pub fn set_rotation_sigma(&mut self, sigma: f64) -> () {
        self.sigmas.rotation = sigma;
    }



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

    // --- Sampling Rule -------------------------------------------------------

    #[allow(unused_variables)]
    fn sample_bond_d0(_rng: &mut dyn rand::RngCore, _data: &mut dyn DataBond) {}

    fn sample_bond_d1(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.length {
            let current_length = data.get_length().get_value();
            data.perturb_gaussian_length(rng, current_length, sigmas.length);
        }
    }

    fn sample_bond_d2(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.length {
            let current_length = data.get_length().get_value();
            data.perturb_gaussian_length(rng, current_length, sigmas.length);
        }

        if !lockers.angle {
            let current_angle = data.get_angle().get_value();
            data.perturb_gaussian_angle(rng, current_angle, sigmas.angle);
        }
    }

    fn sample_bond_d3(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.length {
            let current_length = data.get_length().get_value();
            data.perturb_gaussian_length(rng, current_length, sigmas.length);
        }

        if !lockers.angle {
            let current_angle = data.get_angle().get_value();
            data.perturb_gaussian_angle(rng, current_angle, sigmas.angle);
        }

        if !lockers.dihedral {
            let current_dihedral = data.get_dihedral().get_value();
            data.perturb_gaussian_dihedral(rng, current_dihedral, sigmas.dihedral);
        }
    }

    fn sample_position(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.translation {
            let current_translation = data.get_translation();
            data.perturb_gaussian_translation(
                rng,
                current_translation.x,
                sigmas.x,
                current_translation.y,
                sigmas.y,
                current_translation.z,
                sigmas.z,
            );
        }
    }

    fn sample_orientation(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.orientation {
            let current_orientation = data.get_orientation();
            data.perturb_gaussian_orientation(rng, &current_orientation, sigmas.rotation);
        }
    }

    fn sample_data(
        rng: &mut dyn rand::RngCore,
        data: &mut dyn DataBond,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        match data.get_data_type() {
            DataType::BondD0 => Self::sample_bond_d0(rng, data),
            DataType::BondD1 => Self::sample_bond_d1(rng, data, sigmas, lockers),
            DataType::BondD2 => Self::sample_bond_d2(rng, data, sigmas, lockers),
            DataType::BondD3 => Self::sample_bond_d3(rng, data, sigmas, lockers),
            DataType::P3D => Self::sample_position(rng, data, sigmas, lockers),
            DataType::R3D => {
                Self::sample_orientation(rng, data, sigmas, lockers);
            }
            DataType::Unknow => warning!("Unknow type imposible te sample"),
        }
    }
}

impl Sampler for SimpleGaussianSampler {
    /// Modification de l’état dans la topology
    fn perturb(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem) {
        for data_index in &self.datas_index {
            let topo = system.get_mut_topology(data_index.topology);
            let element = topo.get_mut_bond(data_index.element);
            let data = element.get_mut_bond_data();
            Self::sample_data(rdg, data, &self.sigmas, &self.lockers);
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
            Self::sample_data(rdg, data.as_mut(), &self.sigmas, &self.lockers);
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
            Self::sample_data(rdg, data.as_mut(), &self.sigmas, &self.lockers);
        }
        return state;
    }

    fn perturb_on_set(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem, set: Vec<usize>) {
        for index in set {
            let data_index = &self.datas_index[index];
            let topo = system.get_mut_topology(data_index.topology);
            let element = topo.get_mut_bond(data_index.element);
            let data = element.get_mut_bond_data();
            Self::sample_data(rdg, data, &self.sigmas, &self.lockers);
        }
        system.update();
    }

    fn perturb_on_n_set(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem, n_set: usize) {
        let set = sample(rdg, self.datas_index.len(), n_set).into_vec();
        self.perturb_on_set(rdg, system, set);
    }

    fn sample_on_n_set(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        n_set: usize,
    ) -> SystemState {
        let set = sample(rdg, self.datas_index.len(), n_set).into_vec();
        return self.sample_on_set(rdg, system, set);
    }
}


impl fmt::Display for SimpleGaussianSampler {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "");
    }
}
