use thiserror::Error; // this library generates Display trait and Error trait implementations from attributes
#[derive(Debug, Error)]
pub enum Error {}
