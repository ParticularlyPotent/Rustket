use crate::evaluator::Variable::{Node, StdFunc};
use crate::syntax_tree::{SyntaxNode, SyntaxTree};
use crate::{Evaluation, Function};
use std::collections::HashMap;

/// Something that an identifier can be bound to.
enum Variable {
    /// A node in a SyntaxTree.
    Node(SyntaxNode),
    /// A function defined in Rust.
    StdFunc(Function),
}

/// Used to step through and evaluate a SyntaxTree.
/// Note that global variables are retained by the Evaluator instance.
pub struct Evaluator {
    variables: HashMap<String, Variable>,
}

impl Evaluator {
    pub fn new() -> Self {
        // Add standard functions to the variable table
        let mut variables: HashMap<String, Variable> = HashMap::new();
        for (ident, func) in crate::std_functions::get_identifiers() {
            variables.insert(String::from(ident), StdFunc(func));
        }

        Self { variables }
    }

    /// Uses this evaluator to evaluate the given SyntaxTree.
    pub fn evaluate(&mut self, tree: &SyntaxTree) -> Evaluation {
        self.eval_node(tree.get_root())
    }

    /// Recursively evaluates a node in a SyntaxTree.
    fn eval_node(&mut self, node: &SyntaxNode) -> Evaluation {
        match node {
            SyntaxNode::Atom(value) => {
                // Check if it's the name of a variable, evaluate its value if so
                match self.variables.get(value) {
                    Some(Node(var_val)) => self.eval_node(&var_val.clone()),
                    Some(_) => Err(format!(
                        "Error: identifier \"{}\" used in an invalid location",
                        value
                    )),
                    None => Ok(value.clone()),
                }
            }

            SyntaxNode::List(list) => {
                // Check the first list item for a variable/function identifier
                match list.first() {
                    Some(SyntaxNode::Atom(atom)) if atom == "let" => {
                        // let statement: define a locally-bound variable.
                        if list.len() < 3 {
                            return Err(format!(
                                "Error: let takes 2 arguments (found {})",
                                list.len()
                            ));
                        }

                        // Stores identifiers and their previous values (if any)
                        // so that they can be reset after the evaluation.
                        let mut idents: HashMap<String, Option<Variable>> = HashMap::new();

                        if let SyntaxNode::List(args) = &list[1] {
                            for arg in args.iter() {
                                // Each argument should be a list of an identifier and an expression
                                if let SyntaxNode::List(var_list) = arg {
                                    if var_list.len() != 2 {
                                        return Err(format!(
                                            "Error: let: [id val-expr]: expected 2 arguments (found {})",
                                            var_list.len()
                                        ));
                                    }
                                    if let SyntaxNode::Atom(ident) = &var_list[0] {
                                        // Evaluate assigned value
                                        let value = self.eval_node(&var_list[1])?;
                                        // Insert value into variable map
                                        let old_val = self
                                            .variables
                                            .insert(ident.clone(), Node(SyntaxNode::Atom(value)));
                                        idents.insert(ident.clone(), old_val);
                                    } else {
                                        return Err(
                                            "Error: let: variable identifier must be an atom."
                                                .to_string(),
                                        );
                                    }
                                } else {
                                    return Err("Error: let: first argument must be a list in the form ([id val-expr]...).".to_string());
                                }
                            }
                        } else {
                            return Err("Error: let: first argument must be a list in the form ([id val-expr]...).".to_string());
                        }

                        // Now, evaluate the body
                        let result = self.eval_node(&list[2]);

                        // Reset the local variables
                        for (ident, old_val) in idents {
                            match old_val {
                                Some(val) => self.variables.insert(ident, val),
                                None => self.variables.remove(&ident),
                            };
                        }

                        Ok(result?)
                    }

                    Some(SyntaxNode::Atom(atom)) if atom == "define" => {
                        // define statement: define a global variable or procedure.
                        if list.len() != 3 {
                            return Err(format!(
                                "Error: define takes 2 arguments (found {})",
                                list.len()
                            ));
                        }
                        if let SyntaxNode::Atom(id) = &list[1] {
                            // Global variable
                            // Evaluate the assigned value
                            let value = self.eval_node(&list[2])?;
                            self.variables
                                .insert(id.clone(), Node(SyntaxNode::Atom(value)));
                            Ok(String::new())
                        } else {
                            // TODO: Procedure definitions
                            Err(String::from(
                                "Error: define: procedure definitions are not supported yet.",
                            ))
                        }
                    }

                    Some(SyntaxNode::Atom(atom)) => {
                        // Check for known standard function name
                        let func = match self.variables.get(atom) {
                            Some(StdFunc(func)) => *func,
                            _ => {
                                return Err(format!(
                                    "Error: \"{}\" is not the name of a known procedure.",
                                    atom
                                ));
                            }
                        };

                        // Evaluate arguments
                        let mut args: Vec<String> = Vec::with_capacity(list.len() - 1);
                        for arg in &list[1..] {
                            args.push(self.eval_node(arg)?);
                        }
                        func(&args)
                    }

                    // Empty list (just return an empty string for now)
                    None => Ok(String::new()),

                    // TODO: Support actual lists
                    _ => {
                        Err("Error: invalid list. Literal lists are not supported yet.".to_string())
                    }
                }
            }

            _ => Ok(String::new()),
        }
    }
}

#[cfg(test)]
mod evaluator_tests {
    use super::*;

    fn create_test_tree(token_stream: &[&str]) -> SyntaxTree {
        SyntaxTree::new(tokenstream_from(token_stream)).unwrap()
    }

    fn tokenstream_from(token_stream: &[&str]) -> Vec<String> {
        token_stream
            .into_iter()
            .map(|string| String::from(*string))
            .collect()
    }

    #[test]
    fn test_single_atom() {
        let test_tree = create_test_tree(&["67"]);
        let mut evaluator = Evaluator::new();
        assert_eq!(evaluator.evaluate(&test_tree).unwrap(), "67");
    }

    #[test]
    fn test_simple_expression() {
        let test_tree = create_test_tree(&["(", "+", "2", "3", ")"]);
        let mut evaluator = Evaluator::new();
        assert_eq!(evaluator.evaluate(&test_tree).unwrap(), "5");
    }

    #[test]
    fn test_nested_expression() {
        let test_tree = create_test_tree(&["(", "+", "(", "-", "5", "1", ")", "9", ")"]);
        let mut evaluator = Evaluator::new();
        assert_eq!(evaluator.evaluate(&test_tree).unwrap(), "13");
    }

    #[test]
    fn test_let() {
        let test_tree = create_test_tree(&[
            "(", "let", "(", "[", "x", "7", "]", ")", "(", "+", "6", "x", "x", ")", ")",
        ]);
        let mut evaluator = Evaluator::new();
        assert_eq!(evaluator.evaluate(&test_tree).unwrap(), "20");
    }

    #[test]
    fn test_define() {
        let test_tree = create_test_tree(&["(", "define", "y", "(", "+", "6", "7", ")", ")"]);
        let mut evaluator = Evaluator::new();
        assert_eq!(evaluator.evaluate(&test_tree).unwrap(), "");
        let test_tree = create_test_tree(&["(", "=", "y", "13", ")"]);
        assert_eq!(evaluator.evaluate(&test_tree).unwrap(), "#t");
    }

    #[test]
    fn test_bad_fn_call() {
        let test_tree = create_test_tree(&["(", "+", "min", "6", "9", ")"]);
        let mut evaluator = Evaluator::new();
        assert!(evaluator.evaluate(&test_tree).is_err());
    }
}
