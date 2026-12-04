#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DockerfileToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
