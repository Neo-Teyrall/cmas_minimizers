use cmas_topology::{AtomicSystem, SystemState};
use cmas_utils::rand::RngCore;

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
