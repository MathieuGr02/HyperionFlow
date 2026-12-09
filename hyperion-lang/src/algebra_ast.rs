use std::path::Component::CurDir;

use hyperion_value::Integer;
use pest::{Parser, iterators::Pair};
use tracing::trace;

use crate::{
    algebra::{
        Aggregate, Algebra, Filter, Print, Project, Scan, Window, algebra::UnaryAlgebra,
        window::TimeUnit,
    },
    arena_tree::{ArenaTree, Ref},
    ast::FromPair,
    error::ASTError,
    expression::Identifier,
    expression_ast::LogicalExpression,
    folder::AlgebraFolder,
    parser::{LangParser, Rule},
    visitor::{AlgebraMutVisitor, AlgebraVisitor},
};

#[derive(Debug, Default)]
pub struct LogicalPlan {
    tree: ArenaTree<Algebra>,
}

impl<'i> FromPair<'i> for LogicalPlan {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let mut plan = Self::default();
        match pair.as_rule() {
            Rule::composit_algebra_operator => plan.build_ast(pair)?,
            _ => {
                let current = plan.build_algebra(pair, Ref::zero())?;
                plan.tree.set_root(current);
            }
        }
        Ok(plan)
    }
}

impl LogicalPlan {
    /// Parse a query into a [`LogicalPlan`] type
    /// The plan is internally represented by an arena AST
    pub fn parse(query: &str) -> Result<Self, ASTError> {
        let pairs = LangParser::parse(Rule::query, query)
            .map_err(|e| ASTError::ParsingError(format!("Algebra parsing error {e}")))?;

        let query = pairs.into_iter().next().unwrap();
        let algebra_query = query
            .into_inner()
            .into_iter()
            .find(|p| p.as_rule() == Rule::algebra)
            .ok_or(ASTError::MissingRule(Rule::algebra))?;

        let mut logical_plan = Self::default();

        logical_plan.build_ast(algebra_query)?;

        Ok(logical_plan)
    }

    fn build_ast_from_vec(&mut self, pairs: Vec<Pair<'_, Rule>>) -> Result<(), ASTError> {
        let mut current = Ref::zero();
        for pair in pairs {
            current = self.build_algebra(pair, current)?;
        }

        self.tree.set_root(current);
        Ok(())
    }

    fn build_ast(&mut self, query: Pair<'_, Rule>) -> Result<(), ASTError> {
        let pairs = query.into_inner().collect();
        self.build_ast_from_vec(pairs)?;
        Ok(())
    }

    fn build_algebra(&mut self, pair: Pair<'_, Rule>, input: Ref) -> Result<Ref, ASTError> {
        trace!(rule = ?pair.as_rule(), "Parsing algebra pair");
        let alg = match pair.as_rule() {
            Rule::into => Algebra::Print {
                print: Print::from_pair(pair)?,
                input,
            },
            Rule::from => Algebra::Scan(Scan::from_pair(pair)?),
            Rule::filter => {
                let mut inner = pair.into_inner();
                let expr_ast = LogicalExpression::parse_pair(inner.next().unwrap())?;

                Algebra::Unary {
                    alg: UnaryAlgebra::Filter(Filter {
                        expression: expr_ast,
                    }),
                    input,
                }
            }
            Rule::project => Algebra::Unary {
                alg: UnaryAlgebra::Project(Project::from_pair(pair)?),
                input,
            },
            Rule::count_window => {
                let mut inner = pair.into_inner();
                let size = inner.next().unwrap().as_str().replace("size=", "");
                let size = Integer::from(size.parse::<i64>().unwrap());
                Algebra::Unary {
                    alg: UnaryAlgebra::Window(Window::CountWindow { column: None, size }),
                    input,
                }
            }
            Rule::tumble_window => {
                let mut inner = pair.into_inner();
                let column = inner.next().unwrap();
                let size = inner.next().unwrap().as_str();
                let unit = inner.next().unwrap();
                let size = Integer::from(size.parse::<i64>().unwrap());
                Algebra::Unary {
                    alg: UnaryAlgebra::Window(Window::TumbleWindow {
                        column: Some(Identifier::from_pair(column)?),
                        size,
                        unit: TimeUnit::from_pair(unit)?,
                    }),
                    input,
                }
            }
            Rule::aggregate => Algebra::Unary {
                alg: UnaryAlgebra::Aggregate(Aggregate::from_pair(pair)?),
                input,
            },
            _ => {
                return Err(ASTError::UnexpectedRule {
                    expected: vec![
                        Rule::from,
                        Rule::into,
                        Rule::filter,
                        Rule::project,
                        Rule::count_window,
                        Rule::tumble_window,
                        Rule::aggregate,
                    ],
                    found: pair.as_rule(),
                    input: pair.as_str().to_string(),
                });
            }
        };

        let index = self.tree.add(alg);
        Ok(index)
    }
}

impl LogicalPlan {
    pub fn accept<V: AlgebraVisitor>(&self, visitor: &mut V) -> Result<V::Output, V::Error> {
        if let Some(root) = self.tree.get_root() {
            self.visit_algebra(*root, visitor)
        } else {
            Err(ASTError::ParsingError(String::from("No root node set for algebra tree")).into())
        }
    }

    pub fn visit_algebra<V: AlgebraVisitor>(
        &self,
        index: Ref,
        visitor: &mut V,
    ) -> Result<V::Output, V::Error> {
        if let Some(alg) = self.tree.get(index) {
            match alg {
                Algebra::Print { print, input } => {
                    self.visit_algebra(*input, visitor)?;
                    visitor.visit_print(print)
                }
                Algebra::Scan(store_scan) => visitor.visit_scan(store_scan),
                Algebra::Unary { alg, input } => {
                    self.visit_algebra(*input, visitor)?;
                    match alg {
                        UnaryAlgebra::Filter(filter) => visitor.visit_filter(filter),
                        UnaryAlgebra::Project(project) => visitor.visit_project(project),
                        UnaryAlgebra::Window(window) => visitor.visit_window(window),
                        UnaryAlgebra::Aggregate(aggregate) => visitor.visit_aggregate(aggregate),
                    }
                }
                Algebra::Binary {
                    alg: _,
                    left: _,
                    right: _,
                } => todo!(),
            }
        } else {
            Err(ASTError::ParsingError(format!("Invalid index {}", index)).into())
        }
    }

    pub fn accept_mut<V: AlgebraMutVisitor>(
        &mut self,
        visitor: &mut V,
    ) -> Result<V::Output, V::Error> {
        if let Some(root) = self.tree.get_root() {
            self.visit_algebra_mut(*root, visitor)
        } else {
            Err(ASTError::ParsingError(String::from("No root node set for algebra tree")).into())
        }
    }

    fn visit_algebra_mut<V: AlgebraMutVisitor>(
        &mut self,
        index: Ref,
        visitor: &mut V,
    ) -> Result<V::Output, V::Error> {
        let refs = match self.tree.get(index) {
            Some(Algebra::Print { print: _, input }) => {
                vec![input.clone()]
            }
            Some(Algebra::Scan(_)) => vec![],
            Some(Algebra::Unary { alg: _, input }) => vec![input.clone()],
            Some(Algebra::Binary {
                alg: _,
                left,
                right,
            }) => vec![left.clone(), right.clone()],
            None => return Err(ASTError::ParsingError(format!("Invalid index {}", index)).into()),
        };

        for ref_i in refs {
            self.visit_algebra_mut(ref_i, visitor)?;
        }

        match self.tree.get_mut(index) {
            Some(Algebra::Print { print, input: _ }) => visitor.visit_print_mut(print),
            Some(Algebra::Scan(store_scan)) => visitor.visit_scan_mut(store_scan),
            Some(Algebra::Unary { alg, input: _ }) => match alg {
                UnaryAlgebra::Filter(filter) => visitor.visit_filter_mut(filter),
                UnaryAlgebra::Project(project) => visitor.visit_project_mut(project),
                UnaryAlgebra::Window(window) => visitor.visit_window_mut(window),
                UnaryAlgebra::Aggregate(aggregate) => visitor.visit_aggregate_mut(aggregate),
            },
            Some(Algebra::Binary {
                alg: _,
                left: _,
                right: _,
            }) => todo!(),
            None => return Err(ASTError::ParsingError(format!("Invalid index {}", index)).into()),
        }
    }

    pub fn fold<F: AlgebraFolder>(&self, folder: &mut F) -> Result<F::Output, F::Error> {
        if let Some(root) = self.tree.get_root() {
            self.fold_algebra(*root, folder)
        } else {
            Err(ASTError::ParsingError(String::from("No root node set for algebra tree")).into())
        }
    }

    fn fold_algebra<F: AlgebraFolder>(
        &self,
        index: Ref,
        folder: &mut F,
    ) -> Result<F::Output, F::Error> {
        if let Some(alg) = self.tree.get(index) {
            match alg {
                // Root node
                Algebra::Print { print, input } => {
                    let inner = self.fold_algebra(*input, folder)?;
                    folder.fold_print(print, inner)
                }
                // Tree node
                Algebra::Unary { alg, input } => {
                    let inner = self.fold_algebra(*input, folder)?;
                    match alg {
                        UnaryAlgebra::Filter(filter) => folder.fold_filter(filter, inner),
                        UnaryAlgebra::Project(project) => folder.fold_project(project, inner),
                        UnaryAlgebra::Window(window) => folder.fold_window(window, inner),
                        UnaryAlgebra::Aggregate(aggregate) => {
                            folder.fold_aggregate(aggregate, inner)
                        }
                    }
                }
                // Tree node
                Algebra::Binary { alg, left, right } => {
                    let _inner_left = self.fold_algebra(*left, folder)?;
                    let _inner_right = self.fold_algebra(*right, folder)?;
                    match alg {
                        _ => todo!(),
                    }
                }
                // Leaf node
                Algebra::Scan(scan) => folder.fold_scan(scan),
            }
        } else {
            Err(ASTError::ParsingError(format!("Invalid index {}", index)).into())
        }
    }
}
