// use cmas_topology::{AtomicSystem, DataBond, DataType, SystemState};
// use cmas_utils::{rand::{self, RngCore}, warning};

// use crate::{
//     DataIndex, Sampler, domain::{ Domain, SystemDomain}, simple_sampler::SamplerLocker
// };

// pub struct DomainedSampler {
//     domain: SystemDomain,
//     datas_index: Vec<DataIndex>,
//     lockers: SamplerLocker,
// }
// impl DomainedSampler {
//     fn sample_bond_d1(
//         rng: &mut dyn rand::RngCore,
//         data: &mut Box<dyn DataBond>,
//         domain: &Box<dyn Domain>,
//         lockers: &SamplerLocker,
//     ) {
//         if !lockers.lock_length {
//             let length_domain = domain.get_length_box();
//             data.perturb_uniform_length(rng, length_domain.get_min(), length_domain.get_max());
//         }
//     }

//     fn sample_bond_d2(
//         rng: &mut dyn rand::RngCore,
//         data: &mut Box<dyn DataBond>,
//         domain: &Box<dyn Domain>,
//         lockers: &SamplerLocker,
//     ) {
//         if !lockers.lock_length {
//             let length_domain = domain.get_length_box();
//             data.perturb_uniform_length(rng, length_domain.get_min(), length_domain.get_max());
//         }

//         if !lockers.lock_angle {
//             let angle_domain = domain.get_angle_box();
//             data.perturb_uniform_angle(rng, angle_domain.get_center(), angle_domain.get_radius());
//         }
//     }

//     fn sample_bond_d3(
//         rng: &mut dyn rand::RngCore,
//         data: &mut Box<dyn DataBond>,
//         domain: &Box<dyn Domain>,
//         lockers: &SamplerLocker,
//     ) {
//         if !lockers.lock_length {
//             let length_domain = domain.get_length_box();
//             data.perturb_uniform_length(rng, length_domain.get_min(), length_domain.get_max());
//         }

//         if !lockers.lock_angle {
//             let angle_domain = domain.get_angle_box();
//             data.perturb_uniform_angle(rng, angle_domain.get_center(), angle_domain.get_radius());
//         }

//         if !lockers.lock_dihedral {
//             let dihedral_domain = domain.get_dihedral_box();
//             data.perturb_uniform_dihedral(
//                 rng,
//                 dihedral_domain.get_center(),
//                 dihedral_domain.get_radius(),
//             );
//         }
//     }


//     fn sample_position(
//         rng: &mut dyn rand::RngCore,
//         data: &mut Box<dyn DataBond>,
//         domain: &Box<dyn Domain>,
//         lockers: &SamplerLocker,
//     ) {
//         if !lockers.lock_translation {
//             let translation_domain = domain.get_translation_box().get_min_max();
//             data.perturb_uniform_translation(
//                 rng,
//                 translation_domain.0.x,
//                 translation_domain.1.x,
//                 translation_domain.0.y,
//                 translation_domain.1.y,
//                 translation_domain.0.z,
//                 translation_domain.1.z,
//             );
//         }
//     }

//     fn sample_orientation(
//         rng: &mut dyn rand::RngCore,
//         data: &mut Box<dyn DataBond>,
//         domain: &Box<dyn Domain>,
//         lockers: &SamplerLocker,
//     ) {
//         if !lockers.lock_orientation {
//             let orientation_domain = domain.get_orientation_box();
//             data.perturb_gaussian_orientation(rng, &orientation_domain.get_center(),orientation_domain.get_radius());
//         }
//     }

//     fn sample_data(
//         rng: &mut dyn rand::RngCore,
//         data: &mut Box<dyn DataBond>,
//         domain: &Box<dyn Domain>,
//         lockers: &SamplerLocker,
//     ) {
//         match data.get_data_type() {
//             DataType::BondD0 => (),
//             DataType::BondD1 => Self::sample_bond_d1(rng, data, domain, lockers),
//             DataType::BondD2 => Self::sample_bond_d2(rng, data, domain, lockers),
//             DataType::BondD3 => Self::sample_bond_d3(rng, data, domain, lockers),
//             DataType::P3D => Self::sample_position(rng, data, domain, lockers),
//             DataType::R3D => {
//                 Self::sample_orientation(rng, data, domain, lockers);
//             }
//             DataType::Unknow => warning!("Unknow type imposible te sample"),
//         }
//     }
// }


// impl Sampler for DomainedSampler {
//     /// Modification de l’état dans la topology
//     fn perturb(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem) {
//         for data_index in &self.datas_index {
//             let topo = system.get_mut_topology(data_index.topology_index);
//             let element = topo.get_mut_bond(data_index.bond_index);
//             let data = element.get_mut_bond_data();
//             let domain = self.domain.get_domain(data_index.topology_index, data_index.bond_index);
//             Self::sample_data(rdg, data, domain ,&self.lockers);
//         }
//         system.update();
//     }

//     /// creation d’un etat et modification de ce dernier.
//     fn sample(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem) -> SystemState {
//         let mut state = system.state();
//         for data_index in &self.datas_index {
//             let data = state
//                 .get_mut_state(data_index.topology_index)
//                 .get_mut_data_bond(data_index.bond_index);
//             let domain = self.domain.get_domain(data_index.topology_index, data_index.bond_index);
//             Self::sample_data(rdg, data, domain, &self.lockers);
//         }
//         return state;
//     }

//     fn sample_on_set(
//         &self,
//         rdg: &mut dyn RngCore,
//         system: &mut AtomicSystem,
//         set: Vec<usize>,
//     ) -> SystemState {
//         let mut state = system.state();
//         for index in set {
//             let data_index = &self.datas_index[index];
//             let data = state
//                 .get_mut_state(data_index.topology_index)
//                 .get_mut_data_bond(data_index.bond_index);
//             let domain = self.domain.get_domain(data_index.topology_index, data_index.bond_index);
//             Self::sample_data(rdg, data, domain, &self.lockers);
//         }
//         return state;
//     }

//     fn perturb_on_set(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem, set: Vec<usize>) {
//         for index in set {
//             let data_index = &self.datas_index[index];
//             let topo = system.get_mut_topology(data_index.topology_index);
//             let element = topo.get_mut_bond(data_index.bond_index);
//             let data = element.get_mut_bond_data();
//             let domain = self.domain.get_domain(data_index.topology_index, data_index.bond_index);
//             Self::sample_data(rdg, data, domain, &self.lockers);
//         }
//         system.update();
//     }

//     fn perturb_on_n_set(&self, rdg: &mut dyn RngCore, system: &mut AtomicSystem, n_set: usize) {
//         let set = rand::seq::index::sample(rdg, self.datas_index.len(), n_set).into_vec();
//         self.perturb_on_set(rdg, system, set);
//     }

//     fn sample_on_n_set(
//         &self,
//         rdg: &mut dyn RngCore,
//         system: &mut AtomicSystem,
//         n_set: usize, 
//     ) -> SystemState {
//         let set = rand::seq::index::sample(rdg, self.datas_index.len(), n_set).into_vec();
//         return self.sample_on_set(rdg, system, set);
//     }
// }
