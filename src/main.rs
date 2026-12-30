use std::ffi::OsString;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, Subcommand};

use zoom_cli::config::Config;
use zoom_cli::output::{OutputConfig, OutputFormat, exit_codes};
use zoom_cli::{api, commands};

#[derive(Parser)]
#[command(
    name = "zoom",
    version,
    about = "CLI for the Zoom API. Run 'zoom schema' for machine-readable command reference.",
    arg_required_else_help = true
)]
struct Cli {
    /// Config profile to use [env: ZOOM_PROFILE]
    #[arg(long, env = "ZOOM_PROFILE", global = true)]
    profile: Option<String>,

    /// Output format: auto (default), text, json [env: ZOOM_OUTPUT]
    #[arg(long = "output", short = 'o', global = true, default_value = "auto", env = "ZOOM_OUTPUT", value_parser = ["auto", "text", "json"])]
    output: String,

    /// Output as JSON (alias for --output=json)
    #[arg(long, global = true, hide = true)]
    json: bool,

    /// Suppress non-data output (counts, confirmations)
    #[arg(long, global = true)]
    quiet: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Manage meetings
    #[command(subcommand, arg_required_else_help = true)]
    Meetings(MeetingsCommand),

    /// Manage recordings
    #[command(subcommand, arg_required_else_help = true)]
    Recordings(RecordingsCommand),

    /// Manage users
    #[command(subcommand, arg_required_else_help = true)]
    Users(UsersCommand),

    /// Meeting and usage reports
    #[command(subcommand, arg_required_else_help = true)]
    Reports(ReportsCommand),

    /// Manage webinars
    #[command(subcommand, arg_required_else_help = true)]
    Webinars(WebinarsCommand),

    /// Manage configuration
    #[command(subcommand, arg_required_else_help = true)]
    Config(ConfigCommand),

    /// Manage authentication
    #[command(subcommand, arg_required_else_help = true)]
    Auth(AuthCommand),

    /// Manage configuration profiles
    #[command(subcommand, arg_required_else_help = true)]
    Profile(ProfileCommand),

    /// Check configuration and Zoom connectivity
    Doctor {
        /// Check local configuration without contacting Zoom
        #[arg(long)]
        offline: bool,
    },

    /// Set up credentials interactively (or print JSON schema for agents)
    Init,

    /// Print machine-readable clispec v0.3 schema
    Schema,

    /// Generate shell completions
    Completions {
        /// Shell to generate completions for
        shell: clap_complete::Shell,
    },
}

#[derive(Subcommand)]
enum ConfigCommand {
    /// Show current configuration: profiles, active profile, and env overrides
    Show,
    /// Print the configuration file path
    Path,
    /// Delete a profile from the config file
    Delete {
        /// Profile name to delete
        profile: String,
        /// Skip confirmation prompt
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
enum AuthCommand {
    /// Configure credentials interactively and verify them
    Login,
    /// Show whether credentials are configured and valid
    Status {
        /// Check local configuration without contacting Zoom
        #[arg(long)]
        offline: bool,
    },
    /// Remove the stored client secret for the selected profile
    Logout,
}

#[derive(Subcommand)]
enum ProfileCommand {
    /// List configured profiles
    List,
    /// Select the default profile
    Use {
        /// Profile name to select
        name: String,
    },
    /// Remove a profile
    Remove {
        /// Profile name to remove
        name: String,
        /// Confirm profile removal
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum MeetingsCommand {
    /// List meetings for a user
    List {
        #[arg(long, default_value = "me")]
        user: String,
        #[arg(long)]
        r#type: Option<String>,
        /// Maximum number of results to return
        #[arg(long)]
        limit: Option<u32>,
        /// Number of results to skip
        #[arg(long)]
        offset: Option<u32>,
        /// Comma-separated fields to include in output
        #[arg(long, value_delimiter = ',')]
        fields: Option<Vec<String>>,
    },
    /// Get a meeting by ID
    Get { id: u64 },
    /// Create a meeting
    Create {
        #[arg(long)]
        topic: String,
        #[arg(long)]
        duration: Option<u32>,
        #[arg(long)]
        start: Option<String>,
        #[arg(long)]
        password: Option<String>,
    },
    /// Update a meeting
    Update {
        id: u64,
        #[arg(long)]
        topic: Option<String>,
        #[arg(long)]
        duration: Option<u32>,
        #[arg(long)]
        start: Option<String>,
    },
    /// Delete a meeting
    Delete {
        id: u64,
        /// Skip confirmation prompt
        #[arg(long)]
        yes: bool,
    },
    /// End a live meeting
    End { id: u64 },
    /// List participants from a past meeting
    Participants {
        /// Meeting ID or UUID
        meeting_id: String,
    },
    /// Get meeting invitation text
    Invite { id: u64 },
    /// Get the AI Companion summary of a past meeting, as Markdown
    Summary {
        /// Meeting ID (latest occurrence) or UUID
        meeting_id: String,
    },
}

#[derive(Subcommand)]
enum RecordingsCommand {
    /// List cloud recordings for a user
    List {
        #[arg(long, default_value = "me")]
        user: String,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        offset: Option<u32>,
        #[arg(long, value_delimiter = ',')]
        fields: Option<Vec<String>>,
    },
    /// Get recording details for a meeting
    Get {
        /// Meeting ID or UUID
        meeting_id: String,
    },
    /// Download recording files for a meeting
    Download {
        /// Meeting ID or UUID
        meeting_id: String,
        #[arg(long, default_value = ".")]
        out: String,
    },
    /// Delete all cloud recordings for a meeting
    Delete {
        /// Meeting ID or UUID
        meeting_id: String,
        /// Permanently delete instead of moving to trash (irreversible)
        #[arg(long)]
        permanent: bool,
        /// Skip confirmation prompt
        #[arg(long)]
        yes: bool,
    },
    /// Start cloud recording for a live meeting
    Start {
        /// Numeric meeting ID of the live meeting
        meeting_id: u64,
    },
    /// Stop cloud recording for a live meeting
    Stop {
        /// Numeric meeting ID of the live meeting
        meeting_id: u64,
    },
    /// Pause cloud recording for a live meeting
    Pause {
        /// Numeric meeting ID of the live meeting
        meeting_id: u64,
    },
    /// Resume cloud recording for a live meeting
    Resume {
        /// Numeric meeting ID of the live meeting
        meeting_id: u64,
    },
    /// Download transcript files (VTT/chat) for a meeting, recorded or not
    Transcript {
        /// Meeting ID or UUID
        meeting_id: String,
        #[arg(long, default_value = ".")]
        out: String,
    },
}

#[derive(Subcommand)]
enum UsersCommand {
    /// List users in the account
    List {
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        offset: Option<u32>,
        #[arg(long, value_delimiter = ',')]
        fields: Option<Vec<String>>,
    },
    /// Get a user by ID or email
    Get { id_or_email: String },
    /// Get the current user
    Me,
    /// Create a new user
    Create {
        #[arg(long)]
        email: String,
        #[arg(long)]
        first_name: Option<String>,
        #[arg(long)]
        last_name: Option<String>,
        /// User type: 1=Basic, 2=Licensed, 3=On-prem
        #[arg(long, default_value = "1")]
        r#type: u8,
    },
    /// Deactivate a user
    Deactivate { id_or_email: String },
    /// Activate (reactivate) a user
    Activate { id_or_email: String },
}

#[derive(Subcommand)]
enum WebinarsCommand {
    /// List webinars for a user
    List {
        #[arg(long, default_value = "me")]
        user: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        offset: Option<u32>,
        #[arg(long, value_delimiter = ',')]
        fields: Option<Vec<String>>,
    },
    /// Get a webinar by ID
    Get { id: u64 },
}

#[derive(Subcommand)]
enum ReportsCommand {
    /// Meeting summary report for a user
    Meetings {
        #[arg(long, default_value = "me")]
        user: String,
        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: String,
        /// End date (YYYY-MM-DD, default: today)
        #[arg(long)]
        to: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        offset: Option<u32>,
        #[arg(long, value_delimiter = ',')]
        fields: Option<Vec<String>>,
    },
    /// Participant report for a past meeting
    Participants {
        /// Meeting ID or UUID
        meeting_id: String,
    },
}

#[tokio::main]
async fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let cli = match Cli::try_parse_from(&args) {
        Ok(c) => c,
        Err(e) => exit_with_parse_error(e, &args),
    };

    let format = OutputFormat::from_flags(&cli.output, cli.json);
    let out = OutputConfig::new(format, cli.quiet);

    // These commands do not require credentials.
    match &cli.command {
        Command::Config(ConfigCommand::Show) => {
            commands::config::show(cli.profile.as_deref(), &out);
            return;
        }
        Command::Config(ConfigCommand::Path) => {
            commands::config::path(&out);
            return;
        }
        Command::Config(ConfigCommand::Delete { profile, force }) => {
            if let Err(e) = commands::config::delete(profile, *force, &out) {
                exit_with_error(&e, &out);
            }
            return;
        }
        Command::Auth(AuthCommand::Login) | Command::Init => {
            if let Err(e) = commands::auth::login(cli.profile.clone()).await {
                exit_with_error(&e, &out);
            }
            return;
        }
        Command::Auth(AuthCommand::Status { offline }) => {
            if let Err(e) = commands::auth::status(cli.profile.clone(), *offline, &out).await {
                exit_with_error(&e, &out);
            }
            return;
        }
        Command::Auth(AuthCommand::Logout) => {
            if let Err(e) = commands::auth::logout(cli.profile.as_deref(), &out) {
                exit_with_error(&e, &out);
            }
            return;
        }
        Command::Profile(ProfileCommand::List) => {
            commands::config::list_profiles(cli.profile.as_deref(), &out);
            return;
        }
        Command::Profile(ProfileCommand::Use { name }) => {
            if let Err(e) = commands::config::use_profile(name, &out) {
                exit_with_error(&e, &out);
            }
            return;
        }
        Command::Profile(ProfileCommand::Remove { name, yes }) => {
            if let Err(e) = commands::config::remove_profile(name, *yes, &out) {
                exit_with_error(&e, &out);
            }
            return;
        }
        Command::Doctor { offline } => {
            if let Err(e) = commands::doctor::run(cli.profile.clone(), *offline, &out).await {
                exit_with_error(&e, &out);
            }
            return;
        }
        Command::Schema => {
            commands::schema();
            return;
        }
        Command::Completions { shell } => {
            clap_complete::generate(*shell, &mut Cli::command(), "zoom", &mut std::io::stdout());
            return;
        }
        _ => {}
    }

    let cfg = match Config::load(cli.profile) {
        Ok(c) => c,
        Err(e) => {
            out.print_error(&e);
            std::process::exit(exit_codes::CONFIG_ERROR);
        }
    };

    let mut client = api::ZoomClient::new(cfg.account_id, cfg.client_id, cfg.client_secret);

    let result = match cli.command {
        Command::Meetings(cmd) => match cmd {
            MeetingsCommand::List {
                user,
                r#type,
                limit,
                offset,
                fields,
            } => {
                commands::meetings::list(
                    &mut client,
                    &out,
                    &user,
                    r#type.as_deref(),
                    limit,
                    offset,
                    fields.as_deref(),
                )
                .await
            }
            MeetingsCommand::Get { id } => commands::meetings::get(&mut client, &out, id).await,
            MeetingsCommand::Create {
                topic,
                duration,
                start,
                password,
            } => {
                commands::meetings::create(&mut client, &out, topic, duration, start, password)
                    .await
            }
            MeetingsCommand::Update {
                id,
                topic,
                duration,
                start,
            } => commands::meetings::update(&mut client, &out, id, topic, duration, start).await,
            MeetingsCommand::Delete { id, yes } => {
                commands::meetings::delete(&mut client, &out, id, yes).await
            }
            MeetingsCommand::End { id } => commands::meetings::end(&mut client, &out, id).await,
            MeetingsCommand::Participants { meeting_id } => {
                commands::meetings::participants(&mut client, &out, &meeting_id).await
            }
            MeetingsCommand::Invite { id } => {
                commands::meetings::invite(&mut client, &out, id).await
            }
            MeetingsCommand::Summary { meeting_id } => {
                commands::meetings::summary(&mut client, &out, &meeting_id).await
            }
        },
        Command::Recordings(cmd) => match cmd {
            RecordingsCommand::List {
                user,
                from,
                to,
                limit,
                offset,
                fields,
            } => {
                commands::recordings::list(
                    &mut client,
                    &out,
                    &user,
                    from.as_deref(),
                    to.as_deref(),
                    limit,
                    offset,
                    fields.as_deref(),
                )
                .await
            }
            RecordingsCommand::Get { meeting_id } => {
                commands::recordings::get(&mut client, &out, &meeting_id).await
            }
            RecordingsCommand::Download {
                meeting_id,
                out: out_dir,
            } => commands::recordings::download(&mut client, &out, &meeting_id, &out_dir).await,
            RecordingsCommand::Start { meeting_id } => {
                commands::recordings::control(&mut client, &out, meeting_id, "start").await
            }
            RecordingsCommand::Stop { meeting_id } => {
                commands::recordings::control(&mut client, &out, meeting_id, "stop").await
            }
            RecordingsCommand::Pause { meeting_id } => {
                commands::recordings::control(&mut client, &out, meeting_id, "pause").await
            }
            RecordingsCommand::Resume { meeting_id } => {
                commands::recordings::control(&mut client, &out, meeting_id, "resume").await
            }
            RecordingsCommand::Delete {
                meeting_id,
                permanent,
                yes,
            } => {
                commands::recordings::delete(&mut client, &out, &meeting_id, !permanent, yes).await
            }
            RecordingsCommand::Transcript {
                meeting_id,
                out: out_dir,
            } => commands::recordings::transcript(&mut client, &out, &meeting_id, &out_dir).await,
        },
        Command::Users(cmd) => match cmd {
            UsersCommand::List {
                status,
                limit,
                offset,
                fields,
            } => {
                commands::users::list(
                    &mut client,
                    &out,
                    status.as_deref(),
                    limit,
                    offset,
                    fields.as_deref(),
                )
                .await
            }
            UsersCommand::Get { id_or_email } => {
                commands::users::get(&mut client, &out, &id_or_email).await
            }
            UsersCommand::Me => commands::users::me(&mut client, &out).await,
            UsersCommand::Create {
                email,
                first_name,
                last_name,
                r#type,
            } => {
                commands::users::create(&mut client, &out, email, first_name, last_name, r#type)
                    .await
            }
            UsersCommand::Deactivate { id_or_email } => {
                commands::users::deactivate(&mut client, &out, &id_or_email).await
            }
            UsersCommand::Activate { id_or_email } => {
                commands::users::activate(&mut client, &out, &id_or_email).await
            }
        },
        Command::Reports(cmd) => match cmd {
            ReportsCommand::Meetings {
                user,
                from,
                to,
                limit,
                offset,
                fields,
            } => {
                commands::reports::meetings(
                    &mut client,
                    &out,
                    &user,
                    &from,
                    to.as_deref(),
                    limit,
                    offset,
                    fields.as_deref(),
                )
                .await
            }
            ReportsCommand::Participants { meeting_id } => {
                commands::reports::participants(&mut client, &out, &meeting_id).await
            }
        },
        Command::Webinars(cmd) => match cmd {
            WebinarsCommand::List {
                user,
                limit,
                offset,
                fields,
            } => {
                commands::webinars::list(&mut client, &out, &user, limit, offset, fields.as_deref())
                    .await
            }
            WebinarsCommand::Get { id } => commands::webinars::get(&mut client, &out, id).await,
        },
        Command::Config(
            ConfigCommand::Show | ConfigCommand::Path | ConfigCommand::Delete { .. },
        )
        | Command::Auth(_)
        | Command::Profile(_)
        | Command::Doctor { .. }
        | Command::Init
        | Command::Schema
        | Command::Completions { .. } => {
            unreachable!()
        }
    };

    if let Err(e) = result {
        out.print_error(&e);
        std::process::exit(exit_codes::for_error(&e));
    }
}

fn exit_with_error(error: &api::ApiError, out: &OutputConfig) -> ! {
    out.print_error(error);
    std::process::exit(exit_codes::for_error(error));
}

/// Report arguments that do not parse, then exit.
///
/// Help, version and text mode keep clap's own output. JSON mode puts clap's
/// complete diagnostic in the error envelope, on the last line of stderr.
fn exit_with_parse_error(error: clap::Error, args: &[OsString]) -> ! {
    let raw: Vec<String> = args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let env = std::env::var("ZOOM_OUTPUT").ok();
    if !error.use_stderr() || !OutputFormat::from_raw_args(&raw, env.as_deref()).is_json() {
        error.exit();
    }
    let rendered = match error.kind() {
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => missing_subcommand(args),
        _ => error.to_string(),
    };
    let message = rendered.trim();
    let envelope = serde_json::json!({"error": {
        "kind": "invalid_input",
        "message": message.strip_prefix("error: ").unwrap_or(message),
        "retryable": false
    }});
    eprintln!("{envelope}");
    std::process::exit(error.exit_code());
}

/// Clap's diagnostic for a missing subcommand, which names the available ones.
///
/// The parser answers these arguments with the help text, which does not say
/// what is wrong.
fn missing_subcommand(args: &[OsString]) -> String {
    Cli::command()
        .arg_required_else_help(false)
        .mut_subcommands(|command| command.arg_required_else_help(false))
        .try_get_matches_from(args)
        .map_or_else(
            |error| error.to_string(),
            |_| String::from("a subcommand is required"),
        )
}
