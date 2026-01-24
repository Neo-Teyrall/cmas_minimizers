use cmas_energy::AmberEnergyComputer;
use cmas_topology::{AtomicSystem, SystemState};
use rand::{RngCore};

use crate::Sampler;

pub trait Minimizer: Send + Sync{
    fn minimize(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        energy_computer: &AmberEnergyComputer,
        sampler: &dyn Sampler,
    ) -> SystemState;

    fn minimize_state(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        energy_computer: &AmberEnergyComputer,
        sampler: &dyn Sampler,
        state: &SystemState,
    ) -> SystemState;
}
