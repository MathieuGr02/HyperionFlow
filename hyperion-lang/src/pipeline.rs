use std::collections::VecDeque;

use pest::Parser;

use crate::{
    algebra::{Print, Scan},
    algebra_ast::LogicalPlan,
    ast::FromPair,
    error::ASTError,
    parser::{LangParser, Rule},
};

#[derive(Debug)]
pub struct LogicalPipeline {
    pub from: Scan,
    pub stages: Vec<LogicalPlan>,
    pub into: Print,
}

impl LogicalPipeline {
    pub fn parse(pipeline: &str) -> Result<Self, ASTError> {
        let pipeline = LangParser::parse(Rule::query, pipeline)
            .map_err(|e| ASTError::ParsingError(e.to_string()))?;

        let query = pipeline.into_iter().next().unwrap();
        let algebra_query = query
            .into_inner()
            .into_iter()
            .find(|p| p.as_rule() == Rule::algebra)
            .ok_or(ASTError::MissingRule(Rule::algebra))?;

        let mut stages = Vec::new();
        let mut deque: VecDeque<_> = algebra_query.into_inner().into_iter().collect();

        let from = deque.pop_front().ok_or(ASTError::MissingRule(Rule::from))?;

        if let Some(front) = deque.front_mut() {
        }

        let into = deque.pop_back().ok_or(ASTError::MissingRule(Rule::into))?;

        let scan = Scan::from_pair(from)?;
        let print = Print::from_pair(into)?;

        for stage in deque.into_iter() {
            let stage_plan = LogicalPlan::from_pair(stage)?;
            stage_plan.tr
            stages.push(stage_plan);
        }

        dbg!(&stages);
        Ok(Self {
            from: scan,
            stages,
            into: print,
        })
    }
}
