use crate::model::FunctionInvocation;
use crate::model::Value;
use crate::sail::Parser;
use crate::sail::Token;

impl Parser<'_> {
    pub fn invocation(&mut self) -> crate::Result<Value> {
        let name = self.identifier()?;
        self.expect(Token::OpenParen)?;
        let args = self.separated(Token::CloseParen, Self::expression)?;

        if args.len() == 1 && matches!(args[0], Value::Unit) {
            Ok(Value::FunctionInvocation(FunctionInvocation {
                name,
                args: Vec::new(),
            }))
        } else {
            Ok(Value::FunctionInvocation(FunctionInvocation { name, args }))
        }
    }
}
