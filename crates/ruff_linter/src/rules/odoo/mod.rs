//! Rules from [odoo](https://pypi.org/project/pylint-odoo/).
pub(crate) mod helpers;
pub(crate) mod removals;
pub(crate) mod rules;
pub mod settings;
pub(crate) mod signatures;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::assert_diagnostics;
    use crate::registry::Rule;
    use crate::settings::LinterSettings;
    use crate::test::test_path;

    #[test_case(
        Rule::ManifestRequiredKey,
        Path::new("manifest_required_key/__manifest__.py")
    )]
    #[test_case(
        Rule::ManifestDeprecatedKey,
        Path::new("manifest_deprecated_key/__manifest__.py")
    )]
    #[test_case(Rule::InvalidOdooMethodCall, Path::new("invalid_odoo_method_call.py"))]
    #[test_case(Rule::RemovedOdooMethodCall, Path::new("removed_odoo_method_call.py"))]
    #[test_case(Rule::UseVimComment, Path::new("use_vim_comment.py"))]
    #[test_case(Rule::ExceptPass, Path::new("except_pass.py"))]
    #[test_case(Rule::MethodRequiredSuper, Path::new("method_required_super.py"))]
    #[test_case(Rule::UnusedLogger, Path::new("unused_logger_0.py"))]
    #[test_case(Rule::UnusedLogger, Path::new("unused_logger_1.py"))]
    #[test_case(Rule::UnusedLogger, Path::new("unused_logger_2.py"))]
    #[test_case(Rule::UnusedLogger, Path::new("unused_logger_3.py"))]
    #[test_case(
        Rule::AttributeStringRedundant,
        Path::new("attribute_string_redundant.py")
    )]
    #[test_case(Rule::M2mRelationIsLabel, Path::new("m2m_relation_is_label.py"))]
    #[test_case(
        Rule::AttributeStringRedundant,
        Path::new("attribute_string_redundant_not_odoo.py")
    )]
    #[test_case(
        Rule::AttributeStringRedundant,
        Path::new("attribute_string_redundant_other_fields.py")
    )]
    #[test_case(
        Rule::ManifestRequiredAuthor,
        Path::new("manifest_required_author/__manifest__.py")
    )]
    #[test_case(
        Rule::ManifestAuthorString,
        Path::new("manifest_author_string/__manifest__.py")
    )]
    #[test_case(Rule::LicenseAllowed, Path::new("license_allowed/__manifest__.py"))]
    #[test_case(
        Rule::ManifestMaintainersList,
        Path::new("manifest_maintainers_list/__manifest__.py")
    )]
    #[test_case(
        Rule::ManifestSummaryMultiline,
        Path::new("manifest_summary_multiline/__manifest__.py")
    )]
    #[test_case(
        Rule::DevelopmentStatusAllowed,
        Path::new("development_status_allowed/__manifest__.py")
    )]
    #[test_case(
        Rule::WebsiteManifestKeyNotValidUri,
        Path::new("website_manifest_key_not_valid_uri/__manifest__.py")
    )]
    #[test_case(Rule::InvalidEmail, Path::new("invalid_email/__manifest__.py"))]
    #[test_case(
        Rule::MissingReadme,
        Path::new("missing_readme/missing/__manifest__.py")
    )]
    #[test_case(
        Rule::MissingReadme,
        Path::new("missing_readme/present/__manifest__.py")
    )]
    #[test_case(Rule::InvalidCommit, Path::new("invalid_commit.py"))]
    #[test_case(Rule::ContextOverridden, Path::new("context_overridden.py"))]
    #[test_case(Rule::BadBuiltinGroupby, Path::new("bad_builtin_groupby.py"))]
    #[test_case(Rule::BadBuiltinGroupby, Path::new("bad_builtin_groupby_no_import.py"))]
    #[test_case(Rule::OdooExceptionWarning, Path::new("odoo_exception_warning_0.py"))]
    #[test_case(Rule::OdooExceptionWarning, Path::new("odoo_exception_warning_1.py"))]
    #[test_case(Rule::OdooExceptionWarning, Path::new("odoo_exception_warning_2.py"))]
    #[test_case(Rule::OdooExceptionWarning, Path::new("odoo_exception_warning_3.py"))]
    #[test_case(Rule::OdooExceptionWarning, Path::new("odoo_exception_warning_4.py"))]
    #[test_case(Rule::AttributeDeprecated, Path::new("attribute_deprecated.py"))]
    #[test_case(Rule::MissingReturn, Path::new("missing_return.py"))]
    #[test_case(
        Rule::OdooAddonsRelativeImport,
        Path::new("odoo_addons_relative_import/my_module/models/foo.py")
    )]
    #[test_case(
        Rule::OdooAddonsRelativeImport,
        Path::new("odoo_addons_relative_import/my_module/tests/test_foo.py")
    )]
    #[test_case(
        Rule::OdooAddonsRelativeImport,
        Path::new("odoo_addons_relative_import/my_module/migrations/16.0.1.0/pre-migrate.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/partial/tests/test_b.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/partial/tests/test_c/__init__.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/no_init/tests/test_a.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/none_imported/tests/test_a.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/none_imported/tests/test_b.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/other_module/tests/test_a.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/dynamic/tests/test_a.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/openerp/tests/test_a.py")
    )]
    #[test_case(
        Rule::TestsFolderWithoutTests,
        Path::new("uncollected_tests/none_imported/tests/__init__.py")
    )]
    #[test_case(
        Rule::TestsFolderWithoutTests,
        Path::new("uncollected_tests/empty_folder/tests/__init__.py")
    )]
    #[test_case(
        Rule::TestsFolderWithoutTests,
        Path::new("uncollected_tests/only_common/tests/__init__.py")
    )]
    #[test_case(
        Rule::TestsFolderWithoutTests,
        Path::new("uncollected_tests/other_module/tests/__init__.py")
    )]
    #[test_case(
        Rule::TestsFolderWithoutTests,
        Path::new("uncollected_tests/dynamic/tests/__init__.py")
    )]
    #[test_case(
        Rule::TestsFolderWithoutTests,
        Path::new("uncollected_tests/openerp/tests/__init__.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/installable_true/tests/test_a.py")
    )]
    #[test_case(
        Rule::TestsFolderWithoutTests,
        Path::new("uncollected_tests/installable_true/tests/__init__.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/commented_out/tests/test_f.py")
    )]
    #[test_case(
        Rule::TestFileNotImported,
        Path::new("uncollected_tests/edge/tests/test_e.py")
    )]
    #[test_case(Rule::PreferEnvTranslation, Path::new("prefer_env_translation.py"))]
    #[test_case(
        Rule::PreferEnvTranslation,
        Path::new("prefer_env_translation_lazy.py")
    )]
    #[test_case(
        Rule::PreferEnvTranslation,
        Path::new("prefer_env_translation_not_odoo.py")
    )]
    #[test_case(
        Rule::PreferEnvTranslation,
        Path::new("prefer_env_translation_controller/models/api_client.py")
    )]
    #[test_case(
        Rule::ManifestSuperfluousKey,
        Path::new("manifest_superfluous_key/__manifest__.py")
    )]
    #[test_case(Rule::HeaderComments, Path::new("header_comments.py"))]
    #[test_case(Rule::HeaderComments, Path::new("header_comments_comments_only.py"))]
    #[test_case(Rule::MethodCompute, Path::new("method_compute.py"))]
    #[test_case(Rule::MethodSearch, Path::new("method_search.py"))]
    #[test_case(Rule::MethodInverse, Path::new("method_inverse.py"))]
    #[test_case(Rule::RenamedFieldParameter, Path::new("renamed_field_parameter.py"))]
    #[test_case(Rule::TranslationField, Path::new("translation_field.py"))]
    #[test_case(
        Rule::InheritableMethodString,
        Path::new("inheritable_method_string.py")
    )]
    #[test_case(
        Rule::InheritableMethodLambda,
        Path::new("inheritable_method_lambda.py")
    )]
    #[test_case(Rule::DeprecatedNameGet, Path::new("deprecated_name_get.py"))]
    #[test_case(Rule::SuperMethodMismatch, Path::new("super_method_mismatch.py"))]
    #[test_case(
        Rule::DeprecatedOdooModelMethod,
        Path::new("deprecated_odoo_model_method.py")
    )]
    #[test_case(Rule::NoSearchAll, Path::new("no_search_all.py"))]
    #[test_case(
        Rule::NoSearchAll,
        Path::new("no_search_all_addon/tests/test_search.py")
    )]
    #[test_case(
        Rule::DeprecatedOdooMethodCall,
        Path::new("no_search_all_addon/tests/test_deprecated.py")
    )]
    #[test_case(Rule::NoRaiseUnlink, Path::new("no_raise_unlink.py"))]
    #[test_case(Rule::NoWriteInCompute, Path::new("no_write_in_compute.py"))]
    #[test_case(Rule::NewIdInDomain, Path::new("new_id_in_domain.py"))]
    #[test_case(
        Rule::TranslationContainsVariable,
        Path::new("translation_contains_variable.py")
    )]
    #[test_case(
        Rule::TranslationPositionalUsed,
        Path::new("translation_positional_used.py")
    )]
    #[test_case(Rule::TranslationInjection, Path::new("translation_injection.py"))]
    #[test_case(
        Rule::DeprecatedInselectOperator,
        Path::new("deprecated_inselect_operator.py")
    )]
    #[test_case(
        Rule::TestFolderImported,
        Path::new("test_folder_imported/__init__.py")
    )]
    #[test_case(
        Rule::ManifestExternalAssets,
        Path::new("manifest_external_assets/__manifest__.py")
    )]
    #[test_case(Rule::PylintDisableComment, Path::new("pylint_disable_comment.py"))]
    #[test_case(
        Rule::ManifestDataDuplicated,
        Path::new("manifest_data_duplicated/__manifest__.py")
    )]
    #[test_case(
        Rule::ManifestDependsUnsorted,
        Path::new("manifest_depends_unsorted/__manifest__.py")
    )]
    #[test_case(Rule::TranslationRequired, Path::new("translation_required.py"))]
    #[test_case(
        Rule::TranslationRequired,
        Path::new("translation_required/tests/test_translation.py")
    )]
    #[test_case(
        Rule::NoWizardInModels,
        Path::new("no_wizard_in_models/models/sale_import.py")
    )]
    #[test_case(
        Rule::NoWizardInModels,
        Path::new("no_wizard_in_models/wizards/sale_import.py")
    )]
    #[test_case(Rule::ExternalRequestTimeout, Path::new("external_request_timeout.py"))]
    #[test_case(Rule::SqlInjection, Path::new("sql_injection.py"))]
    #[test_case(Rule::SqlInjection, Path::new("test_staging/sql_injection.py"))]
    #[test_case(
        Rule::ResourceNotExist,
        Path::new("resource_not_exist/__manifest__.py")
    )]
    #[test_case(
        Rule::ManifestBehindMigrations,
        Path::new("manifest_behind_migrations/behind/__manifest__.py")
    )]
    #[test_case(
        Rule::ManifestBehindMigrations,
        Path::new("manifest_behind_migrations/ok/__manifest__.py")
    )]
    #[test_case(
        Rule::TranslationFormatInterpolation,
        Path::new("translation_format_interpolation.py")
    )]
    #[test_case(
        Rule::TranslationFormatTruncated,
        Path::new("translation_format_truncated.py")
    )]
    #[test_case(
        Rule::TranslationFstringInterpolation,
        Path::new("translation_fstring_interpolation.py")
    )]
    #[test_case(Rule::TranslationNotLazy, Path::new("translation_not_lazy.py"))]
    #[test_case(Rule::TranslationTooFewArgs, Path::new("translation_too_few_args.py"))]
    #[test_case(
        Rule::TranslationTooManyArgs,
        Path::new("translation_too_many_args.py")
    )]
    #[test_case(
        Rule::TranslationUnsupportedFormat,
        Path::new("translation_unsupported_format.py")
    )]
    #[test_case(
        Rule::ManifestVersionFormat,
        Path::new("manifest_version_format/__manifest__.py")
    )]
    #[test_case(Rule::PreferEnvAttribute, Path::new("prefer_env_attribute.py"))]
    #[test_case(
        Rule::DeprecatedOdooMethodCall,
        Path::new("deprecated_odoo_method_call.py")
    )]
    #[test_case(
        Rule::DeprecatedOdooToolsFunction,
        Path::new("deprecated_odoo_tools_function.py")
    )]
    #[test_case(
        Rule::DeprecatedOdooToolsFunction,
        Path::new("deprecated_odoo_tools_function_sole_use.py")
    )]
    #[test_case(
        Rule::DeprecatedOdooToolsFunction,
        Path::new("deprecated_odoo_tools_function_foreign.py")
    )]
    #[test_case(
        Rule::DeprecatedOsvExpression,
        Path::new("deprecated_osv_expression.py")
    )]
    #[test_case(
        Rule::DeprecatedOsvExpression,
        Path::new("deprecated_osv_expression_domain_imported.py")
    )]
    #[test_case(
        Rule::DeprecatedSqlConstraints,
        Path::new("deprecated_sql_constraints.py")
    )]
    #[test_case(
        Rule::DeprecatedSqlConstraints,
        Path::new("deprecated_sql_constraints_no_import.py")
    )]
    #[test_case(
        Rule::DuplicateFieldDeclaration,
        Path::new("duplicate_field_declaration.py")
    )]
    #[test_case(Rule::ScalarInDomain, Path::new("scalar_in_domain.py"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = path.to_string_lossy().to_string();
        let diagnostics = test_path(
            Path::new("odoo").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// A project that names its own models replaces the built-in list outright: `res.users`
    /// starts being reported and every model of the default list stops being, `res.partner`
    /// included.
    #[test]
    fn no_search_all_custom_models() -> Result<()> {
        let snapshot = "no_search_all_custom_models".to_string();
        let diagnostics = test_path(
            Path::new("odoo/no_search_all.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    no_search_all_models: super::settings::ConfiguredList::UserProvided(vec![
                        "res.users".to_string(),
                        "res.config.*".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::NoSearchAll)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// The signatures the rule binds against are the ones the configured version declares,
    /// so the same fixture reports a different set on 18.0 than on 20.0.
    #[test_case(18, 0, "invalid_odoo_method_call_at_odoo_18"; "odoo 18.0")]
    #[test_case(20, 0, "invalid_odoo_method_call_at_odoo_20"; "odoo 20.0")]
    fn invalid_odoo_method_call_at_version(major: u16, minor: u16, snapshot: &str) -> Result<()> {
        let diagnostics = test_path(
            Path::new("odoo/invalid_odoo_method_call.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(major, minor)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::InvalidOdooMethodCall)
            },
        )?;
        assert_diagnostics!(snapshot.to_string(), diagnostics);
        Ok(())
    }

    /// Which methods are gone depends on the version: 18.0 dropped `name_get` while
    /// `_where_calc` still worked there, and 19.0 dropped that one too.
    #[test_case(18, 0, "removed_odoo_method_call_at_odoo_18"; "odoo 18.0")]
    #[test_case(19, 0, "removed_odoo_method_call_at_odoo_19"; "odoo 19.0")]
    #[test_case(20, 0, "removed_odoo_method_call_at_odoo_20"; "odoo 20.0")]
    fn removed_odoo_method_call_at_version(major: u16, minor: u16, snapshot: &str) -> Result<()> {
        let diagnostics = test_path(
            Path::new("odoo/removed_odoo_method_call.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(major, minor)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::RemovedOdooMethodCall)
            },
        )?;
        assert_diagnostics!(snapshot.to_string(), diagnostics);
        Ok(())
    }

    /// No stub ships for 15.0, so there is nothing to bind against and the rule stays silent
    /// rather than answering from the nearest version it does know.
    #[test]
    fn invalid_odoo_method_call_without_stub() -> Result<()> {
        let snapshot = "invalid_odoo_method_call_without_stub".to_string();
        let diagnostics = test_path(
            Path::new("odoo/invalid_odoo_method_call.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(15, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::InvalidOdooMethodCall)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// The helpers only started to warn in 18.0, so a project on 17.0 is not reported.
    #[test]
    fn deprecated_odoo_tools_function_suppressed_before_odoo_18() -> Result<()> {
        let snapshot = "deprecated_odoo_tools_function_suppressed_before_odoo_18".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_odoo_tools_function.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(17, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedOdooToolsFunction)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// From 20.0 the helpers are gone, and the message says so.
    #[test]
    fn deprecated_odoo_tools_function_removed_in_odoo_20() -> Result<()> {
        let snapshot = "deprecated_odoo_tools_function_removed_in_odoo_20".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_odoo_tools_function_sole_use.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(20, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedOdooToolsFunction)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `odoo.osv.expression` is only deprecated from 19.0 on, and `odoo.fields.Domain`, the
    /// replacement the fix imports, does not exist before it.
    #[test]
    fn deprecated_osv_expression_suppressed_before_odoo_19() -> Result<()> {
        let snapshot = "deprecated_osv_expression_suppressed_before_odoo_19".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_osv_expression.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(18, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedOsvExpression)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `_sql_constraints` still works up to 18.0, so a project that says so is not reported.
    #[test]
    fn deprecated_sql_constraints_suppressed_before_odoo_19() -> Result<()> {
        let snapshot = "deprecated_sql_constraints_suppressed_before_odoo_19".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_sql_constraints.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(18, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedSqlConstraints)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// With 19.0 configured, `models.Constraint` is known to exist, so the same rewrite that
    /// is offered as an unsafe fix without the setting becomes a safe one.
    #[test]
    fn deprecated_sql_constraints_safe_at_odoo_19() -> Result<()> {
        let snapshot = "deprecated_sql_constraints_safe_at_odoo_19".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_sql_constraints.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(19, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedSqlConstraints)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn prefer_env_attribute_suppressed_before_odoo_19() -> Result<()> {
        let snapshot = "prefer_env_attribute_suppressed_before_odoo_19".to_string();
        let diagnostics = test_path(
            Path::new("odoo/prefer_env_attribute.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(18, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::PreferEnvAttribute)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `models.Index` exists from Odoo 19.0 on, so the rule needs the version to say so.
    #[test_case(Some((19, 0)), "index_created_in_init_at_odoo_19")]
    #[test_case(Some((18, 0)), "index_created_in_init_suppressed_before_odoo_19")]
    #[test_case(None, "index_created_in_init_needs_odoo_version")]
    fn index_created_in_init_by_version(version: Option<(u16, u16)>, snapshot: &str) -> Result<()> {
        let diagnostics = test_path(
            Path::new("odoo/index_created_in_init.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: version
                        .map(|(major, minor)| super::settings::OdooVersion::new(major, minor)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::IndexCreatedInInit)
            },
        )?;
        assert_diagnostics!(snapshot.to_string(), diagnostics);
        Ok(())
    }

    /// The log and the constant a falsy scalar becomes are Odoo 19.0 behaviour.
    #[test]
    fn scalar_in_domain_suppressed_before_odoo_19() -> Result<()> {
        let snapshot = "scalar_in_domain_suppressed_before_odoo_19".to_string();
        let diagnostics = test_path(
            Path::new("odoo/scalar_in_domain.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(18, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ScalarInDomain)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// The `NewId` domain warning and the condition it drops are Odoo 19.0 behaviour.
    #[test]
    fn new_id_in_domain_suppressed_before_odoo_19() -> Result<()> {
        let diagnostics = test_path(
            Path::new("odoo/new_id_in_domain.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(18, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::NewIdInDomain)
            },
        )?;
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        Ok(())
    }

    #[test]
    fn new_id_in_domain_enabled_at_odoo_19() -> Result<()> {
        let diagnostics = test_path(
            Path::new("odoo/new_id_in_domain.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(19, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::NewIdInDomain)
            },
        )?;
        assert!(!diagnostics.is_empty());
        Ok(())
    }

    #[test]
    fn prefer_env_attribute_enabled_at_odoo_19() -> Result<()> {
        let snapshot = "prefer_env_attribute_enabled_at_odoo_19".to_string();
        let diagnostics = test_path(
            Path::new("odoo/prefer_env_attribute.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(19, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::PreferEnvAttribute)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// The deprecated-method table is keyed by the version that deprecated each method, so a
    /// project on 18.0 sees the 18.0 entries and none of the 19.0 ones (`read_group`,
    /// `check_field_access_rights`, `toggle_active`).
    #[test]
    fn deprecated_odoo_method_call_at_odoo_18() -> Result<()> {
        let snapshot = "deprecated_odoo_method_call_at_odoo_18".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_odoo_method_call.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(18, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedOdooMethodCall)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// 20.0 deleted every one of these methods, so the call raises `AttributeError` instead of
    /// warning and the message says "was removed" — except `read_group`, which 20.0 brought
    /// back as the public spelling of `_read_group` and which is therefore not reported at all.
    #[test]
    fn deprecated_odoo_method_call_at_odoo_20() -> Result<()> {
        let snapshot = "deprecated_odoo_method_call_at_odoo_20".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_odoo_method_call.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(20, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedOdooMethodCall)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// 19.0 is the one release where `read_group` is deprecated but still there, so it is
    /// reported next to the 18.0 entries rather than dropped as it is on 20.0.
    #[test]
    fn deprecated_odoo_method_call_at_odoo_19() -> Result<()> {
        let snapshot = "deprecated_odoo_method_call_at_odoo_19".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_odoo_method_call.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(19, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedOdooMethodCall)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// The access hooks only became dead overrides in 18.0, so a project on 17.0 keeps
    /// overriding them and is told about `fields_view_get` alone.
    #[test]
    fn deprecated_odoo_model_method_at_odoo_17() -> Result<()> {
        let snapshot = "deprecated_odoo_model_method_at_odoo_17".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_odoo_model_method.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(17, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedOdooModelMethod)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `Controller` only got its `env` property in Odoo 19.0, so up to 18.0 a call in a
    /// controller is reported without a fix: rewriting it would raise `AttributeError`.
    #[test]
    fn prefer_env_translation_controller_before_odoo_19() -> Result<()> {
        let snapshot = "prefer_env_translation_controller_before_odoo_19".to_string();
        let diagnostics = test_path(
            Path::new("odoo/prefer_env_translation_controller/controllers/main.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(18, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::PreferEnvTranslation)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// From 19.0 on the controller call is rewritten like a model one.
    #[test]
    fn prefer_env_translation_controller_at_odoo_19() -> Result<()> {
        let snapshot = "prefer_env_translation_controller_at_odoo_19".to_string();
        let diagnostics = test_path(
            Path::new("odoo/prefer_env_translation_controller/controllers/main.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(19, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::PreferEnvTranslation)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Before Odoo 18.0 there is no `self.env._`, so the bare `_()` is correct and
    /// `prefer-env-translation` must stay quiet.
    #[test]
    fn prefer_env_translation_suppressed_before_odoo_18() -> Result<()> {
        let snapshot = "prefer_env_translation_suppressed_before_odoo_18".to_string();
        let diagnostics = test_path(
            Path::new("odoo/prefer_env_translation_controller/controllers/main.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(17, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::PreferEnvTranslation)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `translation-required` has to suggest the same translation call that
    /// `prefer-env-translation` would accept for the configured version — the bare `_()`
    /// before 18.0, `self.env._()` from 18.0 on — or the two rules would fight each other.
    #[test]
    fn translation_required_suggests_bare_underscore_before_odoo_18() -> Result<()> {
        let snapshot = "translation_required_suggests_bare_underscore_before_odoo_18".to_string();
        let diagnostics = test_path(
            Path::new("odoo/translation_required.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(17, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::TranslationRequired)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Every `translation-*` check and the fixture exercising it. pylint-odoo derives them all
    /// from pylint's `logging-*` checks in `custom_logging.py`, whose constructor sets
    /// `odoo_minversion = "14.0"` on the whole family.
    const TRANSLATION_FAMILY: &[(Rule, &str)] = &[
        (
            Rule::TranslationFormatInterpolation,
            "translation_format_interpolation.py",
        ),
        (
            Rule::TranslationFormatTruncated,
            "translation_format_truncated.py",
        ),
        (
            Rule::TranslationFstringInterpolation,
            "translation_fstring_interpolation.py",
        ),
        (Rule::TranslationNotLazy, "translation_not_lazy.py"),
        (Rule::TranslationTooFewArgs, "translation_too_few_args.py"),
        (Rule::TranslationTooManyArgs, "translation_too_many_args.py"),
        (
            Rule::TranslationUnsupportedFormat,
            "translation_unsupported_format.py",
        ),
    ];

    fn translation_family_diagnostics(rule: Rule, fixture: &str, series: u16) -> Result<usize> {
        Ok(test_path(
            Path::new("odoo").join(fixture).as_path(),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(series, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(rule)
            },
        )?
        .len())
    }

    /// Before 14.0 the translation terms were interpolated eagerly, which is what
    /// `translation-contains-variable` reports for those series instead, so none of the
    /// family may fire there.
    #[test]
    fn translation_family_suppressed_before_odoo_14() -> Result<()> {
        for (rule, fixture) in TRANSLATION_FAMILY {
            let count = translation_family_diagnostics(*rule, fixture, 13)?;
            assert_eq!(
                count,
                0,
                "`{}` reported {count} diagnostics on Odoo 13.0, but pylint-odoo scopes the \
                 translation family to 14.0 and up",
                rule.name()
            );
        }
        Ok(())
    }

    /// The counterpart of the test above: the gate must not silence the family outright.
    #[test]
    fn translation_family_enabled_at_odoo_14() -> Result<()> {
        for (rule, fixture) in TRANSLATION_FAMILY {
            let count = translation_family_diagnostics(*rule, fixture, 14)?;
            assert!(
                count > 0,
                "`{}` reported nothing on Odoo 14.0, where it applies",
                rule.name()
            );
        }
        Ok(())
    }

    /// With a configured series, a version for a different series is wrong even though its
    /// shape is right.
    #[test]
    fn manifest_version_format_checks_the_configured_series() -> Result<()> {
        let snapshot = "manifest_version_format_checks_the_configured_series".to_string();
        let diagnostics = test_path(
            Path::new("odoo/manifest_version_format/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(17, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ManifestVersionFormat)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `qweb` only became deprecated in 16.0, when the `web.assets_qweb` bundle was removed,
    /// so a module targeting an older series keeps it.
    #[test]
    fn manifest_deprecated_key_before_odoo_16() -> Result<()> {
        let snapshot = "manifest_deprecated_key_before_odoo_16".to_string();
        let diagnostics = test_path(
            Path::new("odoo/manifest_deprecated_key/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(15, 0)),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ManifestDeprecatedKey)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// A configured `manifest-deprecated-keys` replaces the built-in list outright: `qweb` is
    /// reported even below 16.0, and `description`, deprecated by default, is not.
    #[test]
    fn manifest_deprecated_key_configured() -> Result<()> {
        let snapshot = "manifest_deprecated_key_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/manifest_deprecated_key/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_version: Some(super::settings::OdooVersion::new(15, 0)),
                    manifest_deprecated_keys: super::settings::ManifestDeprecatedKeys::UserProvided(
                        vec!["qweb".to_string()],
                    ),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ManifestDeprecatedKey)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `category-allowed` stays inert until the project lists its categories.
    #[test]
    fn category_allowed_is_inert_without_configuration() -> Result<()> {
        let snapshot = "category_allowed_is_inert_without_configuration".to_string();
        let diagnostics = test_path(
            Path::new("odoo/category_allowed/__manifest__.py"),
            &LinterSettings::for_rule(Rule::CategoryAllowed),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn category_allowed() -> Result<()> {
        let snapshot = "category_allowed".to_string();
        let diagnostics = test_path(
            Path::new("odoo/category_allowed/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    category_allowed: vec!["Accounting".to_string(), "Sales".to_string()],
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::CategoryAllowed)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// A project that accepts other authors names them, and the built-in list stops applying:
    /// the module authored by the OCA alone is now the one reported.
    #[test]
    fn manifest_required_authors_configured() -> Result<()> {
        let snapshot = "manifest_required_authors_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/manifest_required_author/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    manifest_required_authors: super::settings::ConfiguredList::UserProvided(vec![
                        "Someone Else".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ManifestRequiredAuthor)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Likewise for licenses: naming `GPL` accepts it and drops everything else, so the
    /// `LGPL-3` module the built-in list allows is reported instead.
    #[test]
    fn license_allowed_configured() -> Result<()> {
        let snapshot = "license_allowed_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/license_allowed/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    license_allowed: super::settings::ConfiguredList::UserProvided(vec![
                        "GPL".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::LicenseAllowed)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Requiring a second key reports it alongside the missing `license`.
    #[test]
    fn manifest_required_keys_configured() -> Result<()> {
        let snapshot = "manifest_required_keys_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/manifest_required_key/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    manifest_required_keys: super::settings::ConfiguredList::UserProvided(vec![
                        "license".to_string(),
                        "author".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ManifestRequiredKey)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Narrowing the statuses reports one the built-in list accepts.
    #[test]
    fn development_status_allowed_configured() -> Result<()> {
        let snapshot = "development_status_allowed_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/development_status_allowed/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    development_status_allowed: super::settings::ConfiguredList::UserProvided(
                        vec!["Production/Stable".to_string()],
                    ),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DevelopmentStatusAllowed)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Dropping `length` from the list stops it being reported.
    #[test]
    fn attribute_deprecated_configured() -> Result<()> {
        let snapshot = "attribute_deprecated_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/attribute_deprecated.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    attribute_deprecated: super::settings::ConfiguredList::UserProvided(vec![
                        "_columns".to_string(),
                        "_defaults".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::AttributeDeprecated)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// A project that only cares about the ORM writes names them, and `read` goes quiet.
    #[test]
    fn method_required_super_configured() -> Result<()> {
        let snapshot = "method_required_super_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/method_required_super.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    method_required_super: super::settings::ConfiguredList::UserProvided(vec![
                        "create".to_string(),
                        "write".to_string(),
                        "unlink".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::MethodRequiredSuper)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Exempting a method of the project's own stops `missing-return` reporting it.
    #[test]
    fn no_missing_return_configured() -> Result<()> {
        let snapshot = "no_missing_return_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/missing_return.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    no_missing_return: super::settings::ConfiguredList::UserProvided(vec![
                        "__init__".to_string(),
                        "setUp".to_string(),
                        "_setup_company".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::MissingReturn)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Only `self.env.cr` counts as a cursor here, so the other spellings go quiet.
    #[test]
    fn cursor_expr_configured() -> Result<()> {
        let snapshot = "cursor_expr_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/invalid_commit.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    cursor_expr: super::settings::ConfiguredList::UserProvided(vec![
                        "self.env.cr".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::InvalidCommit)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Narrowing the exceptions leaves the ones dropped from the list untranslated in peace.
    #[test]
    fn odoo_exceptions_configured() -> Result<()> {
        let snapshot = "odoo_exceptions_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/translation_required.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_exceptions: super::settings::ConfiguredList::UserProvided(vec![
                        "UserError".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::TranslationRequired)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `installable` no longer counts as defaulting to `True`, so stating it stops being superfluous.
    #[test]
    fn manifest_keys_values_true_configured() -> Result<()> {
        let snapshot = "manifest_keys_values_true_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/manifest_superfluous_key/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    manifest_keys_values_true: super::settings::ConfiguredList::UserProvided(vec![
                        "active".to_string(),
                    ]),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ManifestSuperfluousKey)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Only `requests.get` must carry a timeout, so the other calls stop being reported.
    #[test]
    fn external_request_timeout_methods_configured() -> Result<()> {
        let snapshot = "external_request_timeout_methods_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/external_request_timeout.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    external_request_timeout_methods: super::settings::ConfiguredList::UserProvided(
                        vec!["requests.get".to_string()],
                    ),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ExternalRequestTimeout)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// The configured number of seconds is what the fix inserts as `timeout=`.
    #[test]
    fn external_request_timeout_seconds_configured() -> Result<()> {
        let snapshot = "external_request_timeout_seconds_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/external_request_timeout.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    external_request_timeout_seconds: super::settings::TimeoutSeconds(30),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ExternalRequestTimeout)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Renaming a parameter of the project's own reports it; `select` is no longer listed.
    #[test]
    fn deprecated_field_parameters_configured() -> Result<()> {
        let snapshot = "deprecated_field_parameters_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/renamed_field_parameter.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    deprecated_field_parameters: super::settings::ConfiguredList::UserProvided(
                        vec![
                            "digits_compute:digits".to_string(),
                            "oldname:string".to_string(),
                        ],
                    ),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::RenamedFieldParameter)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Naming the methods drops the built-in list, so `fields_view_get` stops being reported.
    #[test]
    fn deprecated_odoo_model_methods_configured() -> Result<()> {
        let snapshot = "deprecated_odoo_model_methods_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/deprecated_odoo_model_method.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    deprecated_odoo_model_methods: super::settings::ConfiguredList::UserProvided(
                        vec!["get_formview_id".to_string()],
                    ),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::DeprecatedOdooModelMethod)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// The configured template is named in the diagnostic, as pylint-odoo's message does.
    #[test]
    fn readme_template_url_configured() -> Result<()> {
        let snapshot = "readme_template_url_configured".to_string();
        let diagnostics = test_path(
            Path::new("odoo/missing_readme/missing/__manifest__.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    readme_template_url: Some(
                        "https://github.com/Vauxoo/templates/blob/main/README.md".to_string(),
                    ),
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::MissingReadme)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `missing-odoo-file` stays inert until the project lists its required files.
    #[test]
    fn missing_odoo_file_is_inert_without_configuration() -> Result<()> {
        let snapshot = "missing_odoo_file_is_inert_without_configuration".to_string();
        let diagnostics = test_path(
            Path::new("odoo/missing_odoo_file/missing/__manifest__.py"),
            &LinterSettings::for_rule(Rule::MissingOdooFile),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case("missing")]
    #[test_case("present")]
    fn missing_odoo_file(module: &str) -> Result<()> {
        let snapshot = format!("missing_odoo_file_{module}");
        let diagnostics = test_path(
            Path::new("odoo/missing_odoo_file")
                .join(module)
                .join("__manifest__.py")
                .as_path(),
            &LinterSettings {
                odoo: super::settings::Settings {
                    odoo_required_files: vec!["static/description/index.html".to_string()],
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::MissingOdooFile)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// A standalone `# pylint: disable` is only rewritten when the rules it names are part of
    /// the run, so this fixture is linted with those rules enabled alongside `ODC8502`.
    #[test]
    fn pylint_disable_comment_standalone() -> Result<()> {
        let snapshot = "pylint_disable_comment_standalone".to_string();
        let diagnostics = test_path(
            Path::new("odoo/pylint_disable_comment_standalone.py"),
            &LinterSettings::for_rules([
                Rule::PylintDisableComment,
                Rule::MethodRequiredSuper,
                Rule::ContextOverridden,
                Rule::InvalidCommit,
            ]),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn prohibited_method_override() -> Result<()> {
        let snapshot = "prohibited_method_override".to_string();
        let diagnostics = test_path(
            Path::new("odoo/prohibited_method_override.py"),
            &LinterSettings {
                odoo: super::settings::Settings {
                    prohibited_override_methods: vec![
                        "action_post".to_string(),
                        "unlink".to_string(),
                    ],
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::ProhibitedMethodOverride)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
    /// Every way `tests/__init__.py` can import a test module, and the files that are not
    /// test modules or do not belong to an Odoo module, leave both rules quiet.
    #[test]
    fn uncollected_tests_reports_nothing() -> Result<()> {
        let clean = [
            "partial/tests/test_a.py",
            "partial/tests/common.py",
            "partial/tests/__init__.py",
            "partial/tests/test_c/test_inner.py",
            "styles/tests/__init__.py",
            "styles/tests/test_one.py",
            "styles/tests/test_two.py",
            "styles/tests/test_three.py",
            "styles/tests/test_four.py",
            "styles/tests/test_five/__init__.py",
            "styles/tests/test_five/common.py",
            "styles/tests/test_six.py",
            "styles/tests/test_seven.py",
            "styles/tests/test_eight.py",
            "styles/tests/test_nine.py",
            "styles/tests/test_ten.py",
            "commented_out/tests/__init__.py",
            "commented_out/tests/test_a.py",
            "commented_out/tests/test_b.py",
            "commented_out/tests/test_c.py",
            "commented_out/tests/test_d.py",
            "commented_out/tests/test_e.py",
            "all_commented/tests/__init__.py",
            "all_commented/tests/test_a.py",
            "edge/tests/test_a.py",
            "edge/tests/test_b.py",
            "edge/tests/test_c.py",
            "edge/tests/test_d.py",
            "edge/tests/test_addon/__init__.py",
            "not_installable/tests/__init__.py",
            "not_installable/tests/test_a.py",
            "not_a_module/tests/__init__.py",
            "not_a_module/tests/test_a.py",
            "only_common/tests/test_nopkg/test_x.py",
        ];
        for path in clean {
            let diagnostics = test_path(
                Path::new("odoo/uncollected_tests").join(path).as_path(),
                &LinterSettings::for_rules([
                    Rule::TestFileNotImported,
                    Rule::TestsFolderWithoutTests,
                ]),
            )?;
            assert!(diagnostics.is_empty(), "{path}: {diagnostics:?}");
        }
        Ok(())
    }
}
