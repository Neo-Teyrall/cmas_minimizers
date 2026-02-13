/// this file contain all the utils for samplers

// Imports
use cmas_topology::{AtomicSystem, SystemState};

use cmas_utils::rand::RngCore;




// pub struct DataIndex {
//     pub bond_index: usize,
//     pub topology_index: usize,
// }

// impl DataIndex {
//     pub fn from_topology_element(element: &Box<dyn TopologyElement>) -> Self {
//         let new = Self {
//             bond_index: element.get_index(),
//             topology_index: element.get_topology_index(),
//         };
        
//         return new;
//     }
// }

pub struct SamplerRadius {
    pub length: f64,
    pub angle: f64,
    pub dihedral: f64,
    pub rotation: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub struct SamplerSigma {
    pub length: f64,
    pub angle: f64,
    pub dihedral: f64,
    pub rotation: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub struct SamplerLocker {
    pub length: bool,
    pub angle: bool,
    pub dihedral: bool,
    pub translation: bool,
    pub orientation: bool,
}


// --- traits ------------------------------------------------------------------

pub trait Sampler: Send + Sync {
    /// sample a state without modifing the state on the send topology.
    fn sample(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem) -> SystemState;

    fn sample_on_n_set(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        n_set: usize,
    ) -> SystemState;

    fn sample_on_set(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        set: Vec<usize>,
    ) -> SystemState;

    /// Perturb data in the topology send,
    fn perturb(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem);

    fn perturb_on_set(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem, set: Vec<usize>);

    fn perturb_on_n_set(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem, n_set: usize);
}
