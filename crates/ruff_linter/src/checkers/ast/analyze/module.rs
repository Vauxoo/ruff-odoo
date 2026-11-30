use ruff_python_ast::Suite;

use crate::checkers::ast::Checker;
use crate::codes::Rule;
use crate::rules::{flake8_bugbear, odoo, ruff};

/// Run lint rules over a module.
pub(crate) fn module(suite: &Suite, checker: &Checker) {
    if checker.is_rule_enabled(Rule::FStringDocstring) {
        flake8_bugbear::rules::f_string_docstring(checker, suite);
    }
    if checker.is_rule_enabled(Rule::InvalidFormatterSuppressionComment) {
        ruff::rules::ignored_formatter_suppression_comment(checker, suite);
    }
    if checker.is_rule_enabled(Rule::UnusedLogger) {
        odoo::rules::unused_logger(checker, suite);
    }
    if checker.is_rule_enabled(Rule::TestFileNotImported) {
        odoo::rules::test_file_not_imported(checker, checker.path);
    }
    if checker.is_rule_enabled(Rule::TestsFolderWithoutTests) {
        odoo::rules::tests_folder_without_tests(checker, checker.path);
    }
}
