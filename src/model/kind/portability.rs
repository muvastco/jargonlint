pub(crate) const PORTABILITIES: &[Portability] = &[
    Portability::Chars,
    Portability::Clash,
    Portability::Length,
    Portability::Nfc,
    Portability::Reserved,
    Portability::Scripts,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Portability {
    Chars,
    Clash,
    Length,
    Nfc,
    Reserved,
    Scripts,
}
