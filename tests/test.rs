use cmas_energy::{AmberEnergyComputer, PrmtopParser};
use cmas_minimizers::{DataIndex, Minimizer, Sampler, SimpleGaussianSampler, SimpleMinimizer};
use cmas_topology::{AtomicSystem, DataType, SystemState};
use crossbeam::channel::unbounded;
use rand::{Rng, RngCore, SeedableRng, rngs::{StdRng, ThreadRng}};
use std::{ path::Path, sync::{Arc, Mutex, RwLock}, thread::spawn};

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
            element_index.push(DataIndex::from_topology_element(element));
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
        if element.get_data_type() != DataType::BondD0
            && element.get_data_type() != DataType::BondD1
            && element.get_data_type() != DataType::BondD2
        {
            if element.get_data_type() == DataType::BondD3 {
                let topo_index = element.get_topology_index();
                let atom_index = element.get_atom(1);
                let atom = system.get_atom(topo_index, atom_index);
                if atom.get_name() != "G2" {
                    element_index.push(DataIndex::from_topology_element(element));
                }
                println!("{}", atom);
            }
            {
                element_index.push(DataIndex::from_topology_element(element));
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
    // let minimized_state = minimizer.minimize_state(
    //     &mut random_generator,
    //     &mut system,
    //     &energy_computer,
    //     &sampler,
    //     &state,
    // );
    // system
    //     .save_state(&minimized_state, &Path::new("/tmp/minimized-end.pdb"));
}

#[test]
fn thread_minimized() {
    let mut vec_system: Vec<Arc<RwLock<AtomicSystem>>> = Vec::new();
    let mut vec_energy_computer: Vec<Arc<RwLock<AmberEnergyComputer>>> = Vec::new();
    let mut vec_sampler: Vec<Arc<RwLock<dyn Sampler>>> = Vec::new();
    let mut vec_minimizer: Vec<Arc<RwLock<dyn Minimizer+ Send>>> = Vec::new();
    let mut vec_random_generater: Vec<Arc<RwLock<StdRng>>> = Vec::new();

    let n_thread = 4;

    let molecule_prmtop = "./tests/data/tri_ala.prmtop";
    let molecule_pdb = "./tests/data/tri_ala.pdb";

    for _ in 0..n_thread {
        vec_system.push(Arc::new(RwLock::new( AtomicSystem::load_system(
            molecule_pdb,
        ))));
    }

    let parser = PrmtopParser::from_file(molecule_prmtop);
    for i in 0..n_thread {
        vec_energy_computer.push(Arc::new(RwLock::new(AmberEnergyComputer::from_parser(
            &parser,
            &vec_system[i].read().unwrap(),
        ))));
    }

    let length_sigma = 0.1;
    let angle_sigma = 0.1;
    let dihedral_sigma = 0.4;
    let rotation_sigma = 0.1;
    let x_sigma = 0.01;
    let y_sigma = 0.01;
    let z_sigma = 0.01;

    for i in 0..n_thread {
        let mut element_index: Vec<DataIndex> = Vec::new();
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
                        element_index.push(DataIndex::from_topology_element(element));
                    }
                    println!("{}", atom);
                }
                {
                    element_index.push(DataIndex::from_topology_element(element));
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

        vec_sampler.push(Arc::new(RwLock::new((sampler))));
    }

    for i in 0..n_thread {
        let minimizer =
            SimpleMinimizer::new();
        vec_minimizer.push(Arc::new(RwLock::new(minimizer)));
    }

    for _ in 0..n_thread {
        vec_random_generater.push(Arc::new(RwLock::new(StdRng::from_os_rng())));
    }

    let n_sample = 100;
    let mut vec_to_minimize_state: Vec<SystemState> = Vec::new();

    let (to_minimize_receiver, to_minimize_sender) = unbounded::<SystemState>();
    let (minimized_receiver, minimized_sender) = unbounded::<SystemState>();

    let mut vec_minimized_state: Vec<SystemState> = Vec::new();
    {
        let sampler = vec_sampler[0].read().unwrap();
        let mut rdg = vec_random_generater[0].write().unwrap();
        let mut system = vec_system[0].write().unwrap();
        for _ in 0..n_sample {
            let state =sampler.sample(&mut rdg,&mut system);
            to_minimize_receiver.send(state);
        }
    }

    drop(to_minimize_receiver);
    let mut threads = Vec::new();
    for n_thread in 0..n_thread {
        let to_minimize_sender = to_minimize_sender.clone();
        let minimized_receiver = minimized_receiver.clone();

        let minimizer =  vec_minimizer[n_thread].clone();
        let rng =  vec_random_generater[n_thread].clone();
        let sampler  =vec_sampler[n_thread].clone();
        let system =  vec_system[n_thread].clone();
        let energy_computer = vec_energy_computer[n_thread].clone();
        let t = std::thread::spawn(move || {
            
            while let Ok(state) = to_minimize_sender.recv() {
                
                let minimizer = minimizer.read().unwrap();
                let mut rng = &mut rng.write().unwrap();
                let sampler  =sampler.read().unwrap();
                let mut system = system.write().unwrap();
                let energy_computer = energy_computer.read().unwrap();
                let _ = minimizer.minimize_state(
                    &mut rng,
                    &mut system,
                    &energy_computer,
                    &*sampler,
                    &state);
                
                
            }
            
            
        });
        threads.push(t);
        
        }
    
    for t in threads{
        t.join().unwrap();
    }
 
 
}
