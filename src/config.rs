use std::collections::BTreeMap;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;
use serde::{Deserialize, Serialize};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub const DEFAULT_PROVIDER: &str = "default";
const DEFAULT_NAME: &str = "KIT KI-Toolbox";
const DEFAULT_URL: &str = "https://ki-toolbox.scc.kit.edu/api/v1/chat/completions";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provider {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_models")]
    pub models: Vec<Model>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub default_provider: String,
    pub providers: BTreeMap<String, Provider>,
}

fn model(id: &str, name: &str, description: &str) -> Model {
    Model {
        id: id.to_owned(),
        name: name.to_owned(),
        description: description.to_owned(),
    }
}

fn default_models() -> Vec<Model> {
    vec![
        model("alias.simple-local", "Local Small", "simple, local"),
        model("alias.medium-local", "Local Medium", "medium, local"),
        model("alias.complex-local", "Local Large", "complex, local"),
        model("alias.simple-gpt", "External Small (GPT)", "simple, external"),
        model("alias.medium-gpt", "External Medium (GPT)", "medium, external"),
        model("alias.complex-gpt", "External Large (GPT)", "complex, external"),
        model("alias.simple-claude", "External Small (CLAUDE)", "simple, external"),
        model("alias.medium-claude", "External Medium (CLAUDE)", "medium, external"),
        model(
            "alias.complex-claude",
            "External Large (CLAUDE)",
            "complex, external",
        ),
    ]
}

impl Default for Config {
    fn default() -> Self {
        let provider = Provider {
            name: DEFAULT_NAME.to_owned(),
            url: DEFAULT_URL.to_owned(),
            api_key: String::new(),
            models: default_models(),
        };

        Self {
            default_provider: DEFAULT_PROVIDER.to_owned(),
            providers: BTreeMap::from([(DEFAULT_PROVIDER.to_owned(), provider)]),
        }
    }
}

pub fn config_path() -> Result<PathBuf> {
    let data_dir = dirs::data_dir().ok_or("could not determine the user data directory")?;
    Ok(data_dir
        .join("zwex-toolbox")
        .join("tools")
        .join("zwlop")
        .join("config.toml"))
}

impl Config {
    pub fn load() -> Result<Option<Self>> {
        let path = config_path()?;
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(format!("could not read {}: {err}", path.display()).into()),
        };

        let config: Self = toml::from_str(&text)
            .map_err(|err| format!("invalid config {}: {err}", path.display()))?;
        config.provider()?;
        Ok(Some(config))
    }

    pub fn save(&self) -> Result<()> {
        let path = config_path()?;
        write_private(&path, &toml::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn provider(&self) -> Result<&Provider> {
        self.providers.get(&self.default_provider).ok_or_else(|| {
            format!(
                "default_provider {:?} is not defined under [providers]",
                self.default_provider
            )
            .into()
        })
    }

    fn provider_mut(&mut self) -> Result<&mut Provider> {
        let name = self.default_provider.clone();
        self.providers.get_mut(&name).ok_or_else(|| {
            format!("default_provider {name:?} is not defined under [providers]").into()
        })
    }
}

pub fn load_or_setup(rl: &mut DefaultEditor) -> Result<Config> {
    match Config::load()? {
        None => {
            println!("No configuration found.\n");
            setup(rl, None)
        }
        Some(config) if config.provider()?.api_key.trim().is_empty() => {
            println!("No API key configured.\n");
            setup(rl, Some(config))
        }
        Some(config) => Ok(config),
    }
}

pub fn setup(rl: &mut DefaultEditor, existing: Option<Config>) -> Result<Config> {
    let mut config = match existing {
        Some(config) => config,
        None => {
            let defaults = Config::default();
            let provider = defaults.provider()?;
            println!("Default configuration:");
            println!("  provider : {}", provider.name);
            println!("  endpoint : {}", provider.url);
            println!("  models   : {} KI-Toolbox aliases", provider.models.len());
            println!("  file     : {}\n", config_path()?.display());

            if !confirm(rl, "Use the default configuration?", true)? {
                return Err("setup cancelled, nothing was saved".into());
            }
            defaults
        }
    };

    let provider = config.provider_mut()?;
    println!("\nPaste your API key for {}.", provider.name);
    if provider.url == DEFAULT_URL {
        println!("You can create one in the KI-Toolbox under Settings -> Account -> API key.");
    }
    provider.api_key = prompt_api_key()?;

    config.save()?;
    println!("\nSaved to {}\n", config_path()?.display());
    Ok(config)
}

fn confirm(rl: &mut DefaultEditor, question: &str, default_yes: bool) -> Result<bool> {
    let hint = if default_yes { "[Y/n]" } else { "[y/N]" };
    loop {
        let answer = match rl.readline(&format!("{question} {hint} ")) {
            Ok(answer) => answer,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => {
                return Err("setup cancelled, nothing was saved".into());
            }
            Err(err) => return Err(err.into()),
        };

        match answer.trim().to_lowercase().as_str() {
            "" => return Ok(default_yes),
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("Please answer y or n."),
        }
    }
}

fn prompt_api_key() -> Result<String> {
    loop {
        let key = rpassword::prompt_password("API key: ")?;
        let key = key.trim();
        if !key.is_empty() {
            return Ok(key.to_owned());
        }
        println!("The API key must not be empty.");
    }
}

fn write_private(path: &Path, contents: &str) -> io::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "config path has no parent"))?;
    fs::create_dir_all(dir)?;

    let tmp = path.with_extension("toml.tmp");
    let _ = fs::remove_file(&tmp);

    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let result = (|| {
        let mut file = options.open(&tmp)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_round_trips_through_toml() {
        let mut config = Config::default();
        config.provider_mut().unwrap().api_key = "secret".to_owned();

        let text = toml::to_string_pretty(&config).unwrap();
        let parsed: Config = toml::from_str(&text).unwrap();

        let provider = parsed.provider().unwrap();
        assert_eq!(provider.api_key, "secret");
        assert_eq!(provider.url, DEFAULT_URL);
        assert_eq!(provider.models.len(), 9);
    }

    #[test]
    fn missing_models_fall_back_to_builtin_list() {
        let text = r#"
            default_provider = "default"

            [providers.default]
            name = "x"
            url = "http://localhost/v1/chat/completions"
            api_key = "k"
        "#;
        let parsed: Config = toml::from_str(text).unwrap();
        assert_eq!(parsed.provider().unwrap().models.len(), 9);
    }

    #[test]
    fn unknown_default_provider_is_an_error() {
        let mut config = Config::default();
        config.default_provider = "nope".to_owned();
        assert!(config.provider().is_err());
    }
}
