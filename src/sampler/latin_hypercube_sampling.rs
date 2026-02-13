use cmas_topology::{AtomicSystem, SystemState};
use cmas_topology::data_bond::DataType;
use cmas_topology::topology_element::ElementIndex;
use cmas_utils::{
    nalgebra::Vector3, rand::{Rng, RngCore, seq::{SliceRandom}}, warning
};
use cmas_variables::Orientation3D;

use crate::domain::{SystemDomain};



pub struct LatinHypercubeSampling {
    domain: SystemDomain,
    datas_index: Vec<ElementIndex>,
}

impl Default for LatinHypercubeSampling {
    fn default() -> Self {
        return Self {
            domain: SystemDomain::new(),
            datas_index: Vec::new(),
        };
    }
}

impl LatinHypercubeSampling {
    /// Default constructeur,
    pub fn new(domain: SystemDomain, datas_index: Vec<ElementIndex>) -> Self {
        return Self {
            domain: domain,
            datas_index: datas_index,
        };
    }

    pub fn get_domain(&self) -> &SystemDomain {
        return &self.domain;
    }

    pub fn set_domain(&mut self, domain: SystemDomain) -> () {
        self.domain = domain;
    }

    pub fn get_mut_domain(&mut self) -> &mut SystemDomain {
        return &mut self.domain;
    }

    fn sample_values(rdg: &mut dyn RngCore, min: f64, max: f64, n_intervals: usize) -> Vec<f64> {
        let step = (max - min) / n_intervals as f64;
        let mut out = Vec::with_capacity(n_intervals);
        println!("min : {:<3}, max : {:<3}",min,max);
        for i in 0..n_intervals {
            let min = min + (step * i as f64);
            let max = min + step + (step * i as f64);
            println!("B0 : {:<3}, B1 : {:<3}",min,max);
            out.push(rdg.random_range(min..max));
        }
        return out;
    }

    fn sample_length(
        &self,
        rdg: &mut dyn RngCore,
        states: &mut Vec<SystemState>,
        datas_index: &ElementIndex,
        n_intervals: usize,
    ) {
        println!("______ Length");
        let domain = self
            .domain
            .get_domain(datas_index.topology, datas_index.element)
            .get_length_box();
        let mut  values = Self::sample_values(rdg, domain.get_min(), domain.get_max(), n_intervals);
        values.shuffle(rdg);
        for i in 0..n_intervals {
            states[i]
                .get_mut_state(datas_index.topology)
                .get_mut_data_bond(datas_index.element)
                .set_length(values[i]);
        }
    }

    fn sample_angle(
        &self,
        rdg: &mut dyn RngCore,
        states: &mut Vec<SystemState>,
        datas_index: &ElementIndex,
        n_intervals: usize,
    ) {
        println!("______ Angle");
        let domain = self
            .domain
            .get_domain(datas_index.topology, datas_index.element)
            .get_angle_box();
        let mut values = Self::sample_values(
            rdg,
            domain.get_center() - domain.get_radius(),
            domain.get_center() + domain.get_radius(),
            n_intervals,
        );
        values.shuffle(rdg);
        for i in 0..n_intervals {
            states[i]
                .get_mut_state(datas_index.topology)
                .get_mut_data_bond(datas_index.element)
                .set_angle(values[i]);
        }
    }

    fn sample_dihedral(
        &self,
        rdg: &mut dyn RngCore,
        states: &mut Vec<SystemState>,
        datas_index: &ElementIndex,
        n_intervals: usize,
    ) {
        println!("______ Dihedre");
        let domain = self
            .domain
            .get_domain(datas_index.topology, datas_index.element)
            .get_dihedral_box();
        let mut  values = Self::sample_values(
            rdg,
            domain.get_center() - domain.get_radius(),
            domain.get_center() + domain.get_radius(),
            n_intervals,
        );
        values.shuffle(rdg);
        for i in 0..n_intervals {
            states[i]
                .get_mut_state(datas_index.topology)
                .get_mut_data_bond(datas_index.element)
                .set_dihedral(values[i]);
        }
    }


    fn sample_translation(
        &self,
        rdg: &mut dyn RngCore,
        states: &mut Vec<SystemState>,
        datas_index: &ElementIndex,
        n_intervals: usize,
    ) {
        println!("______ Translation");
        let domain = self
            .domain
            .get_domain(datas_index.topology, datas_index.element)
            .get_translation_box();
        let (min , max) = domain.get_min_max();

        let mut values_x = Self::sample_values(
            rdg,
            min.x,
            max.x,
            n_intervals,
        );

        let mut values_y = Self::sample_values(
            rdg,
            min.y,
            max.y,
            n_intervals,
        );

        let mut values_z = Self::sample_values(
            rdg,
            min.z,
            max.z,
            n_intervals,
        );
        values_x.shuffle(rdg);
        values_y.shuffle(rdg);
        values_z.shuffle(rdg);

        for i in 0..n_intervals {
            states[i]
                .get_mut_state(datas_index.topology)
                .get_mut_data_bond(datas_index.element)
                .set_translation(Vector3::new(values_x[i], values_y[i], values_z[i]));
        }

    }

        fn sample_orientation(
        &self,
        rdg: &mut dyn RngCore,
        states: &mut Vec<SystemState>,
        datas_index: &ElementIndex,
        n_intervals: usize,
        ) {
            println!("______ Orientation");
            let domain = self
                .domain
                .get_domain(datas_index.topology, datas_index.element)
                .get_orientation_box();
            
            let mut orientaions = Vec::with_capacity(n_intervals);
            for _ in 0..n_intervals{
                orientaions.push(Orientation3D::from_random_uniform(rdg, &domain.get_center(), domain.get_radius()));
            }

        for i in 0..n_intervals {
            states[i]
                .get_mut_state(datas_index.topology)
                .get_mut_data_bond(datas_index.element)
                .set_orientation(orientaions[i]);
        }
    }

    pub fn sample(
        &self,
        rdg: &mut dyn RngCore,
        system: &AtomicSystem,
        n_sample: usize,
    ) -> Vec<SystemState> {
        let mut out_states = Vec::with_capacity(n_sample);
        // Create states sample,
        for _ in 0..n_sample {
            out_states.push(system.state());
        }

        for data_index in &self.datas_index {
            let data = system
                .get_topology(data_index.topology)
                .get_bond(data_index.element)
                .get_bond_data();
            match data.get_data_type() {
                DataType::BondD0 => (),
                DataType::BondD1 => {
                    self.sample_length(rdg, &mut out_states, &data_index, n_sample);
                },
                DataType::BondD2 => {
                    self.sample_length(rdg, &mut out_states, &data_index, n_sample);
                    self.sample_angle(rdg, &mut out_states, &data_index, n_sample);
                },
                DataType::BondD3 => {
                    self.sample_length(rdg, &mut out_states, &data_index, n_sample);
                    self.sample_angle(rdg, &mut out_states, &data_index, n_sample);
                    self.sample_dihedral(rdg, &mut out_states, &data_index, n_sample);
                },
                DataType::P3D => self.sample_translation(rdg, &mut out_states, &data_index, n_sample),
                DataType::R3D => self.sample_orientation(rdg, &mut out_states, &data_index, n_sample),
                _ => warning!("Unknow type of data: {:?}", data.get_data_type()),
            }
        }

        return out_states;
    }
}
