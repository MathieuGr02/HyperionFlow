mod common;

#[cfg(test)]
mod ast_parse {
    use crate::common::TestVisitor;
    use hyperion_lang::error::ASTError;
    use hyperion_lang::pipeline::PipelineAST;
    use hyperion_lang::{
        algebra::{Aggregate, Window, window::TimeUnit},
        expression::Identifier,
    };
    use hyperion_value::Integer;
    use rstest::rstest;

    // TODO: Check that floats and negatives are invalid
    #[rstest]
    #[case("WINDOW COUNT(size=100)", Integer::from(100))]
    #[case("WINDOW COUNT(size=10)", Integer::from(10))]
    #[case("WINDOW COUNT(size=1)", Integer::from(1))]
    fn count_window(#[case] window: &str, #[case] window_size: Integer) -> Result<(), ASTError> {
        let s = format!(
            "FROM SQL(users)
            |> {window}
            |> INTO SQL(people)"
        );
        let ast = PipelineAST::parse(s.as_str())?;
        let plan = ast.plan();

        let check = move |window: &Window| match window {
            Window::CountWindow { column, size } => {
                assert_eq!(size, &window_size);
            }
            Window::TumbleWindow { column, size, unit } => panic!(),
        };

        let mut visitor = TestVisitor {
            check_window: Some(Box::new(check)),
            check_project: None,
            check_aggregate: None,
            check_filter: None,
            check_print: None,
            check_scan: None,
        };

        plan.accept(&mut visitor);

        Ok(())
    }

    #[rstest]
    #[case(
        "WINDOW TUMBLE(col=event_time, size=1 SECONDS)",
        Integer::from(1),
        TimeUnit::Seconds
    )]
    #[case(
        "WINDOW TUMBLE(col=event_time, size=1 MINUTES)",
        Integer::from(1),
        TimeUnit::Minutes
    )]
    #[case(
        "WINDOW TUMBLE(col=event_time, size=1 HOURS)",
        Integer::from(1),
        TimeUnit::Hours
    )]
    fn tumble_window(
        #[case] window: &str,
        #[case] window_size: Integer,
        #[case] time_unit: TimeUnit,
    ) -> Result<(), ASTError> {
        let s = format!(
            "FROM SQL(users)
            |> {window}
            |> INTO SQL(people)"
        );
        let ast = PipelineAST::parse(s.as_str())?;
        let plan = ast.plan();

        let check = move |window: &Window| match window {
            Window::CountWindow { column, size } => panic!(),
            Window::TumbleWindow { column, size, unit } => {
                assert!(column.is_some());
                let col = column.as_ref().unwrap();
                assert_eq!(col, &Identifier::from("event_time"));

                assert_eq!(size, &window_size);

                assert_eq!(unit, &time_unit);
            }
        };

        let mut visitor = TestVisitor {
            check_window: Some(Box::new(check)),
            check_project: None,
            check_aggregate: None,
            check_filter: None,
            check_print: None,
            check_scan: None,
        };

        plan.accept(&mut visitor);

        Ok(())
    }

    #[rstest]
    #[case(
        "AGGREGATE AVG(age) AS avg_age BY lastname",
        vec!["lastname".into()], false, false
    )]
    #[case(
        "AGGREGATE AVG(age) AS avg_age BY __WINDOW__",
        vec![], true, false
    )]
    #[case(
        "AGGREGATE AVG(age) AS avg_age BY __KEY__",
        vec![], false, true
    )]
    #[case(
        "AGGREGATE AVG(age) AS avg_age BY __WINDOW__, __KEY__",
        vec![], true, true
    )]
    #[case(
        "AGGREGATE AVG(age) AS avg_age BY __WINDOW__, __KEY__, lastname",
        vec!["lastname".into()], true, true
    )]
    fn group_by(
        #[case] aggregate: &str,
        #[case] columns: Vec<Identifier>,
        #[case] window: bool,
        #[case] key: bool,
    ) {
        let s = format!(
            "FROM SQL(users)
            |> {aggregate}
            |> INTO SQL(people)"
        );
        let ast = PipelineAST::parse(s.as_str());

        if let Err(e) = ast {
            panic!("{}", e);
        }

        let ast = ast.unwrap();
        let plan = ast.plan();

        let check = move |aggregate: &Aggregate| {
            let group_by = &aggregate.group_by;

            assert_eq!(group_by.columns, columns);
            assert_eq!(group_by.window, window);
            assert_eq!(group_by.key, key);
        };

        let mut visitor = TestVisitor {
            check_window: None,
            check_project: None,
            check_aggregate: Some(Box::new(check)),
            check_filter: None,
            check_print: None,
            check_scan: None,
        };
        plan.accept(&mut visitor);
    }

    #[test]
    fn composit() {
        let s = format!(
            "FROM SQL(users)
            |>
            {{
                PROJECT age
                FILTER SQL(age > 25)
            }}
            |> INTO SQL(people)"
        );
        let ast = PipelineAST::parse(s.as_str());

        if let Err(e) = ast {
            panic!("{}", e);
        }

        let ast = ast.unwrap();
    }

    /*
    #[rstest]
    #[case("SQL(people")]
    #[case("MQL(people")]
    #[case("CYPHER(people")]
    fn scan(#[case] scan_clause: &str) {
        let s = format!("FROM {scan_clause} INTO SQL(people)");
        let ast = LogicalPlan::parse(s.as_str());

        if let Err(e) = ast {
            panic!("{}", e);
        }

        let ast = ast.unwrap();

        let check = move |scan: &Scan| {
            match scan {
                Scan::SQLScan(sqlscan) => assert_eq!(sqlscan.table,),
                Scan::MQLScan(mqlscan) => todo!(),
                Scan::CypherScan(cypher_scan) => todo!(),
            }
            assert_eq!(scan.);
        };

        let mut visitor = TestVisitor {
            check_window: None,
            check_project: None,
            check_aggregate: Some(Box::new(check)),
            check_filter: None,
            check_print: None,
            check_scan: None,
        };

        ast.accept(&mut visitor);
    }*/
}
