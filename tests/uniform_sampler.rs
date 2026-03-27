use std::path::Path;

use cmas_minimizers::{domain::{self, SystemDomain}, sampler::{DomainedSampler, Sampler}};
use cmas_topology::AtomicSystem;
use cmas_utils::rand;

#[test]
fn test_name() {
    // load system
    let mut  system = AtomicSystem::load_system("./tests/data/dialanine.pdb");

    // create domain
    let mut domain = SystemDomain::from_state(&system.state());
    domain.set_dihedral_radius(0.5);


    // Sampler
    let mut sampler = DomainedSampler::from_domain(domain.clone());
    sampler.set_lock_dihedral(false);

    let mut rdg = rand::rng();

    let state = sampler.sample(&mut rdg, &mut system);
    for i in 0..100{
        let new_state = sampler.sample(&mut rdg, &mut system);
        new_state.save(Path::new(format!("/tmp/domain_sampling/state-{}.state",i).as_str()));
    }
}
