#[derive(Clone, Copy, Debug)]
pub enum LintResponse {
    Broken,
    Clean,
    Failed(u8),
    Hits,
}
