use std::fmt::Debug;

pub trait Cell: Clone + PartialEq + Debug {
    fn default() -> Self;
    fn to_char(&self) -> char;
    fn from_char(c: char) -> Option<Self>;
    fn random() -> Self;
}
