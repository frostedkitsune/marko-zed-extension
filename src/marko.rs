use std::collections::HashSet;
use zed_extension_api::{self as zed, serde_json, Result};

struct MarkoExtension {
    installed: HashSet<String>,
}

const PACKAGE_NAME: &str = "@marko/language-server";
// const TS_PLUGIN_PACKAGE_NAME: &str = "typescript-svelte-plugin";

// DON'T USE UNTIL FIXED: https://github.com/zed-industries/zed/issues/20559
// fn get_package_path(package_name: &str) -> Result<PathBuf> {
//     let path = env::current_dir()
//         .map_err(|e| e.to_string())?
//         .join("node_modules")
//         .join(package_name);
//     Ok(path)
// }

impl MarkoExtension {
    fn install_package_if_needed(
        &mut self,
        id: &zed::LanguageServerId,
        package_name: &str,
    ) -> Result<()> {
        let installed_version = zed::npm_package_installed_version(package_name)?;

        // If package is already installed in this session, then we won't reinstall it
        if installed_version.is_some() && self.installed.contains(package_name) {
            return Ok(());
        }

        zed::set_language_server_installation_status(
            id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let latest_version = zed::npm_package_latest_version(package_name)?;

        if installed_version.as_ref() != Some(&latest_version) {
            println!("Installing {package_name}@{latest_version}...");

            zed::set_language_server_installation_status(
                id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            if let Err(error) = zed::npm_install_package(package_name, &latest_version) {
                // If installation failed, but we don't want to error but rather reuse existing version
                if installed_version.is_none() {
                    Err(error)?;
                }
            }
        } else {
            println!("Found {package_name}@{latest_version} installed");
        }

        self.installed.insert(package_name.into());
        Ok(())
    }
}

impl zed::Extension for MarkoExtension {
    fn new() -> Self {
        Self {
            installed: HashSet::new(),
        }
    }

    fn language_server_command(
        &mut self,
        id: &zed::LanguageServerId,
        _: &zed::Worktree,
    ) -> Result<zed::Command> {
        self.install_package_if_needed(id, PACKAGE_NAME)?;
        // self.install_package_if_needed(id, TS_PLUGIN_PACKAGE_NAME)?;
        // DON'T USE UNTIL FIXED: https://github.com/zed-industries/zed/issues/20559
        // let path = get_package_path(PACKAGE_NAME)?
        //     .join("bin.js")
        //     .to_string_lossy()
        //     .to_string();

        let path = r#"C:\\Users\\User\\AppData\\Local\\Zed\\extensions\\work\"#.to_string()
            + r#"\marko-js-zed\\node_modules\\@marko\\language-server\\bin.js"#;

        Ok(zed::Command {
            command: zed::node_binary_path()?,
            args: vec![path, "--stdio".to_string()],
            env: Default::default(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _: &zed::LanguageServerId,
        _: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let config = serde_json::json!({
            "textDocumentSync": 2, // import_node.TextDocumentSyncKind.Incremental
            "documentFormattingProvider": true,
            "definitionProvider": true,
            "hoverProvider": true,
            "renameProvider": true,
            "codeActionProvider": true,
            "referencesProvider": true,
            "documentLinkProvider": { "resolveProvider": false },
            "colorProvider": true,
            "documentHighlightProvider": true,
            "documentSymbolProvider": true,
            "completionProvider": {
              "resolveProvider": true,
              "triggerCharacters": [
                ".",
                ":",
                "<",
                ">",
                "@",
                "/",
                '"',
                "'",
                "`",
                " ",
                "=",
                "*",
                "#",
                "$",
                "+",
                "^",
                "(",
                "[",
                "-"
              ]
            }
        });

        Ok(Some(serde_json::json!({
            "provideFormatter": true,
            "dontFilterIncompleteCompletions": true,
            "configuration": {
                "typescript": config,
                "javascript": config
            }
        })))
    }
}

zed::register_extension!(MarkoExtension);
