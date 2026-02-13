use crate::domain::Domain;

pub struct SamplingDomain{
    domain: Vec<Box<dyn Domain>>,
}

impl SamplingDomain{
    pub fn get_domains(&self)-> &Vec<Box<dyn Domain>>{
        return &self.domain;
    }
}
