use std::{
    env,
    error::Error,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    process::{Command, Stdio}
};

const URL: &str = "https://buddah.clavitus.ch/quotes/random";

const START_MARKER: &str = "# >>> get_buddah >>>";
const END_MARKER: &str = "# <<< get_buddah <<<";

const BUDDAH: &str = r#"
                   _
                  (")
                 (-"-)
                (_`/._)

"#;


fn check_connection() -> bool {
    Command::new("ping")
        .args(["-c", "1", "-W", "1", "1.1.1.1"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())        
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

async fn get_content() -> Result<String, reqwest::Error> {
    let response = reqwest::get(URL).await?;
    let body = response.text().await?;
    Ok(body)
}

fn get_shell_config() -> Result<PathBuf, Box<dyn Error>> {
    let home = env::var("HOME")?;
    let shell = env::var("SHELL")?;

    let shell_name = Path::new(&shell)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");

    let config = match shell_name {
        "bash" => ".bashrc",
        "zsh" => ".zshrc",
        "fish" => ".config/fish/config.fish",
        _ => return Err(format!("Unsupported shell: {shell_name}").into()),
    };

    Ok(Path::new(&home).join(config))
}

fn ask_yes_no(question: &str) -> io::Result<bool> {
    print!("{question} [y/N]: ");
    io::stdout().flush()?;

    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;

    Ok(matches!(
        answer.trim().to_lowercase().as_str(),
        "y" | "yes"
    ))
}

fn install(config_path: &Path) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(config_path)?;

    writeln!(
        file,
        "\n{}\nget_buddah\n{}",
        START_MARKER,
        END_MARKER
    )?;

    println!("get_buddah successfully installed!");

    Ok(())
}

fn uninstall(config_path: &Path) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config_path)?;
    let lines: Vec<&str> = contents.lines().collect();

    let start = lines
        .iter()
        .position(|line| line.trim() == START_MARKER)
        .ok_or("Installation start marker not found")?;

    let end = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, line)| line.trim() == END_MARKER)
        .map(|(index, _)| index)
        .ok_or("Installation end marker not found")?;

    let mut result = String::new();

    for (index, line) in lines.iter().enumerate() {
        if index < start || index > end {
            result.push_str(line);
            result.push('\n');
        }
    }

    fs::write(config_path, result)?;

    println!("get_buddah successfully removed!");

    Ok(())
}

fn setup() -> Result<bool, Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.len() > 1 || (args.len() == 1 && args[0] != "-u") {
        return Err("Usage: get_buddah [-u]".into());
    }

    let uninstall_mode = args.len() == 1 && args[0] == "-u";

    let config_path = get_shell_config()?;

    let contents = match fs::read_to_string(&config_path) {
        Ok(contents) => contents,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.into()),
    };

    let has_start = contents.contains(START_MARKER);
    let has_end = contents.contains(END_MARKER);

    if has_start != has_end {
        return Err(
            "Incomplete get_buddah installation markers in shell config".into()
        );
    }

    let installed = has_start && has_end;

    if uninstall_mode {
        if !installed {
            println!("get_buddah is not installed.");
            return Ok(false);
        }

        if ask_yes_no(&format!(
            "Should get_buddah be removed from {}?",
            config_path.display()
        ))? {
            uninstall(&config_path)?;
        }

        return Ok(false);
    }

    if !installed {
        if ask_yes_no(&format!(
            "Should get_buddah be installed in {}?",
            config_path.display()
        ))? {
            install(&config_path)?;
        }
    }

    Ok(true)
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    if !setup()? {
        return Ok(());
    }
    
    if !check_connection() {
    return Ok(());
    }
    match get_content().await {
        Ok(body) => 
        {let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let quote = json["quote"]["quoteText"].as_str().unwrap(); 
        let author = json["quote"]["quoteAuthor"].as_str().unwrap();
        println!("\x1b[33m{BUDDAH}\x1b[0m\n \x1b[32m{quote}\x1b[0m \n From:\x1b[36m{author}\x1b[0m")},
        Err(e) => eprintln!("Error: {}", e),
    }

    Ok(())
}

