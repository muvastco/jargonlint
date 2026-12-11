#[derive(Debug)]
pub struct WordRepo;

impl WordRepo {
    pub const fn base() -> &'static str {
        include_str!(concat!(env!("OUT_DIR"), "/base.txt"))
    }
}
