use std::{f64::consts::PI, fs::{self, File}, path::Path};
use std::io::Write;
use cmas_minimizers::{domain::{AngleBox, LengthBox, SystemDomain}, sampler::{DomainedSampler,Sampler}};
use cmas_topology::AtomicSystem;
use cmas_utils::rand;
use cmas_variables::Angle;

#[test]
fn length_box() {
    let mut l = LengthBox::new(1.0, 0.1);
    println!("{}", l);
    assert_eq!(l.get_limite(), (0.9,1.1));
    assert_eq!(l.get_max(), 1.1);
    assert_eq!(l.get_min(), 0.9);
    assert!(l.in_box(1.0));
    assert!(!l.in_box(2.0));

    l.extend(0.7);
    println!("{}", l);
    assert!(l.in_box(0.7));

    l.extend(1.3);
    assert!(l.in_box(1.3));

    assert!(!l.in_box(1.4))
}

#[test]
fn angle_box() {
    let  l = AngleBox::new(1.0, 0.1);
    println!("{}", l);
    println!("{:?}",l.get_center());
    println!("{}", l.get_radius());
    assert!( l.in_box(1.0));
    assert!(!l.in_box(2.0));

    let  l = AngleBox::new(5.0, 0.1);
    println!("{}", l);
    println!("{:?}",l.get_center());
    println!("{}", l.get_radius());
    assert!( l.in_box(-1.2));
    assert!(!l.in_box(2.0));


    let mut l = AngleBox::new(0.0,0.5);
    println!("{}", l);
    l.extend(&Angle::new(1.0));
    println!("{}", l);


    let mut l = AngleBox::new(2.0,0.5);
    println!("{}", l);
    l.extend(&Angle::new(-PI+0.5));
    println!("{}", l);

    let mut l = AngleBox::new(1., 0.5);
    println!("{}",l);

    l.extend(&Angle::new(1.0));
    println!("{l}");

    l.extend(&Angle::new(1.6));
    println!("{l}");
    l.extend(&Angle::new(0.2));
    println!("min {}", l.get_min());
    assert!(l.get_min() < 0.201);
    assert!(0.19 < l.get_min());
}

#[test]
fn system_domain() {
    let sys = AtomicSystem::load_system("./tests/data/tri_ala.pdb");
    let mut domain = SystemDomain::from_system(&sys);
    domain.set_length_radius(0.1);
    domain.set_angle_radius(0.3);
    domain.set_dihedral_radius(0.5);

    println!("{}", domain);
}

#[test]
fn join_system_domain() {
    let sys = AtomicSystem::load_system("./tests/data/tri_ala.pdb");
    let mut domain_1 = SystemDomain::from_system(&sys);
    domain_1.set_length_radius(0.1);
    domain_1.set_angle_radius(0.3);
    domain_1.set_dihedral_radius(0.5);

    let mut domain_2 = SystemDomain::from_system(&sys);
    domain_2.set_length_radius(0.2);
    domain_2.set_angle_radius(0.4); 
    domain_2.set_dihedral_radius(0.7);

    let domain = SystemDomain::from_joint(&domain_1, &domain_2);

    println!("{domain}");
}


#[test]
fn sampled_domain() {
    // load system
    let mut  system = AtomicSystem::load_system("./tests/data/dialanine.pdb");

    // create domain
    let mut domain = SystemDomain::from_state(&system.state());
    domain.set_dihedral_radius(0.5);

    let mut sampled_domain = SystemDomain::from_state(&system.state());
    sampled_domain.set_dihedral_radius(0.01);

    // Sampler
    let mut sampler = DomainedSampler::from_domain(domain.clone());
    sampler.set_lock_dihedral(false);

    let mut rdg = rand::rng();

    for i in 0..100{
        let new_state = sampler.sample(&mut rdg, &mut system);
        if sampled_domain.extend(&new_state) {
            println!("extend");
        }
        new_state.save(Path::new(format!("/tmp/sampled_domain/state-{}.state",i).as_str()));
        let path = format!("/tmp/sampled_domain/sampled-{}.csv", i);
        let path = Path::new(path.as_str());
        sampled_domain.save_to_csv(&path, format!("{i}").as_str());
    }
}
