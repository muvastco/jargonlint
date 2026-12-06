#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Portability {
    Chars,
    Clash,
    Length,
    Nfc,
    Reserved,
    Scripts,
}
