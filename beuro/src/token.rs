#[derive(PartialEq, Clone, Debug)]
pub enum TokenType {
    Return,
    IntLit,
    Semi,
    OpenParenthesis,
    CloseParenthesis,
    Identifier,
    Declare,
    Equal,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Token {
    pub token_type: TokenType,
    pub token_value: Option<String>,
}
