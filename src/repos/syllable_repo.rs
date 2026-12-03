use crate::models::Dictionary;

static CMUDICT: Dictionary = include!(concat!(env!("OUT_DIR"), "/cmudict.rs"));

#[derive(Debug)]
pub struct SyllableRepo;

impl SyllableRepo {
    pub fn dictionary() -> &'static Dictionary {
        &CMUDICT
    }
}
