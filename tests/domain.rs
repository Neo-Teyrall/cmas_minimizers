use cmas_minimizers::domain::{AngleBox, LengthBox, SystemDomain};
use cmas_topology::AtomicSystem;

#[test]
fn length_box() {
    let  l = LengthBox::new(1.0, 0.1);
    println!("{}", l);
    println!("{:?}",l.get_limite());
    println!("{}", l.get_max());
    println!("{}", l.get_min());
    println!("{:?}", l.in_box(1.0));
    println!("{:?}", l.in_box(2.0));
}

#[test]
fn angle_box() {
    let  l = AngleBox::new(1.0, 0.1);
    println!("{}", l);
    println!("{:?}",l.get_center());
    println!("{}", l.get_radius());
    println!("{:?}", l.in_box(1.0));
    println!("{:?}", l.in_box(2.0));

    let  l = AngleBox::new(5.0, 0.1);
    println!("{}", l);
    println!("{:?}",l.get_center());
    println!("{}", l.get_radius());
    println!("{:?}", l.in_box(1.0));
    println!("{:?}", l.in_box(2.0));
}

#[test]
fn topology_domain() {
    let sys = AtomicSystem::load_system("./tests/data/tri_ala.pdb");
    let mut domain = SystemDomain::from_system(&sys);
    domain.set_length_radius(0.1);
    domain.set_angle_radius(0.3);
    domain.set_dihedral_radius(0.5);

    println!("{}", domain);
}
