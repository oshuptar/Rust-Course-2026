pub trait Cell: Clone + PartialEq {
    fn default() -> Self;
    fn to_char(&self) -> char;
    fn from_char(c: char) -> Option<Self>;
}
