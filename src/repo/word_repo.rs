#[derive(Debug)]
pub struct WordRepo;

impl WordRepo {
    pub const fn base() -> &'static str {
        include_str!("../../assets/12dicts/words.txt")
    }
}
