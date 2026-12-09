use hyperion_lang::{
    algebra::{Aggregate, Filter, Print, Project, Scan, Window},
    error::ASTError,
    parser::{LangParser, Rule},
    visitor::AlgebraVisitor,
};
use pest::Parser;
use thiserror::Error;

pub fn assert_parse_err(rule: Rule, value: &str) {
    let res = LangParser::parse(rule, value);
    assert!(res.is_err());
}

pub fn assert_parse_equal(rule: Rule, value: &str, expected: &str) {
    let res = LangParser::parse(rule, value);
    if (res.is_err()) {
        panic!("{:?}", res);
    }
    assert!(res.is_ok());

    let returned_value = res.unwrap();
    assert_eq!(expected, returned_value.as_str());
}

pub struct TestVisitor {
    pub check_print: Option<Box<dyn Fn(&Print) -> ()>>,
    pub check_scan: Option<Box<dyn Fn(&Scan) -> ()>>,
    pub check_window: Option<Box<dyn Fn(&Window) -> ()>>,
    pub check_project: Option<Box<dyn Fn(&Project) -> ()>>,
    pub check_aggregate: Option<Box<dyn Fn(&Aggregate) -> ()>>,
    pub check_filter: Option<Box<dyn Fn(&Filter) -> ()>>,
}

#[derive(Debug, Error)]
pub enum TestError {
    #[error("{0}")]
    ASTError(#[from] ASTError),
}

impl AlgebraVisitor for TestVisitor {
    type Output = ();
    type Error = TestError;

    fn visit_scan(
        &mut self,
        scan: &hyperion_lang::algebra::Scan,
    ) -> Result<Self::Output, Self::Error> {
        if let Some(f) = self.check_scan.as_ref() {
            f(scan);
        }
        Ok(())
    }

    fn visit_print(
        &mut self,
        print: &hyperion_lang::algebra::Print,
    ) -> Result<Self::Output, Self::Error> {
        if let Some(f) = self.check_print.as_ref() {
            f(print);
        }
        Ok(())
    }

    fn visit_project(&mut self, project: &Project) -> Result<Self::Output, Self::Error> {
        if let Some(f) = self.check_project.as_ref() {
            f(project);
        }
        Ok(())
    }

    fn visit_filter(&mut self, filter: &Filter) -> Result<Self::Output, Self::Error> {
        if let Some(f) = self.check_filter.as_ref() {
            f(filter);
        }
        Ok(())
    }

    fn visit_window(&mut self, window: &Window) -> Result<Self::Output, Self::Error> {
        if let Some(f) = self.check_window.as_ref() {
            f(window);
        }
        Ok(())
    }

    fn visit_aggregate(&mut self, aggregate: &Aggregate) -> Result<Self::Output, Self::Error> {
        if let Some(f) = self.check_aggregate.as_ref() {
            f(aggregate);
        }
        Ok(())
    }
}
