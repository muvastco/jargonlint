use crate::model::PartsOfSpeech;
use crate::shared::Dictionary;

static POS: PartsOfSpeech = include!(concat!(env!("OUT_DIR"), "/pos.rs"));

#[derive(Debug)]
pub struct PosRepo;

impl PosRepo {
    pub fn parts_of_speech() -> &'static PartsOfSpeech {
        &POS
    }
}
