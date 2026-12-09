use dprint_core::configuration::{ConfigKeyMap, GlobalConfiguration};
use dprint_core::generate_plugin_code;
use dprint_core::plugins::{
    CheckConfigUpdatesMessage, ConfigChange, FileMatchingInfo, FormatError, FormatResult,
    PluginInfo, PluginResolveConfigurationResult, SyncFormatRequest, SyncHostFormatRequest,
    SyncPluginHandler,
};
use dprint_plugin_json::FormatMemory;
use dprint_plugin_json::configuration::{Configuration, resolve_config};

/// The version of dprint-plugin-json that formats `.jsonc` files, for its configuration schema.
const JSON_PLUGIN_VERSION: &str = "0.28.3";

/// Formats `.json` files like json_formatter, and `.jsonc` files with dprint-plugin-json.
#[derive(Default)]
struct BnJsonPluginHandler {
    memory: FormatMemory,
}

impl SyncPluginHandler<Configuration> for BnJsonPluginHandler {
    /// Takes the options of dprint-plugin-json. Only `.jsonc` files use them.
    fn resolve_config(
        &mut self,
        config: ConfigKeyMap,
        global_config: &GlobalConfiguration,
    ) -> PluginResolveConfigurationResult<Configuration> {
        let config = resolve_config(config, global_config);
        PluginResolveConfigurationResult {
            config: config.config,
            diagnostics: config.diagnostics,
            file_matching: FileMatchingInfo {
                file_extensions: vec!["json".to_string(), "jsonc".to_string()],
                file_names: vec![],
                additive: false,
            },
        }
    }

    fn plugin_info(&mut self) -> PluginInfo {
        PluginInfo {
            name: env!("CARGO_PKG_NAME").to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            config_key: "bnJson".to_string(),
            help_url: "https://github.com/cataclysmbn/dprint-plugin-bn-json".to_string(),
            config_schema_url: format!(
                "https://plugins.dprint.dev/dprint/dprint-plugin-json/{JSON_PLUGIN_VERSION}/schema.json"
            ),
            update_url: None,
            supports_range_formatting: false,
            skip_stable_format: false,
        }
    }

    fn license_text(&mut self) -> String {
        format!(
            "{}\n\ndprint-plugin-json, which formats .jsonc files:\n\n{}",
            include_str!("../LICENSE"),
            include_str!("../licenses/dprint-plugin-json.txt")
        )
    }

    fn check_config_updates(
        &self,
        _: CheckConfigUpdatesMessage,
    ) -> Result<Vec<ConfigChange>, FormatError> {
        Ok(Vec::new())
    }

    fn format(
        &mut self,
        request: SyncFormatRequest<Configuration>,
        _: impl FnMut(SyncHostFormatRequest) -> FormatResult,
    ) -> FormatResult {
        crate::format_file(crate::File {
            path: request.file_path,
            bytes: &request.file_bytes,
            jsonc_config: request.config,
            jsonc_memory: &self.memory,
        })
        .map_err(FormatError::new)
    }
}

generate_plugin_code!(BnJsonPluginHandler, BnJsonPluginHandler::default());
