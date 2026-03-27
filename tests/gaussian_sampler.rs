
use cmas_minimizers::{sampler::{Sampler, SimpleGaussianSampler}};
use cmas_topology::{AtomicSystem};
use cmas_topology::topology_element::ElementIndex;
use cmas_topology::data_bond::DataType;
use std::{ path::Path};
use cmas_utils::rand;

#[test]
fn simple_gaussian_sampler() {
    let mut random_generator = Box::new(rand::rng());
    let mut system = AtomicSystem::load_system("./tests/data/di-tri-ala.pdb");
    let mut element_index = Vec::new();
    for element in system.iter_element() {
        if element.get_data_type() != DataType::BondD0
            && element.get_data_type() != DataType::BondD1
            && element.get_data_type() != DataType::BondD2
        {
            element_index.push(ElementIndex::from_element_index(element.get_index()));
        }
    }

    let length_sigma = 0.1;
    let angle_sigma = 0.1;
    let dihedral_sigma = 0.3;
    let rotation_sigma = 0.1;
    let x_sigma = 0.01;
    let y_sigma = 0.01;
    let z_sigma = 0.01;

    let mut sampler = SimpleGaussianSampler::new(
        element_index,
        length_sigma,
        angle_sigma,
        dihedral_sigma,
        rotation_sigma,
        x_sigma,
        y_sigma,
        z_sigma,
    );

    sampler.set_lock_orientation(true);
    sampler.set_lock_translation(true);
    sampler.set_lock_angle(true);
    sampler.set_lock_length(true);
    sampler.set_lock_dihedral(true);

    let center = system.state();
    for i in 1..10 {
        system.apply_state(&center);
        sampler.perturb(&mut random_generator, &mut system);
        system.save(Path::new(&format!("/tmp/sampler-{}.pdb", i)));
    }
}
