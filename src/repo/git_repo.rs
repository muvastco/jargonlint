use crate::model::AppError;
use crate::repo::io::Git;
use crate::shared::Str;

#[derive(Debug)]
pub struct GitRepo;

impl GitRepo {
    pub(crate) fn run(arguments: &[Str], last: Option<&str>) -> AppError<Str> {
        Git::run(arguments, last)
    }
}
