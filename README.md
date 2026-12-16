# get_buddha

A minimal command-line application written in Rust that fetches and displays random quotes.

## Features

- Fetches random quotes from the Clavitus Buddha API.
- Displays quotes with colored terminal output.
- Shows custom ASCII art.
- Checks internet connectivity before making an API request.
- Supports automatic shell startup integration.
- Supports removing the shell integration.

## Requirements

- Linux
- Rust and Cargo (for building from source)
- `ping` (for connectivity checks)
- Bash, Zsh or Fish
- Internet connection

## Installation

Clone the repository:

```bash
git clone https://github.com/Clavitus-Src/get_buddha.git
cd get_buddha
```

Build the application:

```bash
cargo build --release
```

The compiled binary will be available at:

```text
target/release/get_buddha
```

Make sure the binary is available in your `$PATH` before enabling automatic shell integration.

## Usage

Run the application:

```bash
get_buddha
```

On first launch, the application asks whether it should add itself to your shell configuration.

If accepted, `get_buddha` is automatically executed whenever a new interactive shell session starts.

### Remove shell integration

To remove the automatic startup entry:

```bash
get_buddha -u
```

The application asks for confirmation before removing its configuration block.

## Supported shells

| Shell | Configuration file |
|---|---|
| Bash | `~/.bashrc` |
| Zsh | `~/.zshrc` |
| Fish | `~/.config/fish/config.fish` |

## Connectivity check

Before fetching a quote, the application performs a single ICMP ping to `1.1.1.1`.

If the ping fails, the application skips the API request.

Note that networks blocking ICMP traffic may cause the connectivity check to fail even when HTTP connectivity is available.

## License

Licensed under the GNU General Public License v3.0 only.
See [LICENSE](LICENSE) for licensing information.

