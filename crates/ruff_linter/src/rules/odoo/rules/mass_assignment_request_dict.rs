use std::collections::HashSet;
use std::path::Path;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, CmpOp, Expr, Operator, Stmt};
use ruff_text_size::{Ranged, TextRange};

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::odoo::helpers::{dotted_name, is_odoo_controller_class};

/// ## What it does
/// Checks, inside the methods of an Odoo controller, for a dictionary received from the
/// request that reaches `create()` or `write()` whole.
///
/// The dictionary comes from the signature of the method: `**kwargs`, a parameter
/// annotated `dict` or `list`, or a parameter called `post`, `kw`, `kwargs`, `params` or
/// `payload`, or `data`, `vals` or `values` in a method decorated with `@http.route`. The rule follows it through assignments,
/// copies (`dict(post)`, `post.copy()`, `{**post}`), `.get()`, `.pop()`, indexing,
/// comprehensions that do not filter the keys, and calls to `self` helpers.
///
/// ## Why is this bad?
/// The caller of the route chooses which fields are set (CWE-915, mass assignment). With
/// `sudo()` it can set fields it has no right to, such as `partner_id`, `groups_id` or
/// `state`.
///
/// A key allow-list silences the mark, and so does refusing the keys that are not on one:
/// a comprehension filtered with `if key in ALLOWED`, `set(post) - ALLOWED` followed by a
/// `raise`, `set(post).issubset(ALLOWED)`, `any(key not in ALLOWED for key in post)`, or a
/// call to a `_check_*`, `_validate_*`, `_ensure_*`, `_refuse_*`, `_assert_*` or `_reject_*`
/// helper. A deny-list is still reported, on purpose.
///
/// ## Example
/// ```python
/// @http.route("/my/orders/<int:order_id>/update", type="http", auth="user")
/// def update_order(self, order_id, **post):
///     order = request.env["sale.order"].browse(order_id)
///     order.write(post)
/// ```
///
/// Use instead:
/// ```python
/// ALLOWED_FIELDS = ("note", "client_order_ref")
///
///
/// @http.route("/my/orders/<int:order_id>/update", type="http", auth="user")
/// def update_order(self, order_id, **post):
///     order = request.env["sale.order"].browse(order_id)
///     order.write({key: post[key] for key in ALLOWED_FIELDS if key in post})
/// ```
///
/// ## Known limits
/// - The dictionary has to enter through the signature. `request.params`,
///   `request.get_json_data()` and the raw body are not followed.
/// - `values.update(post)` and a loop that copies the keys one by one are not followed.
/// - Only a name or a dictionary display is judged as the argument of `create()` or
///   `write()`: `create(dict(post, state="draft"))` and `write(data["record"])` are not
///   reported.
/// - A helper defined in the same file that receives the dictionary is not entered, except
///   that a call to a `self` method with the dictionary as an argument counts as passing it
///   on. A helper that filters the keys under any other name
///   is reported.
/// - Only classes in a `controllers` location, as `prefer-env-translation` understands it.
///
/// Silence one mark with `# noqa: ODS9501`.
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "0.17.0.42", category = Category::Security)]
pub(crate) struct MassAssignmentRequestDict;

impl Violation for MassAssignmentRequestDict {
    #[derive_message_formats]
    fn message(&self) -> String {
        "A dictionary received from the request reaches `create()`/`write()` whole, so the \
         caller chooses which fields are set. Keep only the keys on an allow-list, or refuse \
         the unknown ones"
            .to_string()
    }
}

/// Names that count as request data in any method of a controller, when the parameter has
/// no annotation.
const REQUEST_DICT_NAMES: &[&str] = &["post", "kw", "kwargs", "params", "payload"];

/// Names that count as request data only in a method that is a route: elsewhere `data` and
/// `values` are as likely to be what a caller built from a filtered form.
const ROUTE_REQUEST_DICT_NAMES: &[&str] = &["data", "vals", "values"];

/// Annotations that say the parameter is a scalar, whatever it is called.
const SCALAR_ANNOTATIONS: &[&str] = &["int", "str", "float", "bool", "bytes"];

/// Annotations that say the parameter is a container.
const CONTAINER_ANNOTATIONS: &[&str] = &["dict", "list", "Dict", "List", "Mapping"];

/// Calls that hand back a file-like object, whose `write` is not the ORM's.
const FILE_LIKE_FACTORIES: &[&str] = &[
    "open",
    "io.open",
    "io.BytesIO",
    "io.StringIO",
    "BytesIO",
    "StringIO",
];

/// Methods of a dictionary whose result still carries what the caller sent.
const DICT_VIEW_METHODS: &[&str] = &[
    "get",
    "pop",
    "popitem",
    "setdefault",
    "copy",
    "items",
    "values",
    "keys",
];

/// Calls that wrap or copy their argument without changing what it holds.
const COPY_CALLS: &[&str] = &[
    "dict",
    "list",
    "tuple",
    "set",
    "frozenset",
    "sorted",
    "copy",
    "deepcopy",
];

/// ODS9501
pub(crate) fn mass_assignment_request_dict(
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
        let is_route = function_def.decorator_list.iter().any(is_route_decorator);
        let mut flow = Flow::new(request_dict_parameters(&function_def.parameters, is_route));
        if flow.tainted.is_empty() {
            continue;
        }
        flow.refused = refused_names(&function_def.body);
        flow.visit_body(&function_def.body);
        for range in flow.sinks {
            checker.report_diagnostic(MassAssignmentRequestDict, range);
        }
    }
}

/// `@http.route(...)` and `@route(...)`.
fn is_route_decorator(decorator: &ast::Decorator) -> bool {
    let Expr::Call(ast::ExprCall { func, .. }) = &decorator.expression else {
        return false;
    };
    dotted_name(func).is_some_and(|name| matches!(name.as_str(), "http.route" | "route"))
}

fn annotation_name(annotation: &Expr) -> Option<&str> {
    match annotation {
        Expr::Name(ast::ExprName { id, .. }) => Some(id.as_str()),
        Expr::Subscript(ast::ExprSubscript { value, .. }) => annotation_name(value),
        Expr::Attribute(ast::ExprAttribute { attr, .. }) => Some(attr.as_str()),
        _ => None,
    }
}

/// The parameters of a method that carry request data.
fn request_dict_parameters(parameters: &ast::Parameters, is_route: bool) -> HashSet<String> {
    let mut names = HashSet::new();
    if let Some(kwarg) = &parameters.kwarg {
        names.insert(kwarg.name.to_string());
    }
    for parameter in parameters
        .posonlyargs
        .iter()
        .chain(&parameters.args)
        .chain(&parameters.kwonlyargs)
        .map(|with_default| &with_default.parameter)
    {
        let name = parameter.name.as_str();
        if matches!(name, "self" | "cls") {
            continue;
        }
        let annotation = parameter.annotation.as_deref().and_then(annotation_name);
        let is_request_dict = match annotation {
            Some(annotation) if SCALAR_ANNOTATIONS.contains(&annotation) => false,
            Some(annotation) if CONTAINER_ANNOTATIONS.contains(&annotation) => true,
            _ => {
                REQUEST_DICT_NAMES.contains(&name)
                    || (is_route && ROUTE_REQUEST_DICT_NAMES.contains(&name))
            }
        };
        if is_request_dict {
            names.insert(name.to_string());
        }
    }
    names
}

/// The name a refusal test reads the keys of: `post`, `set(post)`, `post.keys()` and
/// `set(post.keys())` all answer `post`.
fn keys_of(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Name(ast::ExprName { id, .. }) => Some(id.as_str()),
        Expr::Call(ast::ExprCall {
            func, arguments, ..
        }) => match func.as_ref() {
            Expr::Name(ast::ExprName { id, .. })
                if matches!(id.as_str(), "set" | "frozenset" | "list")
                    && arguments.args.len() == 1 =>
            {
                keys_of(&arguments.args[0])
            }
            Expr::Attribute(ast::ExprAttribute { value, attr, .. })
                if attr.as_str() == "keys" && arguments.args.is_empty() =>
            {
                keys_of(value)
            }
            _ => None,
        },
        _ => None,
    }
}

/// Finds the dictionaries whose unknown keys the function refuses: a set difference, an
/// `issubset` or an `any(key not in ...)` over their keys, in a function that also raises.
#[derive(Default)]
struct Refusals {
    names: HashSet<String>,
    raises: bool,
}

impl<'a> Visitor<'a> for Refusals {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if matches!(stmt, Stmt::Raise(_)) {
            self.raises = true;
        }
        visitor::walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::BinOp(ast::ExprBinOp {
                left,
                op: Operator::Sub,
                ..
            }) => {
                if let Some(name) = keys_of(left) {
                    self.names.insert(name.to_string());
                }
            }
            Expr::Call(ast::ExprCall {
                func, arguments, ..
            }) => match func.as_ref() {
                Expr::Attribute(ast::ExprAttribute { value, attr, .. })
                    if attr.as_str() == "issubset" =>
                {
                    if let Some(name) = keys_of(value) {
                        self.names.insert(name.to_string());
                    }
                }
                Expr::Name(ast::ExprName { id, .. }) if id.as_str() == "any" => {
                    if let Some(Expr::Generator(generator)) = arguments.args.first() {
                        let negated_membership = matches!(
                            generator.elt.as_ref(),
                            Expr::Compare(ast::ExprCompare { ops, .. })
                                if ops.first() == Some(&CmpOp::NotIn)
                        );
                        if negated_membership {
                            for comprehension in &generator.generators {
                                if let Some(name) = keys_of(&comprehension.iter) {
                                    self.names.insert(name.to_string());
                                }
                            }
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
        visitor::walk_expr(self, expr);
    }
}

fn refused_names(body: &[Stmt]) -> HashSet<String> {
    let mut refusals = Refusals::default();
    refusals.visit_body(body);
    if refusals.raises {
        refusals.names
    } else {
        HashSet::new()
    }
}

/// Walks one method in source order, keeping the set of names that hold request data.
struct Flow {
    tainted: HashSet<String>,
    refused: HashSet<String>,
    file_like: HashSet<String>,
    sinks: Vec<TextRange>,
}

impl Flow {
    fn new(tainted: HashSet<String>) -> Self {
        Self {
            tainted,
            refused: HashSet::new(),
            file_like: HashSet::new(),
            sinks: Vec::new(),
        }
    }

    fn is_tainted(&self, expr: &Expr, local: &HashSet<String>) -> bool {
        match expr {
            Expr::Name(ast::ExprName { id, .. }) => {
                (self.tainted.contains(id.as_str()) || local.contains(id.as_str()))
                    && !self.refused.contains(id.as_str())
            }
            Expr::Subscript(ast::ExprSubscript { value, .. })
            | Expr::Starred(ast::ExprStarred { value, .. })
            | Expr::Await(ast::ExprAwait { value, .. })
            | Expr::Named(ast::ExprNamed { value, .. }) => self.is_tainted(value, local),
            Expr::Dict(ast::ExprDict { items, .. }) => items
                .iter()
                .any(|item| item.key.is_none() && self.is_tainted(&item.value, local)),
            Expr::List(ast::ExprList { elts, .. })
            | Expr::Tuple(ast::ExprTuple { elts, .. })
            | Expr::Set(ast::ExprSet { elts, .. }) => {
                elts.iter().any(|elt| self.is_tainted(elt, local))
            }
            Expr::BoolOp(ast::ExprBoolOp { values, .. }) => {
                values.iter().any(|value| self.is_tainted(value, local))
            }
            Expr::If(ast::ExprIf { body, orelse, .. }) => {
                self.is_tainted(body, local) || self.is_tainted(orelse, local)
            }
            Expr::Call(call) => self.call_is_tainted(call, local),
            Expr::ListComp(ast::ExprListComp {
                elt, generators, ..
            })
            | Expr::SetComp(ast::ExprSetComp {
                elt, generators, ..
            })
            | Expr::Generator(ast::ExprGenerator {
                elt, generators, ..
            }) => self
                .comprehension_scope(generators, local)
                .is_some_and(|scope| {
                    // `dict((key, post[key]) for key in ALLOWED)`: a list of pairs is a keyed
                    // structure, and it belongs to the caller only when its keys do.
                    match elt.as_ref() {
                        Expr::Tuple(ast::ExprTuple { elts, .. }) if elts.len() == 2 => {
                            self.is_tainted(&elts[0], &scope)
                        }
                        _ => self.is_tainted(elt, &scope),
                    }
                }),
            // A dictionary comprehension is the caller's when the *keys* are: a fixed set of
            // keys filled from request values is the safe shape.
            Expr::DictComp(ast::ExprDictComp {
                key,
                value,
                generators,
                ..
            }) => self
                .comprehension_scope(generators, local)
                .is_some_and(|scope| self.is_tainted(key.as_deref().unwrap_or(value), &scope)),
            _ => false,
        }
    }

    /// The names a comprehension binds from request data, or `None` when one of its `if`
    /// clauses keeps only the keys on an allow-list (`if key in ALLOWED`).
    fn comprehension_scope(
        &self,
        generators: &[ast::Comprehension],
        local: &HashSet<String>,
    ) -> Option<HashSet<String>> {
        let mut scope = local.clone();
        for generator in generators {
            if self.is_tainted(&generator.iter, &scope) {
                bind_names(&generator.target, &mut scope);
            }
            if generator
                .ifs
                .iter()
                .any(|condition| self.is_allow_list_filter(condition, &scope))
            {
                return None;
            }
        }
        Some(scope)
    }

    fn is_allow_list_filter(&self, condition: &Expr, scope: &HashSet<String>) -> bool {
        match condition {
            Expr::Compare(ast::ExprCompare { ops, operands, .. }) => {
                ops.first() == Some(&CmpOp::In)
                    && operands
                        .get(1)
                        .is_some_and(|comparator| !self.is_tainted(comparator, scope))
            }
            Expr::BoolOp(ast::ExprBoolOp {
                op: ast::BoolOp::And,
                values,
                ..
            }) => values
                .iter()
                .any(|value| self.is_allow_list_filter(value, scope)),
            _ => false,
        }
    }

    fn call_is_tainted(&self, call: &ast::ExprCall, local: &HashSet<String>) -> bool {
        // Keyword arguments are not followed: `self.hook(**kwargs)` hands the helper a set of
        // named values, and the helper is the one that decides what it accepts.
        let any_argument_tainted = || {
            call.arguments
                .args
                .iter()
                .any(|argument| self.is_tainted(argument, local))
        };
        match call.func.as_ref() {
            Expr::Name(ast::ExprName { id, .. }) => {
                let name = id.as_str();
                !is_checker_name(name) && COPY_CALLS.contains(&name) && any_argument_tainted()
            }
            Expr::Attribute(ast::ExprAttribute { value, attr, .. }) => {
                let name = attr.as_str();
                if is_checker_name(name) {
                    return false;
                }
                if COPY_CALLS.contains(&name) && any_argument_tainted() {
                    return true;
                }
                if DICT_VIEW_METHODS.contains(&name) && self.is_tainted(value, local) {
                    return true;
                }
                matches!(value.as_ref(), Expr::Name(ast::ExprName { id, .. })
                    if matches!(id.as_str(), "self" | "cls"))
                    && any_argument_tainted()
            }
            _ => false,
        }
    }

    fn assign(&mut self, target: &Expr, tainted: bool) {
        match target {
            Expr::Name(ast::ExprName { id, .. }) => {
                if tainted {
                    self.tainted.insert(id.to_string());
                } else {
                    self.tainted.remove(id.as_str());
                }
            }
            Expr::Tuple(ast::ExprTuple { elts, .. }) | Expr::List(ast::ExprList { elts, .. }) => {
                for elt in elts {
                    self.assign(elt, tainted);
                }
            }
            _ => {}
        }
    }
}

/// `_check_form_fields(post)` and `_validate_values(post)` (also `ensure_`, `refuse_`,
/// `assert_` and `reject_`, with or without the leading underscore) are how a controller says "this
/// refused what it does not know", so their result and their argument stop being request data.
fn is_checker_name(name: &str) -> bool {
    let name = name.strip_prefix('_').unwrap_or(name);
    CHECKER_PREFIXES.iter().any(|prefix| {
        name.strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('_'))
    })
}

/// Verbs that open the name of a helper which refuses what it does not know.
const CHECKER_PREFIXES: &[&str] = &["check", "validate", "ensure", "refuse", "assert", "reject"];

fn bind_names(target: &Expr, scope: &mut HashSet<String>) {
    match target {
        Expr::Name(ast::ExprName { id, .. }) => {
            scope.insert(id.to_string());
        }
        Expr::Tuple(ast::ExprTuple { elts, .. }) | Expr::List(ast::ExprList { elts, .. }) => {
            for elt in elts {
                bind_names(elt, scope);
            }
        }
        _ => {}
    }
}

impl<'a> Visitor<'a> for Flow {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(_) | Stmt::ClassDef(_) => {}
            Stmt::Assign(ast::StmtAssign { targets, value, .. }) => {
                visitor::walk_stmt(self, stmt);
                let tainted = self.is_tainted(value, &HashSet::new());
                if is_file_like_factory(value) {
                    for target in targets {
                        if let Expr::Name(ast::ExprName { id, .. }) = target {
                            self.file_like.insert(id.to_string());
                        }
                    }
                }
                for target in targets {
                    self.assign(target, tainted);
                }
            }
            Stmt::AnnAssign(ast::StmtAnnAssign {
                target,
                value: Some(value),
                ..
            }) => {
                visitor::walk_stmt(self, stmt);
                let tainted = self.is_tainted(value, &HashSet::new());
                self.assign(target, tainted);
            }
            Stmt::AugAssign(ast::StmtAugAssign { target, value, .. }) => {
                visitor::walk_stmt(self, stmt);
                if self.is_tainted(value, &HashSet::new()) {
                    self.assign(target, true);
                }
            }
            Stmt::For(ast::StmtFor { target, iter, .. }) => {
                if self.is_tainted(iter, &HashSet::new()) {
                    let mut bound = HashSet::new();
                    bind_names(target, &mut bound);
                    self.tainted.extend(bound);
                }
                visitor::walk_stmt(self, stmt);
            }
            Stmt::With(ast::StmtWith { items, .. }) => {
                for item in items {
                    if is_file_like_factory(&item.context_expr) {
                        if let Some(Expr::Name(ast::ExprName { id, .. })) =
                            item.optional_vars.as_deref()
                        {
                            self.file_like.insert(id.to_string());
                        }
                    }
                }
                visitor::walk_stmt(self, stmt);
            }
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        if let Expr::Call(call) = expr {
            self.visit_call(call);
        }
        visitor::walk_expr(self, expr);
    }
}

impl Flow {
    fn visit_call(&mut self, call: &ast::ExprCall) {
        let Expr::Attribute(ast::ExprAttribute { value, attr, .. }) = call.func.as_ref() else {
            if let Expr::Name(ast::ExprName { id, .. }) = call.func.as_ref() {
                if is_checker_name(id.as_str()) {
                    self.refuse_arguments(call);
                }
            }
            return;
        };
        let name = attr.as_str();
        if is_checker_name(name) {
            self.refuse_arguments(call);
            return;
        }
        if !matches!(name, "create" | "write") {
            return;
        }
        if matches!(value.as_ref(), Expr::Name(ast::ExprName { id, .. })
            if self.file_like.contains(id.as_str()))
        {
            return;
        }
        // Only a name or a dictionary display is judged. An argument that is itself an
        // expression (`write(data["record"])`, `create(self._prepare(post))`) is somebody's
        // computation of the values, and the dictionary was reshaped before it got here.
        if let Some(argument) = call
            .arguments
            .args
            .first()
            .filter(|argument| matches!(argument, Expr::Name(_) | Expr::Dict(_)))
        {
            if self.is_tainted(argument, &HashSet::new()) {
                self.sinks.push(argument.range());
            }
        }
    }

    /// A call to a `_check_*`/`_validate_*` helper refuses what it does not know about the
    /// names it receives, so they stop being request data from there on.
    fn refuse_arguments(&mut self, call: &ast::ExprCall) {
        for argument in &call.arguments.args {
            if let Expr::Name(ast::ExprName { id, .. }) = argument {
                self.tainted.remove(id.as_str());
            }
        }
    }
}

fn is_file_like_factory(expr: &Expr) -> bool {
    let Expr::Call(ast::ExprCall { func, .. }) = expr else {
        return false;
    };
    dotted_name(func).is_some_and(|name| FILE_LIKE_FACTORIES.contains(&name.as_str()))
}
