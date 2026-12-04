#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SshConfigToken {
    Command,
    Comment,
    Host,
    Identifier,
    Keyword,
    Parameter,
}
