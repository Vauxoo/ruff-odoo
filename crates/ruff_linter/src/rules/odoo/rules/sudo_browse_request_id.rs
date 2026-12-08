use std::collections::HashSet;
use std::path::Path;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, Expr, Stmt};
use ruff_text_size::{Ranged, TextRange};

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::odoo::helpers::is_odoo_controller_class;

/// ## What it does
/// Checks, inside the methods of an Odoo controller, for a value taken from the request
/// that is resolved with `sudo().browse(...)` in a function that shows no access check.
///
/// The value comes from the signature of the method (any parameter, `**kwargs` included)
/// and is followed through assignments and calls, so `int(kwargs.get("id"))` is still the
/// request's. `sudo()` can come straight before `browse`, through `with_context(...)`, or
/// from a variable that holds the `sudo()` environment.
///
/// ## Why is this bad?
/// `sudo()` skips the record rules, so any caller can reach a record of another owner just
/// by changing the id in the request (CWE-639, insecure direct object reference).
///
/// The function is left alone when it contains a check of access anywhere in its body:
/// `check_access_rule`, `check_access_rights`, `check_access`, `_document_check_access`,
/// `has_access`, `check_access_token`, `consteq(...)` or `raise AccessError(...)`.
///
/// ## Example
/// ```python
/// @http.route("/my/orders/<int:order_id>", type="http", auth="user")
/// def order(self, order_id):
///     order = request.env["sale.order"].sudo().browse(order_id)
///     return request.render("tpl", {"order": order})
/// ```
///
/// Use instead:
/// ```python
/// @http.route("/my/orders/<int:order_id>", type="http", auth="user")
/// def order(self, order_id):
///     order = request.env["sale.order"].search([("id", "=", order_id)], limit=1)
///     return request.render("tpl", {"order": order})
/// ```
///
/// ## Known limits
/// - The message says that *no check is visible*: a check done by the caller of the
///   function is not seen.
/// - A check anywhere in the function counts, even when it does not govern the `sudo()`
///   record, such as a token that is compared and then ignored.
/// - An owner comparison without a call from the list above or an `AccessError`
///   (`order.partner_id != request.env.user.partner_id`) is not recognized, and is
///   reported. So is a check done by a helper whose name is not on the list.
/// - It does not see `request.env(su=True)`, `with_user(SUPERUSER)`, `sudo().search(...)`,
///   a list of ids split from a string, an id read from the JSON body or `request.params`,
///   or an id loaded by a helper in the same file.
/// - Any value computed from a parameter counts as the request's, so `sudo().browse(id)`
///   with an id the method built itself from one of its arguments is reported.
///
/// Silence one mark with `# noqa: ODS9502`.
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "0.17.0.42", category = Category::Security)]
pub(crate) struct SudoBrowseRequestId;

impl Violation for SudoBrowseRequestId {
    #[derive_message_formats]
    fn message(&self) -> String {
        "A record id taken from the request is resolved with `sudo()`, and no access or \
         ownership check is visible in this function (the check may live in the caller). \
         Resolve the id with the user's rights (`search([(\"id\", \"=\", record_id)])`), or \
         check access on the record before using it: `check_access_rights` and \
         `check_access_rule`, `check_access`, `_document_check_access`, an access token, or \
         the owner"
            .to_string()
    }
}

/// Calls that check the access of the user to a record. Matched by the name of the method
/// or function, whatever it is called on.
const ACCESS_CHECKS: &[&str] = &[
    "check_access_rule",
    "check_access_rights",
    "check_access",
    "_document_check_access",
    "has_access",
    "check_access_token",
    "consteq",
];

/// ODS9502
pub(crate) fn sudo_browse_request_id(
    checker: &Checker,
    class_def: &ast::StmtClassDef,
    path: &Path,
) {
    if !is_odoo_controller_class(checker.semantic(), class_def, path) {
        return;
    }
    for stmt in &class_def.body {
        let Stmt::FunctionDef(function_def) = stmt else {
            continue;
        };
        let mut guards = Guards::default();
        guards.visit_body(&function_def.body);
        if guards.found {
            continue;
        }
        let mut flow = Flow::new(parameter_names(&function_def.parameters));
        if flow.tainted.is_empty() {
            continue;
        }
        flow.visit_body(&function_def.body);
        for range in flow.sinks {
            checker.report_diagnostic(SudoBrowseRequestId, range);
        }
    }
}

/// Every parameter of the method but `self` and `cls`: the route hands them all over.
fn parameter_names(parameters: &ast::Parameters) -> HashSet<String> {
    parameters
        .posonlyargs
        .iter()
        .chain(&parameters.args)
        .chain(&parameters.kwonlyargs)
        .map(|with_default| &with_default.parameter)
        .chain(parameters.vararg.as_deref())
        .chain(parameters.kwarg.as_deref())
        .map(|parameter| parameter.name.to_string())
        .filter(|name| !matches!(name.as_str(), "self" | "cls"))
        .collect()
}

/// Finds a check of access anywhere in a function.
#[derive(Default)]
struct Guards {
    found: bool,
}

impl<'a> Visitor<'a> for Guards {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if let Stmt::Raise(ast::StmtRaise {
            exc: Some(exception),
            ..
        }) = stmt
        {
            if let Expr::Call(ast::ExprCall { func, .. }) = exception.as_ref() {
                if callee_name(func) == Some("AccessError") {
                    self.found = true;
                }
            }
        }
        visitor::walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        if let Expr::Call(ast::ExprCall { func, .. }) = expr {
            if callee_name(func).is_some_and(|name| ACCESS_CHECKS.contains(&name)) {
                self.found = true;
            }
        }
        visitor::walk_expr(self, expr);
    }
}

fn callee_name(func: &Expr) -> Option<&str> {
    match func {
        Expr::Name(ast::ExprName { id, .. }) => Some(id.as_str()),
        Expr::Attribute(ast::ExprAttribute { attr, .. }) => Some(attr.as_str()),
        _ => None,
    }
}

/// Walks one method in source order, keeping the names that hold request data and the names
/// that hold a `sudo()` environment.
struct Flow {
    tainted: HashSet<String>,
    sudo_names: HashSet<String>,
    sinks: Vec<TextRange>,
}

impl Flow {
    fn new(tainted: HashSet<String>) -> Self {
        Self {
            tainted,
            sudo_names: HashSet::new(),
            sinks: Vec::new(),
        }
    }

    fn is_tainted(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Name(ast::ExprName { id, .. }) => self.tainted.contains(id.as_str()),
            Expr::Attribute(ast::ExprAttribute { value, .. })
            | Expr::Subscript(ast::ExprSubscript { value, .. })
            | Expr::Starred(ast::ExprStarred { value, .. })
            | Expr::Await(ast::ExprAwait { value, .. })
            | Expr::Named(ast::ExprNamed { value, .. }) => self.is_tainted(value),
            Expr::List(ast::ExprList { elts, .. })
            | Expr::Tuple(ast::ExprTuple { elts, .. })
            | Expr::Set(ast::ExprSet { elts, .. }) => elts.iter().any(|elt| self.is_tainted(elt)),
            Expr::BoolOp(ast::ExprBoolOp { values, .. }) => {
                values.iter().any(|value| self.is_tainted(value))
            }
            Expr::If(ast::ExprIf { body, orelse, .. }) => {
                self.is_tainted(body) || self.is_tainted(orelse)
            }
            Expr::Call(ast::ExprCall {
                func, arguments, ..
            }) => {
                arguments
                    .args
                    .iter()
                    .any(|argument| self.is_tainted(argument))
                    || arguments
                        .keywords
                        .iter()
                        .any(|keyword| self.is_tainted(&keyword.value))
                    || matches!(func.as_ref(), Expr::Attribute(ast::ExprAttribute { value, .. })
                        if self.is_tainted(value))
            }
            _ => false,
        }
    }

    /// `env.sudo()`, `env.sudo().with_context(...)` and a name bound to either. `sudo(False)`
    /// goes the other way, back to the rights of the user.
    fn is_sudo(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Name(ast::ExprName { id, .. }) => self.sudo_names.contains(id.as_str()),
            Expr::Call(ast::ExprCall {
                func, arguments, ..
            }) => match func.as_ref() {
                Expr::Attribute(ast::ExprAttribute { value, attr, .. }) => match attr.as_str() {
                    "sudo" => !is_false_flag(arguments),
                    "with_context" => self.is_sudo(value),
                    _ => false,
                },
                _ => false,
            },
            _ => false,
        }
    }

    fn assign(&mut self, target: &Expr, tainted: bool, sudo: bool) {
        match target {
            Expr::Name(ast::ExprName { id, .. }) => {
                for (set, on) in [(&mut self.tainted, tainted), (&mut self.sudo_names, sudo)] {
                    if on {
                        set.insert(id.to_string());
                    } else {
                        set.remove(id.as_str());
                    }
                }
            }
            Expr::Tuple(ast::ExprTuple { elts, .. }) | Expr::List(ast::ExprList { elts, .. }) => {
                for elt in elts {
                    self.assign(elt, tainted, false);
                }
            }
            _ => {}
        }
    }
}

/// `sudo(False)`: the call that gives the rights of the user back.
fn is_false_flag(arguments: &ast::Arguments) -> bool {
    arguments.args.first().is_some_and(|argument| {
        matches!(
            argument,
            Expr::BooleanLiteral(ast::ExprBooleanLiteral { value: false, .. })
        )
    })
}

impl<'a> Visitor<'a> for Flow {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(_) | Stmt::ClassDef(_) => {}
            Stmt::Assign(ast::StmtAssign { targets, value, .. }) => {
                visitor::walk_stmt(self, stmt);
                let (tainted, sudo) = (self.is_tainted(value), self.is_sudo(value));
                for target in targets {
                    self.assign(target, tainted, sudo);
                }
            }
            Stmt::AnnAssign(ast::StmtAnnAssign {
                target,
                value: Some(value),
                ..
            }) => {
                visitor::walk_stmt(self, stmt);
                let (tainted, sudo) = (self.is_tainted(value), self.is_sudo(value));
                self.assign(target, tainted, sudo);
            }
            Stmt::For(ast::StmtFor { target, iter, .. }) => {
                let tainted = self.is_tainted(iter);
                self.assign(target, tainted, false);
                visitor::walk_stmt(self, stmt);
            }
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        if let Expr::Call(ast::ExprCall {
            func, arguments, ..
        }) = expr
        {
            if let Expr::Attribute(ast::ExprAttribute { value, attr, .. }) = func.as_ref() {
                if attr.as_str() == "browse" && self.is_sudo(value) {
                    if let Some(argument) = arguments.args.first() {
                        if self.is_tainted(argument) {
                            self.sinks.push(argument.range());
                        }
                    }
                }
            }
        }
        visitor::walk_expr(self, expr);
    }
}
