use cmas_energy::{AmberEnergyComputer, EnergySystemState};
use cmas_topology::{AtomicSystem, SystemState};
use cmas_utils::rand::{Rng, RngCore};

use crate::{Minimizer, sampler::Sampler};

pub struct SimpleMinimizer {
    temperature: f64,
    max_consecutive_metropolis_fail: u64,
    max_consecutive_energy_fail: u64,
    max_iteration: u64,
    energy_success_step: f64,
}

impl SimpleMinimizer {
    pub fn new() -> Self {
        let new = Self {
            temperature: 300.1,
            max_consecutive_metropolis_fail: 100,
            max_consecutive_energy_fail: 100,
            max_iteration: 1000,
            energy_success_step: 0.01,
        };
        return new;
    }

    /// test if the minimization has to continue;
    fn continue_minimization(
        &self,
        consecutive_metropolis_fail: u64,
        consecutive_energy_fail: u64,
        n_iteration: u64,
    ) -> bool {
        if self.max_consecutive_metropolis_fail < consecutive_metropolis_fail {
            return false;
        }

        if self.max_consecutive_energy_fail < consecutive_energy_fail {
            return false;
        }

        if self.max_iteration < n_iteration {
            return false;
        }
        return true;
    }

    const COEF_METROPOLIS: f64 = 0.0019872041;
    /// Compute the metropolis probability.
    fn proba_metropolis(&self, local_energy: f64, current_energy: f64) -> f64 {
        return (local_energy - current_energy).exp() / (Self::COEF_METROPOLIS * self.temperature);
    }

    pub fn set_temperature(&mut self, temperature: f64) -> () {
        self.temperature = temperature;
    }

    pub fn set_max_consecutive_metropolis_fail(&mut self, max_consecutive_metropolis_fail: u64) -> () {
        self.max_consecutive_metropolis_fail = max_consecutive_metropolis_fail;
    }

    pub fn set_max_consecutive_energy_fail(&mut self, max_consecutive_energy_fail: u64) -> () {
        self.max_consecutive_energy_fail = max_consecutive_energy_fail;
    }

    pub fn set_max_iteration(&mut self, max_iteration: u64) -> () {
        self.max_iteration = max_iteration;
    }

    pub fn set_energy_step(&mut self, energy_success_step: f64) -> () {
        self.energy_success_step = energy_success_step;
    }



}

impl Minimizer for SimpleMinimizer {





    fn minimize_state(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        energy_computer: &AmberEnergyComputer,
        sampler: &dyn Sampler,
        state: &SystemState,
    ) -> EnergySystemState {
        system.apply_state(state);
        return self.minimize(rdg, system, energy_computer, sampler);
    }

    fn minimize(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        energy_computer: &AmberEnergyComputer,
        sampler: &dyn Sampler,
    ) -> EnergySystemState {
        // stop criteria
        let mut consecutive_energy_fail: u64 = 0;
        let mut consecutive_metropolis_fail: u64 = 0;
        let mut n_iteration: u64 = 0;

        // Energy
        let mut best = EnergySystemState::new(system.state(), energy_computer.compute_energy(&system));
        
        let mut current = EnergySystemState::new(system.state(), energy_computer.compute_energy(&system));
            

        //println!("Minimization start");
        while self.continue_minimization(
            consecutive_metropolis_fail,
            consecutive_energy_fail,
            n_iteration,
        ) {

            n_iteration += 1;

            // perturb
            let new_state = sampler.sample_on_n_set(rdg, system, 1);
            // Energy compute
            let new_energy = energy_computer.compute_energy_state(system, &new_state);
            if new_energy < current.energy {
                let energy_delta = current.energy - new_energy;
                current.energy = new_energy;
                current.state = new_state;

                if current.energy < best.energy {
                    best.energy = current.energy;
                    best.state = current.state.clone();
                }
                if self.energy_success_step < energy_delta {
                    consecutive_energy_fail = 0;
                    consecutive_metropolis_fail = 0;
                } else {
                    consecutive_energy_fail += 1;
                }
            } else {
                let p = rdg.random::<f64>();
                let pm = self.proba_metropolis(new_energy, current.energy);

                if pm < p {
                    current.state = new_state;
                    current.energy = new_energy;
                    consecutive_metropolis_fail = 0;
                } else {
                    consecutive_metropolis_fail += 1;
                    system.apply_state(&current.state);
                }
            }
        }
        return best;
    }
}
