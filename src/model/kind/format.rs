pub const FORMATS: &[Format] = &[
    Format::Compact,
    Format::Stylish,
    Format::Words,
    Format::Unix,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Format {
    Compact,
    Stylish,
    Words,
    Unix,
}
