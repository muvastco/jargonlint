use crate::models::RunError;

pub type AppError<T> = Result<T, RunError>;
