use core::error::Error;
use core::fmt::{self, Display, Formatter};

#[derive(Debug)]
pub struct Cause(pub Box<dyn Error + Send + Sync>);

impl Display for Cause {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl Error for Cause {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.source()
    }
}
