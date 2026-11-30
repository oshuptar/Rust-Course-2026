use thiserror::Error; // this library generates Display trait and Error trait implementations from attributes
#[derive(Debug, Error)]
pub enum Error {
    #[error("Error: the index is out of bounds!")]
    OutOfBounds,
    
    #[error("Error: provide a positive value for width and height!")]
    GridInitialisationError
}
