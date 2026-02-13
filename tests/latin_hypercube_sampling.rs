use std::{f64::consts::PI, path::Path};

use cmas_minimizers::{domain::SystemDomain, sampler::{LatinHypercubeSampling}};
use cmas_topology::topology_element::ElementIndex;
use cmas_topology::AtomicSystem;
use cmas_topology::data_bond::DataType;
use cmas_utils::{nalgebra::Vector3, rand};

#[test]
fn buid_default() {
    let _ =  LatinHypercubeSampling::default();
}

#[test]
fn build_new() {
    let system = AtomicSystem::load_system("./tests/data/di-tri-ala.pdb");
    let domain = SystemDomain::from_system(&system);
    let mut datas_index  = Vec::new();
    for element in system.iter_element(){
        let data_index = ElementIndex::from_element_index(element.get_index());
        datas_index.push(data_index);
    }

   let _ = LatinHypercubeSampling::new(domain, datas_index);
}

#[test]
fn sample_5state() {
    let mut system = AtomicSystem::load_system("./tests/data/di-tri-ala.pdb");
    system.groupe_bond();
    let mut  domain = SystemDomain::from_system(&system);
    
    
    let mut states = vec![system.state()];
    let mut datas_index  = Vec::new();
    for element in system.iter_element(){
        let data_index = ElementIndex::from_element_index(element.get_index());
        datas_index.push(data_index);
    }

    for data in &datas_index{
        let d = domain.get_mut_domain(data.topology, data.element);
        match d.get_data_type() {
            DataType::BondD0 => (),
            DataType::BondD1 => d.get_mut_length_box().set_radius(0.1),
            DataType::BondD2 => {d.get_mut_length_box().set_radius(0.2);
                                 d.get_mut_angle_box().set_radius(0.2);}
            DataType::BondD3 => {
                d.get_mut_length_box().set_radius(0.1);
                d.get_mut_angle_box().set_radius(0.1);
                if system.get_topology(d.get_indexes().0).get_bond(d.get_indexes().1).get_bond_data().has_reference(){
                    d.get_mut_dihedral_box().set_radius(0.2);
                }else {
                    d.get_mut_dihedral_box().set_radius(1.5);
                }
            }
            DataType::P3D => {
                d.get_mut_translation_box().set_radius(Vector3::new(0.01,0.01,0.01));
            }
            DataType::R3D => {
                d.get_mut_orientation_box().set_radius(0.01);
            }
            _ => (),
        }
    }
    let mut rdg = rand::rng();
    let lhs = LatinHypercubeSampling::new(domain, datas_index);
    states.extend(lhs.sample(&mut rdg, &system, 10));
    system.save_multi_state(&states, &Path::new("/tmp/lhs_state.pdb"));
}


