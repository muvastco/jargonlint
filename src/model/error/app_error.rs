use crate::model::RunError;

pub type AppError<T> = Result<T, RunError>;
