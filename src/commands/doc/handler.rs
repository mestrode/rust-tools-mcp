//! Cargo doc command handler
//!
//! This module provides the handler function for the cargo doc command.

use crate::commands::utils::{create_bool_property, create_string_property};
use crate::error::CommandResult;
use serde::{Deserialize, Serialize};
use std::process::Command;

/// Parameters for the cargo doc tool
#[derive(Debug, Deserialize, Clone)]
pub struct DocParams {
    /// Specific package to document
    pub package: Option<String>,
    /// Document entire workspace
    #[serde(default)]
    pub workspace: bool,
    /// Document all targets (including tests, examples, etc.)
    #[serde(default)]
    pub all_targets: bool,
    /// Build with all features enabled
    #[serde(default)]
    pub all_features: bool,
    /// Build without default features
    #[serde(default)]
    pub no_default_features: bool,
    /// List of features to enable
    pub features: Option<Vec<String>>,
    /// Open the documentation in a browser after building
    #[serde(default)]
    pub open: bool,
    /// Document only the specified target
    pub target: Option<String>,
    /// Build documentation for all dependencies
    #[serde(default)]
    pub no_deps: bool,
    /// Create documentation with private items included
    #[serde(default)]
    pub document_private_items: bool,
}

/// Result of the cargo doc tool
#[derive(Debug, Serialize, Clone)]
pub struct DocResult {
    /// Whether the command executed successfully
    pub success: bool,
    /// Path to the generated documentation (usually target/doc)
    pub doc_path: Option<String>,
    /// Whether documentation was opened in browser
    pub opened: bool,
    /// Any warnings generated during documentation build
    pub warnings: Vec<String>,
    /// Any errors generated during documentation build
    pub errors: Vec<String>,
    /// Error message if the command failed
    pub error: Option<String>,
}

/// Handler for cargo doc command
pub async fn handle_doc(params: DocParams) -> CommandResult<DocResult> {
    let mut cmd = Command::new("cargo");
    cmd.arg("doc");

    if params.workspace {
        cmd.arg("--workspace");
    }

    if let Some(pkg) = params.package {
        cmd.args(["--package", &pkg]);
    }

    if params.all_targets {
        cmd.arg("--all-targets");
    }

    if params.all_features {
        cmd.arg("--all-features");
    }

    if params.no_default_features {
        cmd.arg("--no-default-features");
    }

    if let Some(features) = params.features
        && !features.is_empty()
    {
        cmd.arg("--features");
        cmd.arg(features.join(","));
    }

    if params.open {
        cmd.arg("--open");
    }

    if let Some(target) = params.target {
        cmd.args(["--target", &target]);
    }

    if params.no_deps {
        cmd.arg("--no-deps");
    }

    if params.document_private_items {
        cmd.arg("--document-private-items");
    }

    let output = cmd.output().map_err(|e| {
        crate::error::CommandError::ExecutionFailed(format!(
            "Failed to execute cargo doc: {}",
            e
        ))
    })?;

    let _stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Parse warnings and errors from stderr
    let (warnings, errors) = parse_doc_output(&stderr);
    let warning_count = warnings.len();
    let error_count = errors.len();

    // Determine doc path - cargo doc outputs to target/doc by default
    let doc_path = if output.status.success() {
        Some("target/doc".to_string())
    } else {
        None
    };

    // Check if browser was opened (when --open is used and command succeeds)
    let opened = params.open && output.status.success();

    if !output.status.success() {
        return Ok(DocResult {
            success: false,
            doc_path,
            opened: false,
            warnings,
            errors,
            error: Some(format!(
                "cargo doc failed with {} errors and {} warnings",
                error_count,
                warning_count
            )),
        });
    }

    Ok(DocResult {
        success: true,
        doc_path,
        opened,
        warnings,
        errors,
        error: None,
    })
}

/// Parse cargo doc output to extract warnings and errors
fn parse_doc_output(output: &str) -> (Vec<String>, Vec<String>) {
    let mut warnings = Vec::new();
    let mut errors = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with("warning:") || trimmed.contains("warning[") {
            warnings.push(trimmed.to_string());
        } else if trimmed.starts_with("error:") || trimmed.contains("error[") {
            errors.push(trimmed.to_string());
        }
    }

    (warnings, errors)
}

/// Create JSON schema for cargo doc tool
pub fn create_schema() -> serde_json::Map<String, serde_json::Value> {
    let mut properties = serde_json::Map::new();

    properties.insert(
        "package".to_string(),
        serde_json::Value::Object(create_string_property("Specific package to document")),
    );

    properties.insert(
        "workspace".to_string(),
        serde_json::Value::Object(create_bool_property("Document entire workspace")),
    );

    properties.insert(
        "all_targets".to_string(),
        serde_json::Value::Object(create_bool_property(
            "Document all targets (including tests, examples, etc.)",
        )),
    );

    properties.insert(
        "all_features".to_string(),
        serde_json::Value::Object(create_bool_property("Build with all features enabled")),
    );

    properties.insert(
        "no_default_features".to_string(),
        serde_json::Value::Object(create_bool_property("Build without default features")),
    );

    properties.insert(
        "features".to_string(),
        serde_json::Value::Object(crate::commands::utils::create_array_property(
            "string",
            "List of features to enable",
        )),
    );

    properties.insert(
        "open".to_string(),
        serde_json::Value::Object(create_bool_property(
            "Open the documentation in a browser after building",
        )),
    );

    properties.insert(
        "target".to_string(),
        serde_json::Value::Object(create_string_property("Document only the specified target")),
    );

    properties.insert(
        "no_deps".to_string(),
        serde_json::Value::Object(create_bool_property(
            "Document only this package, not dependencies",
        )),
    );

    properties.insert(
        "document_private_items".to_string(),
        serde_json::Value::Object(create_bool_property(
            "Include private items in the documentation",
        )),
    );

    let mut schema = serde_json::Map::new();
    schema.insert(
        "type".to_string(),
        serde_json::Value::String("object".to_string()),
    );
    schema.insert(
        "properties".to_string(),
        serde_json::Value::Object(properties),
    );
    schema.insert(
        "description".to_string(),
        serde_json::Value::String(
            "Run cargo doc to generate Rust documentation. Builds HTML documentation from rustdoc comments in your code.".to_string(),
        ),
    );

    schema
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_doc_params_deserialization() {
        let json = json!({
            "package": "my-package",
            "workspace": true,
            "all_targets": true,
            "all_features": false,
            "no_default_features": true,
            "features": ["feat1", "feat2"],
            "open": true,
            "target": "lib",
            "no_deps": true,
            "document_private_items": true
        });

        let params: DocParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.package, Some("my-package".to_string()));
        assert!(params.workspace);
        assert!(params.all_targets);
        assert!(!params.all_features);
        assert!(params.no_default_features);
        assert_eq!(
            params.features,
            Some(vec!["feat1".to_string(), "feat2".to_string()])
        );
        assert!(params.open);
        assert_eq!(params.target, Some("lib".to_string()));
        assert!(params.no_deps);
        assert!(params.document_private_items);
    }

    #[test]
    fn test_doc_params_default() {
        let json = json!({});

        let params: DocParams = serde_json::from_value(json).unwrap();
        assert!(params.package.is_none());
        assert!(!params.workspace);
        assert!(!params.all_targets);
        assert!(!params.all_features);
        assert!(!params.no_default_features);
        assert!(params.features.is_none());
        assert!(!params.open);
        assert!(params.target.is_none());
        assert!(!params.no_deps);
        assert!(!params.document_private_items);
    }

    #[test]
    fn test_doc_result_serialization() {
        let result = DocResult {
            success: true,
            doc_path: Some("target/doc".to_string()),
            opened: true,
            warnings: vec!["warning: unused variable".to_string()],
            errors: vec![],
            error: None,
        };

        let json = serde_json::to_value(&result).unwrap();
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["doc_path"], "target/doc");
        assert!(json["opened"].as_bool().unwrap());
        assert_eq!(json["warnings"].as_array().unwrap().len(), 1);
        assert!(json["errors"].as_array().unwrap().is_empty());
        assert!(json["error"].is_null());
    }

    #[test]
    fn test_doc_result_error_serialization() {
        let result = DocResult {
            success: false,
            doc_path: None,
            opened: false,
            warnings: vec![],
            errors: vec!["error: failed to build".to_string()],
            error: Some("cargo doc failed with 1 errors and 0 warnings".to_string()),
        };

        let json = serde_json::to_value(&result).unwrap();
        assert!(!json["success"].as_bool().unwrap());
        assert!(json["doc_path"].is_null());
        assert!(!json["opened"].as_bool().unwrap());
        assert_eq!(json["errors"].as_array().unwrap().len(), 1);
        assert_eq!(
            json["error"],
            "cargo doc failed with 1 errors and 0 warnings"
        );
    }

    #[test]
    fn test_create_schema() {
        let schema = create_schema();

        assert!(schema.contains_key("type"));
        assert!(schema.contains_key("properties"));
        assert!(schema.contains_key("description"));

        let properties = schema["properties"].as_object().unwrap();
        assert!(properties.contains_key("package"));
        assert!(properties.contains_key("workspace"));
        assert!(properties.contains_key("all_targets"));
        assert!(properties.contains_key("all_features"));
        assert!(properties.contains_key("no_default_features"));
        assert!(properties.contains_key("features"));
        assert!(properties.contains_key("open"));
        assert!(properties.contains_key("target"));
        assert!(properties.contains_key("no_deps"));
        assert!(properties.contains_key("document_private_items"));
    }

    #[test]
    fn test_schema_description() {
        let schema = create_schema();
        let description = schema["description"].as_str().unwrap();

        assert!(!description.is_empty());
        assert!(description.contains("cargo doc"));
        assert!(description.contains("documentation"));
    }

    #[test]
    fn test_parse_doc_output() {
        let output = "warning: unused variable\nerror: expected identifier\nwarning: unused import";
        let (warnings, errors) = parse_doc_output(output);

        assert_eq!(warnings.len(), 2);
        assert_eq!(errors.len(), 1);
        assert!(warnings[0].contains("unused variable"));
        assert!(errors[0].contains("expected identifier"));
    }

    #[test]
    fn test_parse_doc_output_empty() {
        let output = "";
        let (warnings, errors) = parse_doc_output(output);

        assert!(warnings.is_empty());
        assert!(errors.is_empty());
    }

    #[test]
    fn test_parse_doc_output_no_issues() {
        let output = "Compiling my-package v0.1.0\nFinished dev [unoptimized + debuginfo] target(s)";
        let (warnings, errors) = parse_doc_output(output);

        assert!(warnings.is_empty());
        assert!(errors.is_empty());
    }
}
