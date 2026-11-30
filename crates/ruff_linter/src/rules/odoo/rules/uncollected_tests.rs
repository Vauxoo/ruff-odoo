use std::path::Path;

use rustc_hash::FxHashSet;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::statement_visitor::{StatementVisitor, walk_stmt};
use ruff_python_ast::{self as ast, Stmt};
use ruff_python_parser::parse_module;
use ruff_text_size::TextRange;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for a `tests/test_*.py` file, or a `tests/test_*` package, of an Odoo module that
/// `tests/__init__.py` does not import.
///
/// ## Why is this bad?
/// Odoo only runs the test modules that `<module>/tests/__init__.py` imports: the loader
/// imports the `tests` package and keeps the submodules named `test_*` it already has
/// (`_get_tests_modules` in `odoo/tests/loader.py`). A test file missing from that
/// `__init__.py` is not an error: its tests are simply never run, and a build that
/// reports `0 failed, 0 error(s) of N tests` with exit code 0 stays green. Nothing tells the
/// author that a test they wrote is dead.
///
/// Modules with `"installable": False` in the manifest are skipped: Odoo never loads them.
///
/// The rule runs on the test file itself, so a run limited to the changed files (a
/// pre-commit hook) reports a new test file at the moment it is added.
///
/// ## Example
/// ```python
/// # my_module/tests/__init__.py
/// from . import test_sale
///
/// # my_module/tests/test_purchase.py is never run
/// ```
///
/// Use instead:
/// ```python
/// # my_module/tests/__init__.py
/// from . import test_purchase, test_sale
/// ```
///
/// ## Limits
/// `tests/__init__.py` is parsed, never executed. These forms count as an import of
/// `test_a`: `from . import test_a`, `from .test_a import X`, the same inside `if` or `try`
/// blocks, and the absolute `from odoo.addons.<module>.tests import test_a` or
/// `import odoo.addons.<module>.tests.test_a`. Dynamic imports (`importlib`, `__import__`,
/// `from . import *`) are not resolved, so the files they load are reported: suppress the
/// rule on those files with `# noqa: ODW9508`.
///
/// The test methods are not counted: an imported file without any `test_*` method is not
/// reported. A `tests/__init__.py` with a syntax error is skipped here, since that file
/// reports its own syntax error.
///
/// ## Suppression
/// Add `# noqa: ODW9508` on the first line of the test file.
///
/// ## Rollout
/// The rule is in preview and, like the other `suspicious` rules, selected by default there.
/// A project that finds many disabled tests (a commented-out import is the usual cause) can
/// adopt it in steps: fix the files the first run reports, or list the remaining ones in
/// `per-file-ignores` (`"my_module/tests/test_old.py" = ["ODW9508"]`) until they are
/// either re-enabled or deleted. There is no autofix, because the fix lives in another
/// file, `tests/__init__.py`.
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "0.17.0.39", category = Category::Suspicious)]
pub(crate) struct TestFileNotImported {
    name: String,
    init_exists: bool,
}

impl Violation for TestFileNotImported {
    #[derive_message_formats]
    fn message(&self) -> String {
        let TestFileNotImported { name, init_exists } = self;
        if *init_exists {
            format!(
                "`{name}` is not imported by `tests/__init__.py`, so Odoo never runs its tests; add `from . import {name}`"
            )
        } else {
            format!(
                "`{name}` is not imported because `tests/__init__.py` does not exist, so Odoo never runs its tests; create it with `from . import {name}`"
            )
        }
    }
}

/// ## What it does
/// Checks for a `tests/` folder of an Odoo module from which Odoo collects no test at all:
/// it has no `test_*.py` file or `test_*` package, or `tests/__init__.py` imports none of
/// them.
///
/// ## Why is this bad?
/// When no test module is collected Odoo runs 0 tests of the module and only logs a
/// `WARNING` (`0 failed, 0 error(s) of 0 tests`). The exit code does not change, so the CI
/// stays green, and the folder makes the reader believe the module is tested.
/// [`test-file-not-imported`](test-file-not-imported.md) reports each file left out; this
/// rule reports that the folder as a whole runs nothing.
///
/// Modules with `"installable": False` in the manifest are skipped: Odoo never loads them.
///
/// The rule runs on `tests/__init__.py`. A `tests/` folder without `__init__.py` is not a
/// package: its test files are reported by `test-file-not-imported`, and a folder without
/// any Python file is never linted, so it is not seen.
///
/// ## Example
/// ```python
/// # my_module/tests/__init__.py
/// # Tests for my_module
/// ```
///
/// Use instead:
/// ```python
/// # my_module/tests/__init__.py
/// from . import test_sale
/// ```
///
/// Or remove the empty `tests/` folder until there is a test to put in it.
///
/// ## Limits
/// Same as [`test-file-not-imported`](test-file-not-imported.md): the imports are read, not
/// executed, and the test methods are not counted.
///
/// ## Suppression
/// Add `# noqa: ODW9509` on the first line of `tests/__init__.py`.
///
/// ## Rollout
/// Same as [`test-file-not-imported`](test-file-not-imported.md): preview only, no autofix.
/// A folder whose imports were all commented out on purpose is reported once; re-enable the
/// tests, delete the folder, or suppress the rule on that `__init__.py`.
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "0.17.0.39", category = Category::Suspicious)]
pub(crate) struct TestsFolderWithoutTests {
    has_test_files: bool,
}

impl Violation for TestsFolderWithoutTests {
    #[derive_message_formats]
    fn message(&self) -> String {
        if self.has_test_files {
            "No test file is imported by `tests/__init__.py`, so Odoo runs 0 tests of this module"
                .to_string()
        } else {
            "There is no `test_*.py` file in `tests/`, so Odoo runs 0 tests of this module"
                .to_string()
        }
    }
}

const TESTS_DIR: &str = "tests";
const TEST_PREFIX: &str = "test_";

/// The `tests` folder of an Odoo module, found from a file inside it.
struct TestsDir<'a> {
    /// `<module>/tests`.
    dir: &'a Path,
    /// The module's folder name, which `odoo.addons.<module>` spells.
    module: &'a str,
}

/// Returns the `<module>/tests` folder `dir` is, provided `<module>` holds a manifest.
///
/// Only the folder directly under the module counts, never a `tests` folder somewhere else
/// in the repository: a Python package's own `tests/` has no manifest next to it.
fn odoo_tests_dir(dir: &Path) -> Option<TestsDir<'_>> {
    if dir.file_name()?.to_str()? != TESTS_DIR {
        return None;
    }
    let module_dir = dir.parent()?;
    if !has_installable_manifest(module_dir) {
        return None;
    }
    Some(TestsDir {
        dir,
        module: module_dir.file_name()?.to_str()?,
    })
}

/// Returns `true` when `dir` holds a manifest of a module Odoo can install.
///
/// A module whose manifest says `"installable": False` is never loaded, so its tests are
/// never collected either way and there is nothing to report. A manifest that cannot be
/// read, or whose `installable` is not a literal, counts as installable: the module is
/// then checked, as every module was before the key was looked at.
fn has_installable_manifest(dir: &Path) -> bool {
    let Some(source) = ["__manifest__.py", "__openerp__.py"]
        .iter()
        .find_map(|manifest| std::fs::read_to_string(dir.join(manifest)).ok())
    else {
        return false;
    };
    let Ok(parsed) = parse_module(&source) else {
        return true;
    };
    let installable_is_false = parsed.suite().iter().any(|stmt| {
        let Stmt::Expr(ast::StmtExpr { value, .. }) = stmt else {
            return false;
        };
        let ast::Expr::Dict(dict) = value.as_ref() else {
            return false;
        };
        dict.items.iter().any(|item| {
            matches!(&item.key, Some(ast::Expr::StringLiteral(key)) if key.value.to_str() == "installable")
                && matches!(
                    &item.value,
                    ast::Expr::BooleanLiteral(ast::ExprBooleanLiteral { value: false, .. })
                )
        })
    });
    !installable_is_false
}

/// The test modules Odoo would collect from `tests/` on disk: the `test_*.py` files and the
/// `test_*` packages, by module name.
fn test_modules_on_disk(tests_dir: &Path) -> FxHashSet<String> {
    let Ok(entries) = std::fs::read_dir(tests_dir) else {
        return FxHashSet::default();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            if !name.starts_with(TEST_PREFIX) {
                return None;
            }
            if path.is_file() {
                return path
                    .extension()
                    .is_some_and(|extension| extension == "py")
                    .then(|| name.trim_end_matches(".py").to_string());
            }
            path.join("__init__.py").is_file().then(|| name.to_string())
        })
        .collect()
}

/// Collects the submodules of the `tests` package that a statement list imports.
struct ImportedTests<'a> {
    /// `odoo.addons.<module>.tests`.
    absolute_package: String,
    imported: &'a mut FxHashSet<String>,
}

impl ImportedTests<'_> {
    /// The submodule of `tests` a dotted path under `odoo.addons.<module>.tests` names.
    fn absolute_submodule(&self, dotted: &str) -> Option<String> {
        let rest = dotted.strip_prefix(self.absolute_package.as_str())?;
        let rest = rest.strip_prefix('.')?;
        rest.split('.').next().map(str::to_string)
    }
}

impl StatementVisitor<'_> for ImportedTests<'_> {
    fn visit_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::ImportFrom(ast::StmtImportFrom {
                module,
                names,
                level,
                ..
            }) => {
                let module = module.as_ref().map(ast::Identifier::as_str);
                let submodule = match (level, module) {
                    // `from .a import X`, `from .a.b import X`: the submodule `a`.
                    (1, Some(module)) => module.split('.').next().map(str::to_string),
                    // `from . import a, b`.
                    (1, None) => {
                        self.imported
                            .extend(names.iter().map(|alias| alias.name.to_string()));
                        None
                    }
                    (0, Some(module)) => {
                        if module == self.absolute_package {
                            // `from odoo.addons.<module>.tests import a`.
                            self.imported
                                .extend(names.iter().map(|alias| alias.name.to_string()));
                            None
                        } else {
                            // `from odoo.addons.<module>.tests.a import X`.
                            self.absolute_submodule(module)
                        }
                    }
                    _ => None,
                };
                self.imported.extend(submodule);
            }
            Stmt::Import(ast::StmtImport { names, .. }) => {
                // `import odoo.addons.<module>.tests.a` loads the submodule all the same.
                let submodules: Vec<_> = names
                    .iter()
                    .filter_map(|alias| self.absolute_submodule(alias.name.as_str()))
                    .collect();
                self.imported.extend(submodules);
            }
            _ => {}
        }
        walk_stmt(self, stmt);
    }
}

fn imported_tests(suite: &[Stmt], module: &str) -> FxHashSet<String> {
    let mut imported = FxHashSet::default();
    let mut visitor = ImportedTests {
        absolute_package: format!("odoo.addons.{module}.{TESTS_DIR}"),
        imported: &mut imported,
    };
    visitor.visit_body(suite);
    imported
}

/// The test modules `tests/__init__.py` imports, read from disk. `None` when the file
/// exists but does not parse; an absent file imports nothing.
fn imported_tests_on_disk(tests: &TestsDir) -> Option<(bool, FxHashSet<String>)> {
    let init = tests.dir.join("__init__.py");
    let Ok(source) = std::fs::read_to_string(&init) else {
        return Some((false, FxHashSet::default()));
    };
    let parsed = parse_module(&source).ok()?;
    Some((true, imported_tests(parsed.suite(), tests.module)))
}

/// ODW9508
pub(crate) fn test_file_not_imported(checker: &Checker, path: &Path) {
    let Some(parent) = path.parent() else {
        return;
    };
    let file_name = path.file_name().and_then(|name| name.to_str());
    // `tests/test_a.py` is the module `test_a`; `tests/test_a/__init__.py` is the package.
    let (tests, name) = if file_name == Some("__init__.py") {
        let Some(name) = parent.file_name().and_then(|name| name.to_str()) else {
            return;
        };
        let Some(tests) = parent.parent().and_then(odoo_tests_dir) else {
            return;
        };
        (tests, name)
    } else {
        let Some(name) = file_name.and_then(|name| name.strip_suffix(".py")) else {
            return;
        };
        let Some(tests) = odoo_tests_dir(parent) else {
            return;
        };
        (tests, name)
    };
    if !name.starts_with(TEST_PREFIX) {
        return;
    }
    let Some((init_exists, imported)) = imported_tests_on_disk(&tests) else {
        return;
    };
    if imported.contains(name) {
        return;
    }
    checker.report_diagnostic(
        TestFileNotImported {
            name: name.to_string(),
            init_exists,
        },
        TextRange::default(),
    );
}

/// ODW9509
pub(crate) fn tests_folder_without_tests(checker: &Checker, path: &Path) {
    if path.file_name().and_then(|name| name.to_str()) != Some("__init__.py") {
        return;
    }
    let Some(tests) = path.parent().and_then(odoo_tests_dir) else {
        return;
    };
    // `tests/__init__.py` is the file being linted, so read its imports from the buffer in
    // memory (stdin and editors lint text that is not on disk yet). A file that does not
    // parse already reports its own syntax error, and its recovered AST would only
    // invent a second, misleading finding.
    let Ok(parsed) = parse_module(checker.source()) else {
        return;
    };
    let imported = imported_tests(parsed.suite(), tests.module);
    let on_disk = test_modules_on_disk(tests.dir);
    if on_disk.iter().any(|name| imported.contains(name)) {
        return;
    }
    checker.report_diagnostic(
        TestsFolderWithoutTests {
            has_test_files: !on_disk.is_empty(),
        },
        TextRange::default(),
    );
}
