use hyperion_value::Integer;

use crate::expression::identifier::Identifier;

#[derive(Debug)]
pub enum Window {
    /// `column`: Target time column to define select events
    /// Not set by the lang, responsiblity of the caller to set
    ///
    /// `size`: Number of events per window
    CountWindow {
        column: Option<Identifier>,
        size: Integer,
    },
    /// `column`: Target time column
    ///
    /// `size`: Time interval size of window
    TumbleWindow {
        column: Option<Identifier>,
        size: Integer,
    },
}
