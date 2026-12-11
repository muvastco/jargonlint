pub(crate) const RENDERS: &[Render] = &[Render::Keep, Render::Lower, Render::Title, Render::Upper];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Render {
    Keep,
    Lower,
    Title,
    Upper,
}
