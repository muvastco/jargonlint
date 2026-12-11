pub(crate) const FORMATS: &[Format] = &[
    Format::Compact,
    Format::Stylish,
    Format::Words,
    Format::Unix,
];

#[derive(Clone, Copy, Debug)]
pub enum Format {
    Compact,
    Stylish,
    Words,
    Unix,
}
