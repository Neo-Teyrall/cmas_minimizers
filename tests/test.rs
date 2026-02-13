use cmas_energy::{AmberEnergyComputer, PrmtopParser};
use cmas_minimizers::{ Minimizer, SimpleMinimizer, sampler::{Sampler, SimpleGaussianSampler}};
use cmas_topology::{AtomicSystem, SystemState};
use cmas_topology::topology_element::ElementIndex;
use cmas_topology::data_bond::DataType;
use crossbeam::channel::unbounded;
use cmas_utils::rand::{SeedableRng, rngs::{StdRng}};
use std::{ path::Path, sync::{Arc, RwLock}};
use indicatif::{ProgressBar, ProgressStyle};
use std::sync::atomic::{AtomicUsize, Ordering};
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

#[test]
fn minimize() {
    let mut random_generator = Box::new(rand::rng());
    let mut system = AtomicSystem::load_system("./tests/data/tri_ala.pdb");
    let parser = PrmtopParser::from_file("./tests/data/tri_ala.prmtop");
    let energy_computer = AmberEnergyComputer::from_parser(&parser, &system);

    let mut element_index = Vec::new();

    for element in system.iter_element() {
        if element.get_data_type() !=  DataType::BondD0
            && element.get_data_type() != DataType::BondD1
            && element.get_data_type() != DataType::BondD2
        {
            if element.get_data_type() == DataType::BondD3 {
                let topo_index = element.get_topology_index();
                let atom_index = element.get_atom(1);
                let atom = system.get_atom(topo_index, atom_index);
                if atom.get_name() != "G2" {
                    element_index.push(ElementIndex::from_element_index(element.get_index()));
                }
                println!("{}", atom);
            }
            {
                element_index.push(ElementIndex::from_element_index(element.get_index()));
            }
        }
    }

    let length_sigma = 0.1;
    let angle_sigma = 0.1;
    let dihedral_sigma = 0.4;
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
    sampler.set_lock_angle(false);
    sampler.set_lock_length(false);
    sampler.set_lock_dihedral(false);

    let sampler : Box<dyn Sampler> = Box::new(sampler);

    let sampled_state = sampler.sample(&mut random_generator, &mut system);

    system.apply_state(&sampled_state);
    system.save(&Path::new("/tmp/minimized-start.pdb"));
    let minimizer = SimpleMinimizer::new();
    let state = system.state();
    let minimized_state = minimizer.minimize_state(
        &mut random_generator,
        &mut system,
        &energy_computer,
        &*sampler,
        &state,
    );
    system
        .save_state(&minimized_state, &Path::new("/tmp/minimized-end.pdb"));
}

#[test]
fn thread_minimized() {
    // the threade argument
    let mut vec_system: Vec<Arc<RwLock<AtomicSystem>>> = Vec::new();
    let mut vec_energy_computer: Vec<Arc<RwLock<AmberEnergyComputer>>> = Vec::new();
    let mut vec_sampler: Vec<Arc<RwLock<dyn Sampler>>> = Vec::new();
    let mut vec_minimizer: Vec<Arc<RwLock<dyn Minimizer+ Send>>> = Vec::new();
    let mut vec_random_generater: Vec<Arc<RwLock<StdRng>>> = Vec::new();

    // the number of threads
    let n_thread = 4;

    // the data.
    let molecule_prmtop = "./tests/data/tri_ala.prmtop";
    let molecule_pdb = "./tests/data/tri_ala.pdb";

    // create the systeme
    for _ in 0..n_thread {
        vec_system.push(Arc::new(RwLock::new( AtomicSystem::load_system(
            molecule_pdb,
        ))));
    }

    // create the prmtop border
    let parser = PrmtopParser::from_file(molecule_prmtop);
    for i in 0..n_thread {
        vec_energy_computer.push(Arc::new(RwLock::new(AmberEnergyComputer::from_parser(
            &parser,
            &vec_system[i].read().unwrap(),
        ))));
    }

    // sampler argument
    let length_sigma = 0.1;
    let angle_sigma = 0.1;
    let dihedral_sigma = 0.4;
    let rotation_sigma = 0.1;
    let x_sigma = 0.01;
    let y_sigma = 0.01;
    let z_sigma = 0.01;

    // create sampler 
    for i in 0..n_thread {
        // the element the sampler can sample
        let mut element_index: Vec<ElementIndex> = Vec::new();
        let system = &vec_system[i].read().unwrap();
        for element in system.iter_element() {
            if element.get_data_type() != DataType::BondD0
                && element.get_data_type() != DataType::BondD1
                && element.get_data_type() != DataType::BondD2
            {
                if element.get_data_type() == DataType::BondD3 {
                    let topo_index = element.get_topology_index();
                    let atom_index = element.get_atom(1);
                    let atom = system.get_atom(topo_index, atom_index);
                    if atom.get_name() != "G2" {
                        element_index.push(ElementIndex::from_element_index(element.get_index()));
                    }
                    println!("{}", atom);
                }
                {
                    element_index.push(ElementIndex::from_element_index(element.get_index()));
                }
            }
        }
        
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
        sampler.set_lock_angle(false);
        sampler.set_lock_length(false);
        sampler.set_lock_dihedral(false);

        vec_sampler.push(Arc::new(RwLock::new(sampler)));
    }
    // Create minimizers
    for _ in 0..n_thread {
        let minimizer =
            SimpleMinimizer::new();
        vec_minimizer.push(Arc::new(RwLock::new(minimizer)));
    }

    // Create random generators
    for _ in 0..n_thread {
        vec_random_generater.push(Arc::new(RwLock::new(StdRng::from_os_rng())));
    }

    // create a sample.
    let n_sample = 100;
    let (to_minimize_setter, to_minimize_getter) = unbounded::<SystemState>();
    let (minimized_setter, minimized_getter) = unbounded::<SystemState>();
    {
        let sampler = vec_sampler[0].read().unwrap();
        let mut rdg = vec_random_generater[0].write().unwrap();
        let mut system = vec_system[0].write().unwrap();
        for _ in 0..n_sample {
            let state =sampler.sample(&mut rdg,&mut system);
            to_minimize_setter.send(state).unwrap();
        }
    }
    drop(to_minimize_setter);

    
    let total = n_sample;
    let counter = Arc::new(AtomicUsize::new(0));

    let pb = ProgressBar::new(total as u64);
    pb.set_style(
        ProgressStyle::with_template(
            "[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}"
        )
            .unwrap()
    );

    // launch on thread.
    let mut threads = Vec::new();
    for n_thread in 0..n_thread {
        let to_minimize_getter = to_minimize_getter.clone();
        let minimized_setter = minimized_setter.clone();

        let counter = counter.clone();
        let pb = pb.clone();

        let minimizer =  vec_minimizer[n_thread].clone();
        let rng =  vec_random_generater[n_thread].clone();
        let sampler  =vec_sampler[n_thread].clone();
        let system =  vec_system[n_thread].clone();
        let energy_computer = vec_energy_computer[n_thread].clone();
        let t = std::thread::spawn(move || {

            let minimizer = minimizer.read().unwrap();
            let mut rng = &mut rng.write().unwrap();
            let sampler  =sampler.read().unwrap();
            let mut system = system.write().unwrap();
            let energy_computer = energy_computer.read().unwrap();

            while let Ok(state) = to_minimize_getter.recv() {
                let minimized_state = minimizer.minimize_state(
                    &mut rng,
                    &mut system,
                    &energy_computer,
                    &*sampler,
                    &state);
                minimized_setter.send(minimized_state).unwrap();
                // incrément atomique
                let done = counter.fetch_add(1, Ordering::Relaxed) + 1;
                pb.set_position(done as u64);
            }
        });
        threads.push(t);
        }
    
    // joining the thread
    for t in threads{
        t.join().unwrap();
    }
    println!("minimization terminé");
    drop(minimized_setter);
    println!("copy start");
    // get all results in a vectors
    let mut results = Vec::new();
    while let Ok(state) = minimized_getter.recv() {
        results.push(state);
    }

    println!("copy terminé");

}
