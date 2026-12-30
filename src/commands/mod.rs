pub mod auth;
pub mod config;
pub mod doctor;
pub mod init;
pub mod meetings;
pub mod recordings;
pub mod reports;
pub mod users;
pub mod webinars;

fn schema_doc() -> serde_json::Value {
    let mut schema = serde_json::json!({
        "clispec": "0.3",
        "name": "zoom",
        "version": env!("CARGO_PKG_VERSION"),
        "description": "CLI for the Zoom API",
        "global_args": [
            {
                "name": "--output",
                "type": "string",
                "description": "Output format: auto (default), text, json",
                "default": "auto"
            },
            {
                "name": "--quiet",
                "type": "boolean",
                "description": "Suppress non-data output"
            },
            {
                "name": "--profile",
                "type": "string",
                "description": "Config profile to use"
            },
            {
                "name": "--json",
                "type": "boolean",
                "description": "Output as JSON (alias for --output=json)"
            }
        ],
        "commands": [
            {
                "name": "meetings list",
                "description": "List meetings for a user",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "integer"},
                    {"name": "topic", "type": "string"},
                    {"name": "start_time", "type": "string"},
                    {"name": "duration", "type": "integer"},
                    {"name": "join_url", "type": "string"},
                    {"name": "status", "type": "string"}
                ],
                "args": [
                    {"name": "--user", "type": "string", "default": "me", "description": "User ID or 'me'"},
                    {"name": "--type", "type": "string", "description": "Filter: scheduled|live|upcoming"},
                    {"name": "--limit", "type": "integer", "description": "Maximum number of results"},
                    {"name": "--offset", "type": "integer", "description": "Number of results to skip"},
                    {"name": "--fields", "type": "string[]", "description": "Fields to include in output"}
                ]
            },
            {
                "name": "meetings get",
                "description": "Get a meeting by ID",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "integer"},
                    {"name": "topic", "type": "string"},
                    {"name": "start_time", "type": "string"},
                    {"name": "duration", "type": "integer"},
                    {"name": "join_url", "type": "string"},
                    {"name": "start_url", "type": "string"},
                    {"name": "status", "type": "string"},
                    {"name": "password", "type": "string"}
                ],
                "args": [
                    {"name": "id", "type": "integer", "required": true, "description": "Meeting ID"}
                ]
            },
            {
                "name": "meetings create",
                "description": "Create a meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "id", "type": "integer"},
                    {"name": "topic", "type": "string"},
                    {"name": "join_url", "type": "string"},
                    {"name": "start_url", "type": "string"}
                ],
                "args": [
                    {"name": "--topic", "type": "string", "required": true, "description": "Meeting topic"},
                    {"name": "--duration", "type": "integer", "description": "Duration in minutes"},
                    {"name": "--start", "type": "string", "description": "Start time (ISO 8601)"},
                    {"name": "--password", "type": "string", "description": "Meeting password"}
                ]
            },
            {
                "name": "meetings update",
                "description": "Update a meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "updated", "type": "boolean", "description": "Always true on success"},
                    {"name": "id", "type": "integer", "description": "Meeting ID that was updated"}
                ],
                "args": [
                    {"name": "id", "type": "integer", "required": true, "description": "Meeting ID"},
                    {"name": "--topic", "type": "string", "description": "New topic"},
                    {"name": "--duration", "type": "integer", "description": "New duration in minutes"},
                    {"name": "--start", "type": "string", "description": "New start time (ISO 8601)"}
                ]
            },
            {
                "name": "meetings delete",
                "description": "Delete a meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "deleted", "type": "boolean", "description": "Always true on success"},
                    {"name": "id", "type": "integer", "description": "Meeting ID that was deleted"}
                ],
                "args": [
                    {"name": "id", "type": "integer", "required": true, "description": "Meeting ID"},
                    {"name": "--yes", "type": "boolean", "default": false, "description": "Skip confirmation prompt"}
                ]
            },
            {
                "name": "meetings end",
                "description": "End a live meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "ended", "type": "boolean", "description": "Always true on success"},
                    {"name": "id", "type": "integer", "description": "Meeting ID that was ended"}
                ],
                "args": [
                    {"name": "id", "type": "integer", "required": true, "description": "Meeting ID"}
                ]
            },
            {
                "name": "meetings participants",
                "description": "List participants from a past meeting",
                "mutating": false,
                "output_fields": [
                    {"name": "name", "type": "string"},
                    {"name": "user_email", "type": "string"},
                    {"name": "join_time", "type": "string"},
                    {"name": "leave_time", "type": "string"},
                    {"name": "duration", "type": "integer"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "string", "required": true, "description": "Meeting ID or UUID"}
                ]
            },
            {
                "name": "meetings invite",
                "description": "Get meeting invitation text",
                "mutating": false,
                "output_fields": [
                    {"name": "invitation", "type": "string"}
                ],
                "args": [
                    {"name": "id", "type": "integer", "required": true, "description": "Meeting ID"}
                ]
            },
            {
                "name": "meetings summary",
                "description": "Get the AI Companion summary of a past meeting, as Markdown",
                "mutating": false,
                "output_fields": [
                    {"name": "meeting_id", "type": "integer"},
                    {"name": "meeting_uuid", "type": "string", "description": "UUID of the occurrence the summary belongs to"},
                    {"name": "meeting_topic", "type": "string"},
                    {"name": "meeting_host_email", "type": "string"},
                    {"name": "meeting_start_time", "type": "string"},
                    {"name": "meeting_end_time", "type": "string"},
                    {"name": "summary_title", "type": "string"},
                    {"name": "summary_content", "type": "string", "description": "The whole summary, as Markdown"},
                    {"name": "summary_created_time", "type": "string"},
                    {"name": "summary_last_modified_time", "type": "string"},
                    {"name": "summary_doc_url", "type": "string", "description": "The summary in Zoom Docs"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "string", "required": true, "description": "Meeting ID (latest occurrence) or UUID"}
                ]
            },
            {
                "name": "recordings list",
                "description": "List cloud recordings for a user",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "integer"},
                    {"name": "topic", "type": "string"},
                    {"name": "start_time", "type": "string"},
                    {"name": "duration", "type": "integer"},
                    {"name": "total_size", "type": "integer"},
                    {"name": "recording_files", "type": "array"}
                ],
                "args": [
                    {"name": "--user", "type": "string", "default": "me", "description": "User ID or 'me'"},
                    {"name": "--from", "type": "string", "description": "Start date (YYYY-MM-DD)"},
                    {"name": "--to", "type": "string", "description": "End date (YYYY-MM-DD)"},
                    {"name": "--limit", "type": "integer", "description": "Maximum number of results"},
                    {"name": "--offset", "type": "integer", "description": "Number of results to skip"},
                    {"name": "--fields", "type": "string[]", "description": "Fields to include in output"}
                ]
            },
            {
                "name": "recordings get",
                "description": "Get recording details for a meeting",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "integer"},
                    {"name": "topic", "type": "string"},
                    {"name": "start_time", "type": "string"},
                    {"name": "duration", "type": "integer"},
                    {"name": "total_size", "type": "integer"},
                    {"name": "recording_files", "type": "array"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "string", "required": true, "description": "Meeting ID or UUID"}
                ]
            },
            {
                "name": "recordings download",
                "description": "Download recording files for a meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "downloaded", "type": "integer", "description": "Number of files successfully downloaded"},
                    {"name": "meeting_id", "type": "string", "description": "Meeting ID or UUID that was downloaded"},
                    {"name": "out_dir", "type": "string", "description": "Directory files were written to"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "string", "required": true, "description": "Meeting ID or UUID"},
                    {"name": "--out", "type": "path", "default": ".", "description": "Output directory"}
                ]
            },
            {
                "name": "recordings delete",
                "description": "Delete all cloud recordings for a meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "deleted", "type": "boolean", "description": "Always true on success"},
                    {"name": "meeting_id", "type": "string", "description": "Meeting ID or UUID whose recordings were deleted"},
                    {"name": "trash", "type": "boolean", "description": "True if moved to trash, false if permanently deleted"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "string", "required": true, "description": "Meeting ID or UUID"},
                    {"name": "--permanent", "type": "boolean", "default": false, "description": "Permanently delete instead of moving to trash"},
                    {"name": "--yes", "type": "boolean", "default": false, "description": "Skip confirmation prompt"}
                ]
            },
            {
                "name": "recordings start",
                "description": "Start cloud recording for a live meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "action", "type": "string", "description": "The action Zoom accepted (always 'start')"},
                    {"name": "meeting_id", "type": "integer", "description": "Numeric meeting ID the action was applied to"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "integer", "required": true, "description": "Numeric meeting ID of the live meeting"}
                ]
            },
            {
                "name": "recordings stop",
                "description": "Stop cloud recording for a live meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "action", "type": "string", "description": "The action Zoom accepted (always 'stop')"},
                    {"name": "meeting_id", "type": "integer", "description": "Numeric meeting ID the action was applied to"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "integer", "required": true, "description": "Numeric meeting ID of the live meeting"}
                ]
            },
            {
                "name": "recordings pause",
                "description": "Pause cloud recording for a live meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "action", "type": "string", "description": "The action Zoom accepted (always 'pause')"},
                    {"name": "meeting_id", "type": "integer", "description": "Numeric meeting ID the action was applied to"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "integer", "required": true, "description": "Numeric meeting ID of the live meeting"}
                ]
            },
            {
                "name": "recordings resume",
                "description": "Resume cloud recording for a live meeting",
                "mutating": true,
                "output_fields": [
                    {"name": "action", "type": "string", "description": "The action Zoom accepted (always 'resume')"},
                    {"name": "meeting_id", "type": "integer", "description": "Numeric meeting ID the action was applied to"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "integer", "required": true, "description": "Numeric meeting ID of the live meeting"}
                ]
            },
            {
                "name": "recordings transcript",
                "description": "Download transcript files (VTT/chat) for a meeting, recorded or not",
                "mutating": true,
                "output_fields": [
                    {"name": "files_downloaded", "type": "integer", "description": "Number of transcript/chat files downloaded"},
                    {"name": "paths", "type": "array", "description": "Absolute paths of the downloaded files"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "string", "required": true, "description": "Meeting ID or UUID"},
                    {"name": "--out", "type": "path", "default": ".", "description": "Output directory"}
                ]
            },
            {
                "name": "users list",
                "description": "List users in the account",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "string"},
                    {"name": "email", "type": "string"},
                    {"name": "display_name", "type": "string"},
                    {"name": "first_name", "type": "string"},
                    {"name": "last_name", "type": "string"},
                    {"name": "status", "type": "string"},
                    {"name": "type", "type": "integer"}
                ],
                "args": [
                    {"name": "--status", "type": "string", "description": "Filter: active|inactive|pending"},
                    {"name": "--limit", "type": "integer", "description": "Maximum number of results"},
                    {"name": "--offset", "type": "integer", "description": "Number of results to skip"},
                    {"name": "--fields", "type": "string[]", "description": "Fields to include in output"}
                ]
            },
            {
                "name": "users get",
                "description": "Get a user by ID or email",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "string"},
                    {"name": "email", "type": "string"},
                    {"name": "display_name", "type": "string"},
                    {"name": "first_name", "type": "string"},
                    {"name": "last_name", "type": "string"},
                    {"name": "status", "type": "string"},
                    {"name": "type", "type": "integer"}
                ],
                "args": [
                    {"name": "id_or_email", "type": "string", "required": true, "description": "User ID or email"}
                ]
            },
            {
                "name": "users me",
                "description": "Get the current user",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "string"},
                    {"name": "email", "type": "string"},
                    {"name": "display_name", "type": "string"},
                    {"name": "first_name", "type": "string"},
                    {"name": "last_name", "type": "string"},
                    {"name": "status", "type": "string"},
                    {"name": "type", "type": "integer"}
                ]
            },
            {
                "name": "users create",
                "description": "Create a new user",
                "mutating": true,
                "output_fields": [
                    {"name": "id", "type": "string"},
                    {"name": "email", "type": "string"},
                    {"name": "first_name", "type": "string"},
                    {"name": "last_name", "type": "string"},
                    {"name": "status", "type": "string"}
                ],
                "args": [
                    {"name": "--email", "type": "string", "required": true, "description": "User email"},
                    {"name": "--first-name", "type": "string", "description": "First name"},
                    {"name": "--last-name", "type": "string", "description": "Last name"},
                    {"name": "--type", "type": "integer", "default": 1, "description": "User type: 1=Basic, 2=Licensed, 3=On-prem"}
                ]
            },
            {
                "name": "users deactivate",
                "description": "Deactivate a user",
                "mutating": true,
                "output_fields": [],
                "args": [
                    {"name": "id_or_email", "type": "string", "required": true, "description": "User ID or email"}
                ]
            },
            {
                "name": "users activate",
                "description": "Activate (reactivate) a user",
                "mutating": true,
                "output_fields": [],
                "args": [
                    {"name": "id_or_email", "type": "string", "required": true, "description": "User ID or email"}
                ]
            },
            {
                "name": "webinars list",
                "description": "List webinars for a user",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "integer"},
                    {"name": "topic", "type": "string"},
                    {"name": "start_time", "type": "string"},
                    {"name": "duration", "type": "integer"},
                    {"name": "join_url", "type": "string"},
                    {"name": "status", "type": "string"}
                ],
                "args": [
                    {"name": "--user", "type": "string", "default": "me", "description": "User ID or 'me'"},
                    {"name": "--limit", "type": "integer", "description": "Maximum number of results"},
                    {"name": "--offset", "type": "integer", "description": "Number of results to skip"},
                    {"name": "--fields", "type": "string[]", "description": "Fields to include in output"}
                ]
            },
            {
                "name": "webinars get",
                "description": "Get a webinar by ID",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "integer"},
                    {"name": "topic", "type": "string"},
                    {"name": "start_time", "type": "string"},
                    {"name": "duration", "type": "integer"},
                    {"name": "join_url", "type": "string"},
                    {"name": "status", "type": "string"},
                    {"name": "agenda", "type": "string"}
                ],
                "args": [
                    {"name": "id", "type": "integer", "required": true, "description": "Webinar ID"}
                ]
            },
            {
                "name": "reports meetings",
                "description": "Meeting summary report for a user",
                "mutating": false,
                "output_fields": [
                    {"name": "id", "type": "integer"},
                    {"name": "uuid", "type": "string"},
                    {"name": "topic", "type": "string"},
                    {"name": "start_time", "type": "string"},
                    {"name": "duration", "type": "integer"},
                    {"name": "participants_count", "type": "integer"},
                    {"name": "total_minutes", "type": "integer"}
                ],
                "args": [
                    {"name": "--user", "type": "string", "default": "me", "description": "User ID or 'me'"},
                    {"name": "--from", "type": "string", "required": true, "description": "Start date (YYYY-MM-DD)"},
                    {"name": "--to", "type": "string", "description": "End date (YYYY-MM-DD, default: today)"},
                    {"name": "--limit", "type": "integer", "description": "Maximum number of results"},
                    {"name": "--offset", "type": "integer", "description": "Number of results to skip"},
                    {"name": "--fields", "type": "string[]", "description": "Fields to include in output"}
                ]
            },
            {
                "name": "reports participants",
                "description": "Participant report for a past meeting",
                "mutating": false,
                "output_fields": [
                    {"name": "name", "type": "string"},
                    {"name": "user_email", "type": "string"},
                    {"name": "join_time", "type": "string"},
                    {"name": "leave_time", "type": "string"},
                    {"name": "duration", "type": "integer"}
                ],
                "args": [
                    {"name": "meeting_id", "type": "string", "required": true, "description": "Meeting ID or UUID"}
                ]
            },
            {
                "name": "config show",
                "description": "Show current configuration",
                "mutating": false,
                "output_fields": [
                    {"name": "config_file", "type": "string"},
                    {"name": "file_exists", "type": "boolean"},
                    {"name": "profiles", "type": "object"},
                    {"name": "active_profile", "type": "string"},
                    {"name": "env_overrides", "type": "object"}
                ]
            },
            {
                "name": "config path",
                "description": "Print the configuration file path",
                "mutating": false,
                "output_fields": [
                    {"name": "config_path", "type": "string"}
                ]
            },
            {
                "name": "config delete",
                "description": "Delete a profile from the config file",
                "mutating": true,
                "output_fields": [],
                "args": [
                    {"name": "profile", "type": "string", "required": true, "description": "Profile name to delete"},
                    {"name": "--force", "type": "boolean", "default": false, "description": "Skip confirmation prompt"}
                ]
            },
            {
                "name": "auth login",
                "description": "Configure credentials interactively and verify them",
                "mutating": true,
                "output_fields": [
                    {"name": "configPath", "type": "string"},
                    {"name": "tokenInstructions", "type": "object"},
                    {"name": "requiredCredentials", "type": "array", "items": {"type": "string"}},
                    {"name": "requiredScopes", "type": "array", "items": {"type": "string"}},
                    {"name": "optionalScopes", "type": "array", "items": {"type": "string"}},
                    {"name": "example", "type": "object"}
                ]
            },
            {
                "name": "auth status",
                "description": "Show whether credentials are configured and valid",
                "mutating": false,
                "output_fields": [
                    {"name": "profile", "type": "string"},
                    {"name": "status", "type": "string"},
                    {"name": "configured", "type": "boolean"},
                    {"name": "verified", "type": "boolean"},
                    {"name": "credential_source", "type": "string"}
                ],
                "args": [
                    {"name": "--offline", "type": "boolean", "default": false, "description": "Check local configuration without contacting Zoom"}
                ]
            },
            {
                "name": "auth logout",
                "description": "Remove the stored client secret for the selected profile",
                "mutating": true,
                "output_fields": [
                    {"name": "profile", "type": "string"},
                    {"name": "logged_out", "type": "boolean"},
                    {"name": "credential_removed", "type": "boolean"},
                    {"name": "environment_override", "type": "boolean"}
                ]
            },
            {
                "name": "profile list",
                "description": "List configured profiles",
                "mutating": false,
                "output_fields": [
                    {"name": "items", "type": "array", "items": {"type": "object", "fields": [
                        {"name": "name", "type": "string"},
                        {"name": "active", "type": "boolean"},
                        {"name": "account_id", "type": "string"},
                        {"name": "client_id", "type": "string"},
                        {"name": "configured", "type": "boolean"}
                    ]}},
                    {"name": "total", "type": "integer"}
                ]
            },
            {
                "name": "profile use",
                "description": "Select the default profile",
                "mutating": true,
                "output_fields": [
                    {"name": "profile", "type": "string"},
                    {"name": "active", "type": "boolean"}
                ],
                "args": [
                    {"name": "name", "type": "string", "required": true, "description": "Profile name to select"}
                ]
            },
            {
                "name": "profile remove",
                "description": "Remove a profile",
                "mutating": true,
                "output_fields": [
                    {"name": "profile", "type": "string"},
                    {"name": "removed", "type": "boolean"}
                ],
                "args": [
                    {"name": "name", "type": "string", "required": true, "description": "Profile name to remove"},
                    {"name": "--yes", "type": "boolean", "default": false, "description": "Confirm profile removal"}
                ]
            },
            {
                "name": "doctor",
                "description": "Check configuration and Zoom connectivity",
                "mutating": false,
                "output_fields": [
                    {"name": "ok", "type": "boolean"},
                    {"name": "offline", "type": "boolean"},
                    {"name": "checks", "type": "array", "items": {"type": "object", "fields": [
                        {"name": "name", "type": "string"},
                        {"name": "ok", "type": "boolean"},
                        {"name": "detail", "type": "string"}
                    ]}}
                ],
                "args": [
                    {"name": "--offline", "type": "boolean", "default": false, "description": "Check local configuration without contacting Zoom"}
                ]
            },
            {
                "name": "init",
                "description": "Set up credentials interactively. When stdout is not a TTY, prints JSON setup instructions instead.",
                "mutating": true,
                "output_fields": [
                    {"name": "configPath", "type": "string", "description": "Absolute path to the config file that will be written"},
                    {"name": "tokenInstructions", "type": "object", "description": "Step-by-step instructions for creating a Server-to-Server OAuth app"},
                    {"name": "requiredCredentials", "type": "array", "description": "Credential keys required in the config file: account_id, client_id, client_secret"},
                    {"name": "requiredScopes", "type": "array", "description": "Zoom OAuth scopes that must be granted to the app"},
                    {"name": "optionalScopes", "type": "array", "description": "Zoom OAuth scopes that unlock additional commands"},
                    {"name": "example", "type": "object", "description": "Example config file path and format"}
                ],
                "args": [
                    {"name": "--profile", "type": "string", "description": "Profile name to create or update"}
                ]
            },
            {
                "name": "schema",
                "description": "Print the machine-readable clispec v0.3 schema",
                "mutating": false
            },
            {
                "name": "completions",
                "description": "Generate shell completions",
                "mutating": false,
                "args": [
                    {"name": "shell", "type": "string", "required": true, "description": "Shell to generate completions for"}
                ]
            }
        ],
        "errors": [
            {"kind": "auth_error", "exit_code": 2, "retryable": false, "description": "Authentication failed or forbidden"},
            {"kind": "not_found", "exit_code": 3, "retryable": false, "description": "Resource not found"},
            {"kind": "invalid_input", "exit_code": 2, "retryable": false, "description": "Invalid user input or missing config"},
            {"kind": "rate_limit", "exit_code": 1, "retryable": true, "description": "Rate limited by Zoom API"},
            {"kind": "api_error", "exit_code": 1, "retryable": false, "description": "Non-2xx response from Zoom API"},
            {"kind": "http_error", "exit_code": 1, "retryable": true, "description": "Network or TLS error"},
            {"kind": "error", "exit_code": 1, "retryable": false, "description": "Unexpected error"},
            {"kind": "confirmation_required", "exit_code": 2, "retryable": false, "description": "Destructive operation requires explicit confirmation"},
            {"kind": "conflict", "exit_code": 1, "retryable": false, "description": "Resource already exists or state conflict"},
            {"kind": "not_ready", "exit_code": 1, "retryable": true, "description": "Zoom is still preparing the resource"}
        ]
    });
    enrich_v0_3(&mut schema);
    schema
}

fn enrich_v0_3(schema: &mut serde_json::Value) {
    schema["output"] = serde_json::json!({"tty":"text","piped":"json"});
    let Some(commands) = schema["commands"].as_array_mut() else {
        return;
    };
    for command in commands {
        let Some(object) = command.as_object_mut() else {
            continue;
        };
        let name = object["name"].as_str().unwrap_or_default().to_string();
        let mutating = object["mutating"].as_bool().unwrap_or(false);
        object.insert(
            "effects".into(),
            serde_json::json!(if !mutating {
                "read_only"
            } else if name.ends_with(" create") {
                "non_idempotent"
            } else {
                "idempotent"
            }),
        );

        if name == "completions" {
            object.insert("output_kind".into(), serde_json::json!("opaque"));
            object.insert("media_type".into(), serde_json::json!("text/plain"));
            continue;
        }

        let unbounded = matches!(
            name.as_str(),
            "meetings list"
                | "recordings list"
                | "users list"
                | "webinars list"
                | "reports meetings"
        );
        object.insert(
            "cardinality".into(),
            serde_json::json!(if unbounded { "unbounded" } else { "bounded" }),
        );
        if unbounded {
            object.insert(
                "pagination".into(),
                serde_json::json!({"style":"offset","limit_arg":"--limit","offset_arg":"--offset"}),
            );
            object.insert("fields_arg".into(), serde_json::json!("--fields"));
        }
        if matches!(
            name.as_str(),
            "meetings delete" | "recordings delete" | "config delete" | "profile remove"
        ) {
            object.insert(
                "confirmation_bypass_arg".into(),
                serde_json::json!(if name == "config delete" {
                    "--force"
                } else {
                    "--yes"
                }),
            );
        }
        if name == "config show" {
            object.insert(
                "example".into(),
                serde_json::json!({"args":["config","show"]}),
            );
        }
        if name == "schema" {
            object.insert("cardinality".into(), serde_json::json!("single"));
            object.insert(
                "stdout_schema".into(),
                serde_json::json!({"$ref":"https://clispec.dev/schema/v0.3.json"}),
            );
        }

        if let Some(fields) = object
            .get_mut("output_fields")
            .and_then(serde_json::Value::as_array_mut)
        {
            for field in fields {
                let Some(field) = field.as_object_mut() else {
                    continue;
                };
                if field.get("type").and_then(serde_json::Value::as_str) == Some("array")
                    && !field.contains_key("items")
                {
                    let string_items = matches!(
                        field.get("name").and_then(serde_json::Value::as_str),
                        Some("paths" | "requiredCredentials" | "requiredScopes" | "optionalScopes")
                    );
                    field.insert(
                        "items".into(),
                        serde_json::json!({"type": if string_items { "string" } else { "object" }}),
                    );
                }
            }
        }
        if !object.contains_key("output_fields") && !object.contains_key("stdout_schema") {
            object.insert("stdout_schema".into(), serde_json::json!({}));
        }
    }
}

pub fn schema() {
    println!(
        "{}",
        serde_json::to_string_pretty(&schema_doc()).expect("serialize")
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonschema;

    #[test]
    fn schema_output_is_valid_json_with_required_fields() {
        let doc = schema_doc();
        assert_eq!(doc["clispec"], "0.3");
        assert_eq!(doc["name"], "zoom");
        assert!(!doc["version"].as_str().unwrap_or("").is_empty());
        assert!(!doc["commands"].as_array().unwrap().is_empty());
        let errors = doc["errors"].as_array().unwrap();
        assert!(!errors.is_empty());
        assert!(
            errors
                .iter()
                .all(|e| e["kind"].is_string() && e["exit_code"].is_number())
        );
    }

    #[test]
    fn schema_output_validates_against_clispec_v0_3_json_schema() {
        let schema_json = include_str!("../../tests/fixtures/clispec-v0.3.json");
        let meta_schema: serde_json::Value =
            serde_json::from_str(schema_json).expect("fixture must be valid JSON");
        let validator =
            jsonschema::validator_for(&meta_schema).expect("clispec JSON Schema must compile");
        let doc = schema_doc();
        let errors: Vec<String> = validator.iter_errors(&doc).map(|e| e.to_string()).collect();
        assert!(
            errors.is_empty(),
            "schema output does not validate against clispec v0.3:\n{}",
            errors.join("\n")
        );
    }

    #[test]
    fn schema_errors_include_conflict_kind() {
        let doc = schema_doc();
        let errors = doc["errors"].as_array().unwrap();
        let has_conflict = errors.iter().any(|e| e["kind"] == "conflict");
        assert!(has_conflict, "errors must include 'conflict' kind");
    }

    #[test]
    fn schema_errors_match_what_the_cli_reports() {
        use crate::api::ApiError;
        let doc = schema_doc();
        for error in [
            ApiError::Auth("x".into()),
            ApiError::NotFound("x".into()),
            ApiError::InvalidInput("x".into()),
            ApiError::ConfirmationRequired("x".into()),
            ApiError::Conflict("x".into()),
            ApiError::NotReady("x".into()),
            ApiError::RateLimit,
            ApiError::Api {
                status: 500,
                message: "x".into(),
            },
            ApiError::Other("x".into()),
        ] {
            let kind = error.kind();
            let described = doc["errors"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["kind"] == kind)
                .unwrap_or_else(|| panic!("schema does not describe {kind}"));
            let reported: serde_json::Value =
                serde_json::from_str(&error.to_structured_json()).unwrap();
            assert_eq!(
                described["retryable"], reported["error"]["retryable"],
                "{kind}"
            );
            assert_eq!(
                described["exit_code"],
                crate::output::exit_codes::for_error(&error),
                "{kind}"
            );
        }
    }

    #[test]
    fn schema_all_commands_have_mutating_field() {
        let doc = schema_doc();
        if let Some(cmds) = doc["commands"].as_array() {
            for cmd in cmds {
                assert!(
                    cmd["mutating"].is_boolean(),
                    "command '{}' must have a boolean mutating field",
                    cmd["name"].as_str().unwrap_or("?")
                );
            }
        }
    }
}
