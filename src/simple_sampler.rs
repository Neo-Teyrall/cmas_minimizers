// --- The simple sampler ------------------------------------------------------

use cmas_utils::warning;

use cmas_topology::{AtomicSystem, DataBond, DataType, SystemState, TopologyElement};
use rand::{seq::index::sample, RngCore};

use crate::Sampler;

pub struct DataIndex {
    pub bond_index: usize,
    pub topology_index: usize,
}

impl DataIndex {
    pub fn from_topology_element(element: &Box<dyn TopologyElement>) -> Self {
        let new = Self {
            bond_index: element.get_index(),
            topology_index: element.get_topology_index(),
        };
        return new;
    }
}

pub struct SamplerSigma {
    pub length_sigma: f64,
    pub angle_sigma: f64,
    pub dihedral_sigma: f64,
    pub rotation_sigma: f64,
    pub x_sigma: f64,
    pub y_sigma: f64,
    pub z_sigma: f64,
}

pub struct SamplerLocker {
    pub lock_length: bool,
    pub lock_angle: bool,
    pub lock_dihedral: bool,
    pub lock_translation: bool,
    pub lock_orientation: bool,
}

/// This struct get state and randomise the value over all the value;
pub struct SimpleGaussianSampler {
    //system: AtomicSystem,
    datas_index: Vec<DataIndex>,
    sigmas: SamplerSigma,
    lockers: SamplerLocker,
}

impl SimpleGaussianSampler {
    // --- Constructeur --------------------------------------------------------

    pub fn new(
        //  system: &Rc<RefCell<AtomicSystem>>,
        data_index: Vec<DataIndex>,
        length_sigma: f64,
        angle_sigma: f64,
        dihedral_sigma: f64,
        rotation_sigma: f64,
        x_sigma: f64,
        y_sigma: f64,
        z_sigma: f64,
    ) -> Self {
        let sigma = SamplerSigma {
            length_sigma: length_sigma,
            angle_sigma: angle_sigma,
            dihedral_sigma: dihedral_sigma,
            rotation_sigma: rotation_sigma,
            x_sigma: x_sigma,
            y_sigma: y_sigma,
            z_sigma: z_sigma,
        };

        let locker = SamplerLocker {
            lock_length: false,
            lock_angle: false,
            lock_dihedral: false,
            lock_translation: false,
            lock_orientation: false,
        };

        return Self {
            //system: system.clone(),
            datas_index: data_index,
            sigmas: sigma,
            lockers: locker,
        };
    }

    // --- Locker --------------------------------------------------------------

    pub fn set_lock_length(&mut self, lock_length: bool) {
        self.lockers.lock_length = lock_length;
    }

    pub fn set_lock_angle(&mut self, lock_angle: bool) {
        self.lockers.lock_angle = lock_angle;
    }

    pub fn set_lock_dihedral(&mut self, lock_dihedral: bool) {
        self.lockers.lock_dihedral = lock_dihedral;
    }

    pub fn set_lock_translation(&mut self, lock_translation: bool) {
        self.lockers.lock_translation = lock_translation;
    }

    pub fn set_lock_orientation(&mut self, lock_orientation: bool) {
        self.lockers.lock_orientation = lock_orientation;
    }

    // --- Sampling Rule -------------------------------------------------------

    #[allow(unused_variables)]
    fn sample_bond_d0(_rng: &mut dyn rand::RngCore, _data: &mut Box<dyn DataBond>) {}

    fn sample_bond_d1(
        rng: &mut dyn rand::RngCore,
        data: &mut Box<dyn DataBond>,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.lock_length {
            let current_length = data.get_length().get_value();
            data.perturb_gaussian_length(rng, current_length, sigmas.length_sigma);
        }
    }

    fn sample_bond_d2(
        rng: &mut dyn rand::RngCore,
        data: &mut Box<dyn DataBond>,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.lock_length {
            let current_length = data.get_length().get_value();
            data.perturb_gaussian_length(rng, current_length, sigmas.length_sigma);
        }

        if !lockers.lock_angle {
            let current_angle = data.get_angle().get_value();
            data.perturb_gaussian_angle(rng, current_angle, sigmas.angle_sigma);
        }
    }

    fn sample_bond_d3(
        rng: &mut dyn rand::RngCore,
        data: &mut Box<dyn DataBond>,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.lock_length {
            let current_length = data.get_length().get_value();
            data.perturb_gaussian_length(rng, current_length, sigmas.length_sigma);
        }

        if !lockers.lock_angle {
            let current_angle = data.get_angle().get_value();
            data.perturb_gaussian_angle(rng, current_angle, sigmas.angle_sigma);
        }

        if !lockers.lock_dihedral {
            let current_dihedral = data.get_dihedral().get_value();
            data.perturb_gaussian_dihedral(rng, current_dihedral, sigmas.dihedral_sigma);
        }
    }

    fn sample_position(
        rng: &mut dyn rand::RngCore,
        data: &mut Box<dyn DataBond>,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.lock_translation {
            let current_translation = data.get_translation();
            data.perturb_gaussian_translation(
                rng,
                current_translation.x,
                sigmas.x_sigma,
                current_translation.y,
                sigmas.y_sigma,
                current_translation.z,
                sigmas.z_sigma,
            );
        }
    }

    fn sample_orientation(
        rng: &mut dyn rand::RngCore,
        data: &mut Box<dyn DataBond>,
        sigmas: &SamplerSigma,
        lockers: &SamplerLocker,
    ) {
        if !lockers.lock_orientation {
            let current_orientation = data.get_orientation();
            data.perturb_gaussian_orientation(rng, &current_orientation, sigmas.rotation_sigma);
        }
    }

    fn sample_data(
        rng: &mut dyn rand::RngCore,
        data: &mut Box<dyn DataBond>,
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
        //let mut bm_system = self.system.borrow_mut();
        for data_index in &self.datas_index {
            let topo = system.get_mut_topology(data_index.topology_index);
            let element = topo.get_mut_bond(data_index.bond_index);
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
                .get_mut_state(data_index.topology_index)
                .get_mut_data_bond(data_index.bond_index);
            Self::sample_data(rdg, data, &self.sigmas, &self.lockers);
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
                .get_mut_state(data_index.topology_index)
                .get_mut_data_bond(data_index.bond_index);
            Self::sample_data(rdg, data, &self.sigmas, &self.lockers);
        }
        return state;
    }

    fn perturb_on_set(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem, set: Vec<usize>) {
        for index in set {
            let data_index = &self.datas_index[index];
            let topo = system.get_mut_topology(data_index.topology_index);
            let element = topo.get_mut_bond(data_index.bond_index);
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
