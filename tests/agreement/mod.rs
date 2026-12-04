mod divergence;
mod lints;
mod score;

pub use divergence::{Divergence, Divergences};
pub use lints::{divergences, kind, lints, name, proven, shared, where_is, word_kinds};
pub use score::{Miss, Score};
