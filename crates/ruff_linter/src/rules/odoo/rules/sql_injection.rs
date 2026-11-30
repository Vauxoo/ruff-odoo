use std::path::Path;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::comparable::ComparableExpr;
use ruff_python_ast::statement_visitor::{StatementVisitor, walk_stmt};
use ruff_python_ast::{self as ast, Expr, Stmt};
use ruff_python_semantic::ScopeKind;
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::odoo::helpers::{CURSOR_EXPRS, dotted_name};

/// ## What it does
/// Checks for cursor `execute`/`executemany` calls whose query is built with string
/// formatting or concatenation from non-constant values, e.g.
/// `cr.execute("... %s" % name)` or `cr.execute(f"... {name}")`.
///
/// ## Why is this bad?
/// Interpolating values into SQL text lets crafted input change the query itself (SQL
/// injection). Values must be passed as query parameters
/// (`cr.execute("... %s", (name,))`) so the database driver escapes them.
///
/// The query is followed through local variables, however deeply the f-strings are
/// nested, and is judged even when parameters are passed as a second argument:
/// `cr.execute(f"{subquery} ...", params)` is reported when `subquery` interpolates
/// anything that is not a constant.
///
/// Files named `test_*` and everything under a `test_staging` directory are skipped: they
/// are test code that is never deployed to production.
///
/// Formatting with constants, `self._table`-style private attributes/methods, or
/// `psycopg2.sql` or Odoo `SQL()` objects is allowed: those can't be controlled by user input.
///
/// ## Example
/// ```python
/// self.env.cr.execute("SELECT id FROM res_partner WHERE name = '%s'" % name)
/// ```
///
/// Use instead:
/// ```python
/// self.env.cr.execute("SELECT id FROM res_partner WHERE name = %s", (name,))
/// ```
///
/// ## Options
/// - `lint.odoo.cursor-expr`
///
/// Shared with `invalid-commit` (`ODE8102`): both ask whether an expression is a cursor.
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "0.16.2.5", category = Category::Security)]
pub(crate) struct SqlInjection;

impl Violation for SqlInjection {
    #[derive_message_formats]
    fn message(&self) -> String {
        "SQL injection risk. Use parameters if you can. - More info \
         https://github.com/OCA/odoo-community.org/blob/master/website/Contribution/CONTRIBUTING.rst#no-sql-injection"
            .to_string()
    }
}

/// Returns the value assigned to `expr`, to check how a query variable was built
/// (`query = "..." % name; cr.execute(query)`).
///
/// For a plain name, resolves through its binding. Subscript targets (`var[1] = "..." %
/// name; cr.execute(var[1])`) have no binding in Ruff's semantic model, so instead this
/// walks the enclosing function for an `Assign` whose target is structurally identical,
/// matching pylint-odoo's `_get_assignation_nodes`, which compares assignment targets by
/// source text within the same function.
fn assigned_value<'a>(checker: &'a Checker, expr: &'a Expr) -> Option<&'a Expr> {
    match expr {
        Expr::Name(name) => {
            let semantic = checker.semantic();
            let binding = semantic.binding(semantic.resolve_name(name)?);
            match binding.statement(semantic)? {
                Stmt::Assign(assign) => Some(&assign.value),
                Stmt::AnnAssign(assign) => assign.value.as_deref(),
                _ => None,
            }
        }
        Expr::Subscript(_) => assigned_subscript_value(checker, expr),
        _ => None,
    }
}

/// Collects the value most recently assigned to `target` (a subscript expression) while
/// walking a function body.
struct AssignedSubscriptVisitor<'a> {
    target: ComparableExpr<'a>,
    value: Option<&'a Expr>,
}

impl<'a> StatementVisitor<'a> for AssignedSubscriptVisitor<'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if let Stmt::Assign(assign) = stmt {
            if assign
                .targets
                .iter()
                .any(|assigned| ComparableExpr::from(assigned) == self.target)
            {
                self.value = Some(&assign.value);
            }
        }
        walk_stmt(self, stmt);
    }
}

/// Returns the value most recently assigned to `target` (a subscript expression) anywhere
/// in the enclosing function.
fn assigned_subscript_value<'a>(checker: &'a Checker, target: &'a Expr) -> Option<&'a Expr> {
    let ScopeKind::Function(function_def) = checker.semantic().current_scope().kind else {
        return None;
    };
    let mut visitor = AssignedSubscriptVisitor {
        target: ComparableExpr::from(target),
        value: None,
    };
    visitor.visit_body(&function_def.body);
    visitor.value
}

/// Returns `true` if `expr` builds a `psycopg2.sql` object (`sql.SQL(...)`,
/// `sql.Identifier(...)`, ...) or an Odoo `SQL(...)`, directly or through a variable.
fn is_psycopg2_sql(checker: &Checker, expr: &Expr) -> bool {
    if let Some(value) = assigned_value(checker, expr) {
        return is_psycopg2_sql(checker, value);
    }
    let Expr::Call(call) = expr else {
        return false;
    };
    // `sql.SQL(" AND ").join(parts)` composes psycopg2 objects into another one.
    if let Expr::Attribute(ast::ExprAttribute { value, attr, .. }) = call.func.as_ref() {
        if attr == "join" && is_psycopg2_sql(checker, value) {
            return true;
        }
    }
    checker
        .semantic()
        .resolve_qualified_name(&call.func)
        .is_some_and(|qualified_name| {
            let segments = qualified_name.segments();
            segments.first() == Some(&"psycopg2")
                // Odoo 17+ `odoo.tools.SQL`, which escapes its own parameters.
                || (segments.first() == Some(&"odoo") && segments.last() == Some(&"SQL"))
        })
}

/// Returns `true` for values that can't be injected: constants, `psycopg2.sql` objects,
/// and `self._table`-style private attributes (or calls on them, a common pattern for
/// report helpers like `self._select()`).
fn allowable(checker: &Checker, expr: &Expr, depth: usize) -> bool {
    if is_psycopg2_sql(checker, expr) {
        return true;
    }
    if let Expr::Name(name) = expr {
        return safe_variable(checker, name, depth);
    }
    // `"AND id IN %s" if ids else ""`: a fragment chosen between two safe values.
    if let Expr::If(ast::ExprIf { body, orelse, .. }) = expr {
        return allowable(checker, body, depth) && allowable(checker, orelse, depth);
    }
    let expr = match expr {
        Expr::Call(call) => call.func.as_ref(),
        _ => expr,
    };
    match expr {
        Expr::Attribute(ast::ExprAttribute { value, attr, .. }) => {
            matches!(value.as_ref(), Expr::Name(_)) && attr.starts_with('_')
        }
        Expr::StringLiteral(_)
        | Expr::BytesLiteral(_)
        | Expr::NumberLiteral(_)
        | Expr::BooleanLiteral(_)
        | Expr::NoneLiteral(_) => true,
        _ => false,
    }
}

/// How many variable hops `safe_variable` follows before giving up (and treating the
/// variable as untrusted). Bounds the work on cyclic or very long chains.
const MAX_VARIABLE_DEPTH: usize = 8;

/// Returns `true` if every assignment to `name` in its scope stores a value that can't be
/// injected: an allowable value, or a query string that interpolates only allowable
/// values, following nested variables (`a = f"{b}"; b = f"{c}"; c = ""`).
///
/// Anything Ruff can't see through (parameters, loop targets, unpacking, calls to other
/// functions, attributes of non-private objects) makes the variable untrusted, so the
/// query that interpolates it is reported.
fn safe_variable(checker: &Checker, name: &ast::ExprName, depth: usize) -> bool {
    if depth >= MAX_VARIABLE_DEPTH {
        return false;
    }
    let semantic = checker.semantic();
    let Some(binding_id) = semantic.resolve_name(name) else {
        return false;
    };
    let scope = &semantic.scopes[semantic.binding(binding_id).scope];
    let mut any = false;
    for id in scope.get_all(name.id.as_str()) {
        any = true;
        let Some(stmt) = semantic.binding(id).statement(semantic) else {
            return false;
        };
        let safe = match stmt {
            Stmt::Assign(assign) => safe_value(checker, &assign.value, depth),
            Stmt::AnnAssign(assign) => assign
                .value
                .as_deref()
                .is_some_and(|value| safe_value(checker, value, depth)),
            // query += f" AND {condition}"
            Stmt::AugAssign(assign) => {
                matches!(assign.op, ast::Operator::Add | ast::Operator::Mod)
                    && safe_value(checker, &assign.value, depth)
            }
            _ => false,
        };
        if !safe {
            return false;
        }
    }
    any
}

/// `true` for an allowable value, or a query-building expression that isn't risky.
fn safe_value(checker: &Checker, value: &Expr, depth: usize) -> bool {
    let depth = depth + 1;
    allowable(checker, value, depth)
        || (is_query_builder(value) && !is_risky_query(checker, value, depth))
}

/// `true` for the expression shapes `is_risky_query` knows how to judge.
fn is_query_builder(expr: &Expr) -> bool {
    match expr {
        Expr::BinOp(ast::ExprBinOp {
            op: ast::Operator::Mod | ast::Operator::Add,
            ..
        })
        | Expr::FString(_) => true,
        Expr::Call(ast::ExprCall { func, .. }) => matches!(
            func.as_ref(),
            Expr::Attribute(ast::ExprAttribute { attr, .. }) if attr == "format"
        ),
        _ => false,
    }
}

/// Returns `true` if `expr` builds a query string by interpolating non-allowable values:
/// `%`/`+` operators, `.format(...)`, or f-string interpolations.
fn is_risky_query(checker: &Checker, expr: &Expr, depth: usize) -> bool {
    match expr {
        Expr::BinOp(ast::ExprBinOp {
            op: ast::Operator::Mod | ast::Operator::Add,
            left,
            right,
            ..
        }) => {
            let right_risky = match right.as_ref() {
                // execute("..." % (self._table, name))
                Expr::Tuple(ast::ExprTuple { elts, .. }) => {
                    !elts.iter().all(|elt| allowable(checker, elt, depth))
                }
                // execute("..." % {"table": self._table})
                Expr::Dict(dict) => !dict
                    .items
                    .iter()
                    .all(|item| allowable(checker, &item.value, depth)),
                // execute("..." % name)
                _ => !allowable(checker, right, depth),
            };
            if right_risky {
                return true;
            }
            // execute("SELECT " + operator + " FROM table"): recurse into chained
            // concatenations on the left side.
            !allowable(checker, left, depth) && is_risky_query(checker, left, depth)
        }
        // execute("...".format(self._table, table=name)); psycopg2's sql.SQL(...).format
        // never reaches here because its arguments are `sql.Identifier(...)`-style
        // allowable values.
        Expr::Call(ast::ExprCall {
            func, arguments, ..
        }) if matches!(
            func.as_ref(),
            Expr::Attribute(ast::ExprAttribute { attr, .. }) if attr == "format"
        ) =>
        {
            !arguments
                .args
                .iter()
                .all(|arg| allowable(checker, arg, depth))
                || !arguments
                    .keywords
                    .iter()
                    .all(|keyword| allowable(checker, &keyword.value, depth))
        }
        // execute(f"... {name}")
        Expr::FString(fstring) => !fstring
            .value
            .elements()
            .filter_map(ast::InterpolatedStringElement::as_interpolation)
            .all(|interpolation| allowable(checker, &interpolation.expression, depth)),
        _ => false,
    }
}

/// Returns `true` if `expr` is a variable that some statement extends with a risky value
/// (`query += f" AND {condition}"`).
fn extended_by_risky_value(checker: &Checker, expr: &Expr) -> bool {
    let Expr::Name(name) = expr else {
        return false;
    };
    let semantic = checker.semantic();
    let Some(binding_id) = semantic.resolve_name(name) else {
        return false;
    };
    let scope = &semantic.scopes[semantic.binding(binding_id).scope];
    scope.get_all(name.id.as_str()).any(|id| {
        matches!(
            semantic.binding(id).statement(semantic),
            Some(Stmt::AugAssign(assign))
                if matches!(assign.op, ast::Operator::Add | ast::Operator::Mod)
                    && !safe_value(checker, &assign.value, 0)
        )
    })
}

/// ODE8103
pub(crate) fn sql_injection(checker: &Checker, call: &ast::ExprCall, path: &Path) {
    // Matching pylint-odoo: queries in test files often format constants on purpose.
    if path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("test_"))
    {
        return;
    }
    // `test_staging` holds the checks that run against a staging copy; it is never installed in
    // production, so its queries are built from the test data rather than from a request.
    if path
        .components()
        .any(|component| component.as_os_str() == "test_staging")
    {
        return;
    }
    let Expr::Attribute(ast::ExprAttribute { value, attr, .. }) = call.func.as_ref() else {
        return;
    };
    if !matches!(attr.as_str(), "execute" | "executemany") {
        return;
    }
    let Some(cursor) = dotted_name(value) else {
        return;
    };
    if !checker
        .settings()
        .odoo
        .cursor_expr
        .contains(cursor.as_str(), CURSOR_EXPRS)
    {
        return;
    }
    // The query is the first positional argument; the optional second one carries the
    // parameters. Values passed as parameters don't make an interpolated query safe, so
    // the query is judged either way.
    let Some(query) = call.arguments.args.first() else {
        return;
    };
    let risky = is_risky_query(checker, query, 0)
        || assigned_value(checker, query).is_some_and(|value| is_risky_query(checker, value, 0))
        || extended_by_risky_value(checker, query);
    if risky {
        checker.report_diagnostic(SqlInjection, call.range());
    }
}
