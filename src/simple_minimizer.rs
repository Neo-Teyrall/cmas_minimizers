use cmas_energy::AmberEnergyComputer;
use cmas_topology::{AtomicSystem, SystemState};
use rand::{Rng, RngCore};

use crate::{Minimizer, Sampler};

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
            max_iteration: 10000,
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
}

impl Minimizer for SimpleMinimizer {
    fn minimize_state(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        energy_computer: &AmberEnergyComputer,
        sampler: &dyn Sampler,
        state: &SystemState,
    ) -> SystemState {
        system.apply_state(state);
        return self.minimize(rdg, system, energy_computer, sampler);
    }

    fn minimize(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        energy_computer: &AmberEnergyComputer,
        sampler: &dyn Sampler,
    ) -> SystemState {
        // stop criteria
        let mut consecutive_energy_fail: u64 = 0;
        let mut consecutive_metropolis_fail: u64 = 0;
        let mut n_iteration: u64 = 0;

        // Energy
        let mut best_energy: f64 = energy_computer.compute_energy(&system);
        let mut current_energy: f64 = best_energy;

        // States
        let mut current_state = system.state();
        let mut best_state = system.state();

        //println!();

        while self.continue_minimization(
            consecutive_metropolis_fail,
            consecutive_energy_fail,
            n_iteration,
        ) {

            n_iteration += 1;
            // println!(
            //     "MF{}, EF {} ",
            //     consecutive_energy_fail, consecutive_metropolis_fail
            // );
            // perturb
            let new_state = sampler.sample_on_n_set(rdg, system, 1);
            system.apply_state(&new_state);
            // Energy compute
            let new_energy = energy_computer.compute_energy(&system);
            // println!("new energy : {}", new_energy);
            // println!(
            //     "{} < {} : {}",
            //     new_energy,
            //     current_energy,
            //     current_energy - new_energy
            // );
            if new_energy < current_energy {
                let energy_delta = current_energy - new_energy;

                current_energy = new_energy;
                current_state = new_state;

                if current_energy < best_energy {
                    best_energy = current_energy;
                    best_state = current_state.clone();
                }
                if self.energy_success_step < energy_delta {
                    consecutive_energy_fail = 0;
                    consecutive_metropolis_fail = 0;
                } else {
                    consecutive_energy_fail += 1;
                }
            } else {
                let p = rdg.random::<f64>();
                let pm = self.proba_metropolis(new_energy, current_energy);
                // println!("energy fail");
                // println!("{} < {}", pm, p);
                if pm < p {
                    current_state = new_state;
                    current_energy = new_energy;
                    consecutive_metropolis_fail = 0;
                } else {
                    consecutive_metropolis_fail += 1;
                    system.apply_state(&current_state);
                }
            }
        }
        return best_state;
    }
}
