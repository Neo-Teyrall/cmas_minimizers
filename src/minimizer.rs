use cmas_energy::{AmberEnergyComputer, EnergySystemState};
use cmas_topology::{AtomicSystem, SystemState};
use cmas_utils::rand::{RngCore};

use crate::sampler::Sampler;



pub trait Minimizer: Send + Sync{
    fn minimize(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem, 
        energy_computer: &AmberEnergyComputer,
        sampler: &dyn Sampler,
    ) -> EnergySystemState;

    fn minimize_state(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        energy_computer: &AmberEnergyComputer,
        sampler: &dyn Sampler,
        state: &SystemState,
    ) -> EnergySystemState;
}
