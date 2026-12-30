[![CI](https://github.com/rvben/zoom-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/rvben/zoom-cli/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/zoom-cli.svg)](https://crates.io/crates/zoom-cli)
[![PyPI](https://img.shields.io/pypi/v/zoom-cli.svg)](https://pypi.org/project/zoom-cli/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![codecov](https://codecov.io/gh/rvben/zoom-cli/graph/badge.svg)](https://codecov.io/gh/rvben/zoom-cli)

# zoom-cli

A command-line interface for the [Zoom API](https://developers.zoom.us/docs/api/) -- manage meetings, recordings, users, webinars, and reports from your terminal.

## Install

### Homebrew

```sh
brew install rvben/tap/zoom-cli
```

### Other installation methods

```bash
# From crates.io
cargo install zoom-cli

# From PyPI (pre-built binaries, no Rust toolchain needed)
pip install zoom-cli

# From GitHub Releases (Linux, macOS)
curl -fsSL https://github.com/rvben/zoom-cli/releases/latest/download/zoom-$(uname -m)-unknown-linux-gnu.tar.gz | tar xz
```

### Nix

With Nix’s `nix-command` and `flakes` features enabled, packages are available
for Linux x64/ARM64 and Apple Silicon macOS:

```sh
nix run github:rvben/zoom-cli -- --help
nix build github:rvben/zoom-cli
```

Both `Cargo.lock` and `flake.lock` are committed. The package runs the Rust test
suite and checks the installed command and Bash, Fish, and Zsh completions.
Intel Macs are not supported by the pinned nixpkgs; use the other installation
methods above.

For NixOS or Home Manager, add the input to your flake:

```nix
inputs.zoom-cli = {
  url = "github:rvben/zoom-cli";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Then add `inputs.zoom-cli.packages.${pkgs.stdenv.hostPlatform.system}.default`
to `environment.systemPackages` (NixOS) or `home.packages` (Home Manager).
Pass `inputs` through `specialArgs` for `nixosSystem` or `extraSpecialArgs` for
`homeManagerConfiguration`. The overlay `inputs.zoom-cli.overlays.default`
also provides `pkgs.zoom-cli` using your package set and Rust toolchain overrides.
Following your own nixpkgs uses its toolchain; it must meet the Rust version
required by `Cargo.toml` and support your platform.

For development:

```sh
nix develop
nix flake check                  # build, Rust tests, installed-command checks
nix fmt -- --check flake.nix nix/*.nix
```

`direnv allow` is optional and requires nix-direnv. The development shell
includes the package's native build dependencies and Rust development tools.
Update Nix inputs deliberately with `nix flake update`, review the lockfile,
and run the checks before committing it.

## Quick Start

```bash
# Interactive setup (creates config with your Zoom OAuth credentials)
zoom init

# Verify the active profile against Zoom
zoom auth status

# List your upcoming meetings
zoom meetings list

# Create a meeting
zoom meetings create --topic "Standup" --duration 30

# List cloud recordings from a date range
zoom recordings list --from 2026-01-01

# Get current user info
zoom users me
```

## Configuration

### Config file

`~/.config/zoom-cli/config.toml`

```toml
active_profile = "default"

[default]
account_id = "YOUR_ACCOUNT_ID"
client_id = "YOUR_CLIENT_ID"
client_secret = "YOUR_CLIENT_SECRET"

[work]
account_id = "..."
client_id = "..."
client_secret = "..."
```

Requires a [Zoom Server-to-Server OAuth app](https://marketplace.zoom.us/develop/create).

### Environment variables

| Variable | Description |
|---|---|
| `ZOOM_ACCOUNT_ID` | OAuth account ID |
| `ZOOM_CLIENT_ID` | OAuth client ID |
| `ZOOM_CLIENT_SECRET` | OAuth client secret |
| `ZOOM_PROFILE` | Active profile name (default: `default`) |

### Precedence

CLI flags > environment variables > config file

Use the same account workflow as the other enterprise CLIs:

```bash
zoom init --profile work
zoom auth login --profile work
zoom auth status [--offline] --profile work
zoom auth logout --profile work
zoom profile list
zoom profile use work
zoom profile remove work --yes
zoom config show
zoom config path
zoom doctor [--offline]
```

`auth status` and `doctor` verify credentials against Zoom by default. Their
`--offline` option validates only local configuration. `auth logout` removes
the stored client secret but preserves the rest of the profile. Environment
variables still take precedence and cannot be removed by the CLI.

## Commands

### Meetings

| Command | Description |
|---------|-------------|
| `zoom meetings list [--user <id>] [--type <t>]` | List meetings for a user |
| `zoom meetings get <id>` | Get meeting details |
| `zoom meetings create --topic <t> [--duration <m>] [--start <dt>] [--password <p>]` | Create a meeting |
| `zoom meetings update <id> [--topic <t>] [--duration <m>] [--start <dt>]` | Update a meeting |
| `zoom meetings delete <id>` | Delete a meeting |
| `zoom meetings end <id>` | End a live meeting |
| `zoom meetings participants <id>` | List past meeting participants |
| `zoom meetings invite <id>` | Get meeting invitation text |
| `zoom meetings summary <id>` | Get the AI Companion summary of a past meeting, as Markdown |

`meetings summary` needs a host on a Pro plan or higher with AI Companion meeting
summaries turned on, and an app with the `meeting:read:summary:admin` scope. A
meeting ID selects the latest occurrence, which also needs
`meeting:read:list_past_instances:admin`. For an earlier occurrence of a
recurring meeting, pass its UUID, which `zoom reports meetings --from <date> --json`
lists.

### Recordings

| Command | Description |
|---------|-------------|
| `zoom recordings list [--user <id>] [--from <date>] [--to <date>]` | List cloud recordings |
| `zoom recordings get <meeting_id>` | Get recording details |
| `zoom recordings download <meeting_id> [--out <dir>]` | Download recording files |
| `zoom recordings delete <meeting_id> [--permanent]` | Delete cloud recordings |
| `zoom recordings start <meeting_id>` | Start recording a live meeting |
| `zoom recordings stop <meeting_id>` | Stop recording |
| `zoom recordings pause <meeting_id>` | Pause recording |
| `zoom recordings resume <meeting_id>` | Resume recording |
| `zoom recordings transcript <meeting_id> [--out <dir>]` | Download transcript files |

`start`, `stop`, `pause` and `resume` control the cloud recording of a meeting
that is in progress. They need the `meeting:update:in_meeting_controls:admin`
scope. Success means that Zoom accepted the request, not that the recording has
already changed.

Downloads do not replace a different file. When a name is already in use, for
example by a second segment of a stopped and restarted recording or by another
occurrence of a recurring meeting, the recording start time is added to it.
Downloading the same recording again writes the same names.

When a meeting has no transcript or chat in a cloud recording, `recordings
transcript` downloads the transcript Zoom keeps with the meeting itself. This
needs the `cloud_recording:read:meeting_transcript:admin` scope, and
`meeting:read:list_past_instances:admin` to look up a meeting ID instead of a
UUID.

### Users

| Command | Description |
|---------|-------------|
| `zoom users list [--status <s>]` | List account users |
| `zoom users get <id_or_email>` | Get user details |
| `zoom users me` | Get current user |
| `zoom users create --email <e> [--first-name <n>] [--last-name <n>] [--type <t>]` | Create a user |
| `zoom users deactivate <id_or_email>` | Deactivate a user |
| `zoom users activate <id_or_email>` | Reactivate a user |

### Webinars

| Command | Description |
|---------|-------------|
| `zoom webinars list [--user <id>]` | List webinars |
| `zoom webinars get <id>` | Get webinar details |

### Reports

| Command | Description |
|---------|-------------|
| `zoom reports meetings --from <date> [--to <date>] [--user <id>]` | Meeting summary report |
| `zoom reports participants <meeting_id>` | Participant report for a past meeting |

### Configuration & Setup

| Command | Description |
|---------|-------------|
| `zoom init [--profile <name>]` | Set up credentials interactively |
| `zoom auth login [--profile <name>]` | Configure and verify credentials (`init` is retained as an alias) |
| `zoom auth status [--offline] [--profile <name>]` | Check authentication state |
| `zoom auth logout [--profile <name>]` | Remove the selected profile's stored client secret |
| `zoom profile list` | List profiles |
| `zoom profile use <name>` | Select the default profile |
| `zoom profile remove <name> --yes` | Remove a profile |
| `zoom config show` | Show current configuration |
| `zoom config path` | Print the configuration file path |
| `zoom config delete <profile> [--force]` | Delete a profile |
| `zoom doctor [--offline]` | Check configuration and Zoom connectivity |
| `zoom schema` | Print the machine-readable command schema |
| `zoom completions <shell>` | Generate shell completions (bash, zsh, fish, elvish, powershell) |

## Shell Completions

```bash
# zsh
zoom completions zsh > ~/.zsh/completions/_zoom

# bash
zoom completions bash > /etc/bash_completion.d/zoom

# fish
zoom completions fish > ~/.config/fish/completions/zoom.fish
```

## Agent Integration

### JSON output

JSON output is automatic when stdout is not a TTY, or forced with `--json`. Data goes to stdout, messages to stderr.

Errors go to stderr in the same format. With JSON output, the last line of stderr is
an `error` object with a `kind`, a `message`, `retryable` and sometimes a `hint`. Text
output, the default in a terminal, prints the message as plain text. The exit code is the
same either way.

```bash
zoom meetings list --json | jq '.[].topic'
```

### Schema introspection

```bash
zoom schema | jq '.commands[] | select(.name == "meetings list")'
```

The `schema` command outputs a JSON description of commands, arguments, and
result fields -- enabling agents to discover operations without parsing help
text.

### Exit codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | General error |
| `2` | Auth or config error |
| `3` | Not found |

## License

MIT

## Releasing

Vership owns versioning, changelog generation, release commits, and tags. See
[the release runbook](docs/releases.md) for the verified workflow and recovery policy.
