use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::api::types::RecordingFile;
use crate::api::{ApiError, ZoomClient};
use crate::output::{self, OutputConfig};

/// Sanitize a string for use as a filename component.
///
/// Passes through alphanumeric characters, `-`, and `_` unchanged (lowercased).
/// All other characters are replaced with `_`.
fn sanitize_path_component(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

/// Recording files in the order they were recorded, so that which of two
/// same-named files gets the plain name does not depend on the listing order.
fn by_start<'a>(files: impl IntoIterator<Item = &'a RecordingFile>) -> Vec<&'a RecordingFile> {
    let mut files: Vec<_> = files.into_iter().collect();
    files.sort_by_key(|f| (&f.recording_start, &f.id));
    files
}

fn same_content(a: &Path, b: &Path) -> std::io::Result<bool> {
    if std::fs::metadata(a)?.len() != std::fs::metadata(b)?.len() {
        return Ok(false);
    }
    let mut a = std::io::BufReader::new(std::fs::File::open(a)?);
    let mut b = std::io::BufReader::new(std::fs::File::open(b)?);
    let (mut left, mut right) = ([0; 8192], [0; 8192]);
    loop {
        let n = a.read(&mut left)?;
        if n == 0 {
            return Ok(true);
        }
        b.read_exact(&mut right[..n])?;
        if left[..n] != right[..n] {
            return Ok(false);
        }
    }
}

/// Choose where a downloaded file goes. `{stem}.{ext}` is preferred. When that
/// name belongs to another file, of this run (`taken`) or on disk with other
/// content, the recording start and then the file ID are added to it. A name
/// that carries either is specific to this file and may be overwritten.
fn destination(
    dir: &Path,
    stem: &str,
    ext: &str,
    file: &RecordingFile,
    staged: &Path,
    taken: &HashSet<PathBuf>,
) -> std::io::Result<PathBuf> {
    let free = |path: &Path| -> std::io::Result<bool> {
        Ok(!taken.contains(path) && (!path.try_exists()? || same_content(path, staged)?))
    };

    let plain = dir.join(format!("{stem}.{ext}"));
    if free(&plain)? {
        return Ok(plain);
    }

    let mut specific = stem.to_string();
    let start = file
        .recording_start
        .as_ref()
        .map(|s| s.replace(':', "-").replace('T', "_"));
    for part in [start, file.id.clone()].into_iter().flatten() {
        specific = format!("{specific}_{}", sanitize_path_component(&part));
        let path = dir.join(format!("{specific}.{ext}"));
        if !taken.contains(&path) {
            return Ok(path);
        }
    }

    let mut number = 2;
    loop {
        let path = dir.join(format!("{specific}_{number}.{ext}"));
        if free(&path)? {
            return Ok(path);
        }
        number += 1;
    }
}

/// The extension to save a recording file under: the one Zoom reports, or the
/// usual one for its type. Only a plain word is taken from the API, so that it
/// cannot alter the path.
fn extension(file: &RecordingFile) -> String {
    let reported = file
        .file_extension
        .as_deref()
        .filter(|e| !e.is_empty() && e.chars().all(|c| c.is_ascii_alphanumeric()));
    if let Some(reported) = reported {
        return reported.to_ascii_lowercase();
    }
    match file.file_type.as_deref() {
        Some("MP4") => "mp4",
        Some("M4A") => "m4a",
        Some("CHAT") => "txt",
        Some("TRANSCRIPT" | "CC") => "vtt",
        Some("CSV") => "csv",
        Some("TIMELINE") => "json",
        _ => "bin",
    }
    .to_string()
}

/// Download one recording file into `dir` without replacing a different one.
async fn save(
    client: &mut ZoomClient,
    out: &OutputConfig,
    file: &RecordingFile,
    url: &str,
    dir: &Path,
    (stem, ext): (&str, &str),
    taken: &mut HashSet<PathBuf>,
) -> Result<PathBuf, ApiError> {
    let file_type = file.file_type.as_deref().unwrap_or("unknown");
    out.print_message(&format!("Downloading {file_type} {stem}.{ext}"));

    let staged = dir.join(format!("{stem}.{ext}.part"));
    let bytes = client.download_recording_file(url, &staged).await?;
    let placed = destination(dir, stem, ext, file, &staged, taken).and_then(|dest| {
        std::fs::rename(&staged, &dest)?;
        Ok(dest)
    });
    let dest = placed.map_err(|e| {
        let _ = std::fs::remove_file(&staged);
        ApiError::Other(format!("Cannot save {stem}.{ext}: {e}"))
    })?;

    out.print_message(&format!(
        "  {:.1} MB written to {}",
        bytes as f64 / 1_048_576.0,
        dest.display()
    ));
    taken.insert(dest.clone());
    Ok(dest)
}

#[allow(clippy::too_many_arguments)]
pub async fn list(
    client: &mut ZoomClient,
    out: &OutputConfig,
    user: &str,
    from: Option<&str>,
    to: Option<&str>,
    limit: Option<u32>,
    offset: Option<u32>,
    fields: Option<&[String]>,
) -> Result<(), ApiError> {
    let result = client.list_recordings(user, from, to).await?;
    let recordings = result.recordings.as_deref().unwrap_or_default();

    if out.json {
        let mut items: Vec<serde_json::Value> = recordings
            .iter()
            .map(|r| serde_json::to_value(r).expect("serialize"))
            .collect();

        if let Some(field_list) = fields {
            items = items
                .into_iter()
                .map(|mut item| {
                    if let Some(obj) = item.as_object_mut() {
                        obj.retain(|k, _| field_list.iter().any(|f| f == k));
                    }
                    item
                })
                .collect();
        }

        let total = result.total_records.unwrap_or(items.len() as u64);
        let offset_val = offset.unwrap_or(0) as usize;
        let limited: Vec<serde_json::Value> = items
            .into_iter()
            .skip(offset_val)
            .take(limit.unwrap_or(u32::MAX) as usize)
            .collect();
        let actual_limit = limit.unwrap_or(limited.len() as u32);

        let envelope = serde_json::json!({
            "items": limited,
            "total": total,
            "limit": actual_limit,
            "offset": offset.unwrap_or(0)
        });
        out.print_data(&serde_json::to_string_pretty(&envelope).expect("serialize"));
    } else {
        if recordings.is_empty() {
            out.print_message("No recordings found.");
            return Ok(());
        }
        let rows: Vec<Vec<String>> = recordings
            .iter()
            .map(|r| {
                vec![
                    r.id.to_string(),
                    r.topic.clone(),
                    output::format_timestamp(&r.start_time),
                    r.duration
                        .map(|d| format!("{d} min"))
                        .unwrap_or_else(|| "-".into()),
                    r.recording_files
                        .as_ref()
                        .map(|f| f.len().to_string())
                        .unwrap_or_else(|| "0".into()),
                ]
            })
            .collect();
        out.print_data(&output::table(
            &["ID", "TOPIC", "START TIME", "DURATION", "FILES"],
            &rows,
        ));
        if let Some(total) = result.total_records {
            out.print_message(&format!("{total} recording(s) total"));
        }
    }
    Ok(())
}

pub async fn get(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: &str,
) -> Result<(), ApiError> {
    let recording = client.get_recording(meeting_id).await?;

    if out.json {
        out.print_data(&serde_json::to_string_pretty(&recording).expect("serialize"));
    } else {
        out.print_data(&output::kv_block(&[
            ("id", recording.id.to_string()),
            ("topic", recording.topic.clone()),
            (
                "start_time",
                output::format_timestamp(&recording.start_time),
            ),
            (
                "duration",
                recording
                    .duration
                    .map(|d| format!("{d} min"))
                    .unwrap_or_else(|| "-".into()),
            ),
            (
                "files",
                recording
                    .recording_files
                    .as_ref()
                    .map(|f| f.len().to_string())
                    .unwrap_or_else(|| "0".into()),
            ),
        ]));
        if let Some(files) = &recording.recording_files
            && !files.is_empty()
        {
            out.print_data("\nFiles:");
            for f in files {
                let file_type = f.file_type.clone().unwrap_or_else(|| "unknown".into());
                let size = f
                    .file_size
                    .map(|s| format!("{:.1} MB", s as f64 / 1_048_576.0))
                    .unwrap_or_else(|| "-".into());
                out.print_data(&format!(
                    "  {} {} {}",
                    file_type,
                    size,
                    f.download_url.as_deref().unwrap_or("-")
                ));
            }
        }
    }
    Ok(())
}

pub async fn download(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: &str,
    out_dir: &str,
) -> Result<(), ApiError> {
    let recording = client.get_recording(meeting_id).await?;
    let files = recording.recording_files.unwrap_or_default();

    if files.is_empty() {
        out.print_message("No recording files found for this meeting.");
        return Ok(());
    }

    let dir = std::path::Path::new(out_dir);
    if !dir.exists() {
        std::fs::create_dir_all(dir)
            .map_err(|e| ApiError::Other(format!("Cannot create output directory: {e}")))?;
    }

    let safe_topic = sanitize_path_component(&recording.topic);
    let mut taken = HashSet::new();
    for file in by_start(&files) {
        let download_url = match &file.download_url {
            Some(u) => u,
            None => continue,
        };

        let file_type = file.file_type.as_deref().unwrap_or("unknown");
        let ext = extension(file);
        // recording_type (e.g. "shared_screen_with_speaker_view") tells the
        // files of one segment apart; `save` handles the ones that share it.
        let discriminator =
            sanitize_path_component(file.recording_type.as_deref().unwrap_or(file_type));
        let stem = format!(
            "{}_{}_{}",
            safe_topic,
            recording.start_time.replace(':', "-").replace('T', "_"),
            discriminator,
        );
        save(
            client,
            out,
            file,
            download_url,
            dir,
            (&stem, &ext),
            &mut taken,
        )
        .await?;
    }
    let downloaded = taken.len();

    out.print_result(
        &serde_json::json!({"downloaded": downloaded, "meeting_id": meeting_id, "out_dir": out_dir}),
        &format!("{downloaded} file(s) downloaded to {out_dir}"),
    );
    Ok(())
}

/// The transcript Zoom keeps with a meeting that has none in a cloud recording.
async fn unrecorded_transcript(
    client: &mut ZoomClient,
    meeting_id: &str,
) -> Result<RecordingFile, ApiError> {
    let transcript = client.get_meeting_transcript(meeting_id).await?;
    if transcript.can_download != Some(false)
        && let Some(url) = transcript.download_url
    {
        return Ok(RecordingFile {
            file_type: Some("TRANSCRIPT".into()),
            recording_type: Some("audio_transcript".into()),
            recording_start: transcript.transcript_created_time,
            download_url: Some(url),
            ..Default::default()
        });
    }
    Err(match transcript.download_restriction_reason.as_deref() {
        Some("NOT_READY") => {
            ApiError::NotReady("Zoom is still processing the transcript. Try again later.".into())
        }
        Some("DELETED_OR_TRASHED") => {
            ApiError::NotFound("The transcript was deleted or moved to the trash.".into())
        }
        Some("NO_TRANSCRIPT_DATA") => {
            ApiError::NotFound("Zoom has no transcript for this meeting.".into())
        }
        _ => ApiError::NotFound(
            "Zoom does not offer the transcript of this meeting for download.".into(),
        ),
    })
}

pub async fn transcript(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: &str,
    out_dir: &str,
) -> Result<(), ApiError> {
    let mut transcript_files = match client.get_recording(meeting_id).await {
        Ok(recording) => recording.recording_files.unwrap_or_default(),
        Err(ApiError::NotFound(_)) => Vec::new(),
        Err(e) => return Err(e),
    };
    transcript_files.retain(|f| matches!(f.file_type.as_deref(), Some("TRANSCRIPT" | "CHAT")));

    if transcript_files.is_empty() {
        transcript_files.push(unrecorded_transcript(client, meeting_id).await?);
    }

    let dir = std::path::Path::new(out_dir);
    if !dir.exists() {
        std::fs::create_dir_all(dir)
            .map_err(|e| ApiError::Other(format!("Cannot create output directory: {e}")))?;
    }

    let mut paths: Vec<String> = Vec::new();
    let mut taken = HashSet::new();

    for file in by_start(&transcript_files) {
        let download_url = match &file.download_url {
            Some(u) => u,
            None => continue,
        };

        let file_type = file.file_type.as_deref().unwrap_or("unknown");
        let ext = extension(file);

        // Sanitize the meeting_id so API-sourced values cannot introduce path
        // traversal components.
        let safe_id = sanitize_path_component(meeting_id);
        let discriminator =
            sanitize_path_component(file.recording_type.as_deref().unwrap_or(file_type));

        let stem = format!("{safe_id}_{discriminator}");
        let dest = save(
            client,
            out,
            file,
            download_url,
            dir,
            (&stem, &ext),
            &mut taken,
        )
        .await?;
        paths.push(dest.display().to_string());
    }

    out.print_result(
        &serde_json::json!({"files_downloaded": paths.len(), "paths": paths}),
        &paths
            .iter()
            .map(|p| format!("Downloaded: {p}"))
            .collect::<Vec<_>>()
            .join("\n"),
    );

    Ok(())
}

pub async fn delete(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: &str,
    trash: bool,
    yes: bool,
) -> Result<(), ApiError> {
    if !yes {
        return Err(ApiError::ConfirmationRequired(
            "Deleting recordings is irreversible. Pass --yes to confirm.".into(),
        ));
    }
    client.delete_recording(meeting_id, trash).await?;
    let disposition = if trash {
        "moved to trash"
    } else {
        "permanently deleted"
    };
    out.print_result(
        &serde_json::json!({"deleted": true, "meeting_id": meeting_id, "trash": trash}),
        &format!("Recordings for meeting {meeting_id} {disposition}."),
    );
    Ok(())
}

pub async fn control(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: u64,
    action: &str,
) -> Result<(), ApiError> {
    client.control_recording(meeting_id, action).await?;
    out.print_result(
        &serde_json::json!({"action": action, "meeting_id": meeting_id}),
        &format!("Zoom accepted the request to {action} recording meeting {meeting_id}."),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::ZoomClient;
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn test_out() -> OutputConfig {
        OutputConfig::for_test()
    }

    #[tokio::test]
    async fn recordings_list_empty_is_ok() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v2/users/me/recordings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "meetings": [],
                "total_records": 0
            })))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        list(&mut client, &test_out(), "me", None, None, None, None, None)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn recordings_get_returns_recording_with_files() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v2/meetings/abc123/recordings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": 123456789,
                "topic": "Design Review",
                "start_time": "2026-04-01T10:00:00Z",
                "duration": 45,
                "recording_files": [
                    {
                        "id": "rf-001",
                        "file_type": "MP4",
                        "file_size": 52428800,
                        "download_url": "https://zoom.us/rec/download/abc123.mp4",
                        "status": "completed"
                    }
                ]
            })))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        get(&mut client, &test_out(), "abc123").await.unwrap();
    }

    #[tokio::test]
    async fn recordings_control_sends_the_in_meeting_event() {
        for action in ["start", "stop", "pause", "resume"] {
            let server = MockServer::start().await;
            Mock::given(method("PATCH"))
                .and(path("/v2/live_meetings/999888777/events"))
                .and(body_json(
                    serde_json::json!({"method": format!("recording.{action}")}),
                ))
                .respond_with(ResponseTemplate::new(202))
                .mount(&server)
                .await;

            let mut client = ZoomClient::new_for_test(
                format!("{}/v2", server.uri()),
                server.uri(),
                "tok".into(),
            );
            control(&mut client, &test_out(), 999888777, action)
                .await
                .unwrap();
        }
    }

    #[tokio::test]
    async fn recordings_control_of_a_meeting_that_is_not_live_is_not_found() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/v2/live_meetings/111/events"))
            .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({
                "code": 3001,
                "message": "Meeting 111 is not found or has expired."
            })))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        let err = control(&mut client, &test_out(), 111, "start")
            .await
            .unwrap_err();
        assert!(
            matches!(&err, ApiError::NotFound(m) if m.contains("has expired")),
            "{err:?}"
        );
    }

    #[tokio::test]
    async fn recordings_delete_moves_to_trash_by_default() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/v2/meetings/abc123/recordings"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        delete(&mut client, &test_out(), "abc123", true, true)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn recordings_delete_permanent_on_no_trash() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/v2/meetings/abc123/recordings"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        delete(&mut client, &test_out(), "abc123", false, true)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn recordings_delete_without_yes_returns_confirmation_required() {
        let server = MockServer::start().await;
        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        let err = delete(&mut client, &test_out(), "abc123", true, false)
            .await
            .unwrap_err();
        assert!(
            matches!(err, ApiError::ConfirmationRequired(_)),
            "deleting without --yes must return ConfirmationRequired"
        );
    }

    #[tokio::test]
    async fn recordings_delete_not_found_propagates() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/v2/meetings/nope/recordings"))
            .respond_with(ResponseTemplate::new(404).set_body_string("Meeting not found"))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        let err = delete(&mut client, &test_out(), "nope", true, true)
            .await
            .unwrap_err();
        assert!(matches!(err, ApiError::NotFound(_)));
    }

    #[tokio::test]
    async fn recordings_transcript_downloads_vtt_file() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/v2/meetings/mtg-abc/recordings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": 111222333,
                "topic": "Team Sync",
                "start_time": "2026-04-01T10:00:00Z",
                "duration": 30,
                "recording_files": [
                    {
                        "id": "rf-tr-001",
                        "file_type": "TRANSCRIPT",
                        "file_extension": "VTT",
                        "recording_type": "audio_transcript",
                        "download_url": format!("{}/download/test-transcript.vtt", server.uri()),
                        "status": "completed"
                    }
                ]
            })))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/download/test-transcript.vtt"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string("WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nHello world\n"),
            )
            .mount(&server)
            .await;

        let tmp = tempfile::tempdir().unwrap();
        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        transcript(
            &mut client,
            &test_out(),
            "mtg-abc",
            tmp.path().to_str().unwrap(),
        )
        .await
        .unwrap();

        // Verify the file was written to disk
        let dest = tmp.path().join("mtg-abc_audio_transcript.vtt");
        assert!(dest.exists(), "transcript file must be written to disk");
    }

    #[tokio::test]
    async fn recordings_get_not_found_propagates() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v2/meetings/nope/recordings"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        let err = get(&mut client, &test_out(), "nope").await.unwrap_err();
        assert!(matches!(err, ApiError::NotFound(_)));
    }

    /// Serve a meeting whose files are `(file_type, recording_type, start, content)`.
    async fn serve(server: &MockServer, files: &[(&str, &str, &str, &str)]) -> ZoomClient {
        server.reset().await;
        let listed: Vec<_> = files
            .iter()
            .enumerate()
            .map(|(i, (file_type, recording_type, start, _))| {
                serde_json::json!({
                    "id": format!("rf-{i}"),
                    "file_type": file_type,
                    "file_extension": if *file_type == "MP4" { "MP4" } else { "VTT" },
                    "recording_type": recording_type,
                    "recording_start": start,
                    "download_url": format!("{}/download/{i}", server.uri()),
                })
            })
            .collect();
        Mock::given(method("GET"))
            .and(path("/v2/meetings/555/recordings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": 555,
                "topic": "Sync",
                "start_time": "2026-04-01T10:00:00Z",
                "recording_files": listed
            })))
            .mount(server)
            .await;
        for (i, (.., content)) in files.iter().enumerate() {
            Mock::given(method("GET"))
                .and(path(format!("/download/{i}")))
                .respond_with(ResponseTemplate::new(200).set_body_string(*content))
                .mount(server)
                .await;
        }
        ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into())
    }

    /// Every file in `dir` with its content, by name.
    fn saved(dir: &std::path::Path) -> Vec<(String, String)> {
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (
                    entry.file_name().into_string().unwrap(),
                    std::fs::read_to_string(entry.path()).unwrap(),
                )
            })
            .collect();
        files.sort();
        files
    }

    fn files(expected: &[(&str, &str)]) -> Vec<(String, String)> {
        expected
            .iter()
            .map(|(name, content)| (name.to_string(), content.to_string()))
            .collect()
    }

    // A recording that was stopped and started again has one file of each type
    // per segment.
    const EARLY: &str = "2026-04-01T10:00:05Z";
    const LATE: &str = "2026-04-01T10:30:00Z";

    #[tokio::test]
    async fn download_keeps_every_segment_of_a_restarted_recording() {
        let server = MockServer::start().await;
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_str().unwrap();
        let view = "active_speaker";
        // Listed late segment first: names follow the start time, not the order.
        let listed = [("MP4", view, LATE, "second"), ("MP4", view, EARLY, "first")];

        for _ in 0..2 {
            let mut client = serve(&server, &listed).await;
            download(&mut client, &test_out(), "555", dir)
                .await
                .unwrap();

            assert_eq!(
                saved(tmp.path()),
                files(&[
                    ("sync_2026-04-01_10-00-00Z_active_speaker.mp4", "first"),
                    (
                        "sync_2026-04-01_10-00-00Z_active_speaker_2026-04-01_10-30-00z.mp4",
                        "second"
                    ),
                ])
            );
        }
    }

    #[tokio::test]
    async fn download_keeps_files_that_start_at_the_same_time() {
        let server = MockServer::start().await;
        let tmp = tempfile::tempdir().unwrap();
        let listed = [
            ("MP4", "gallery_view", EARLY, "one"),
            ("MP4", "gallery_view", EARLY, "two"),
            ("MP4", "gallery_view", EARLY, "three"),
        ];
        let mut client = serve(&server, &listed).await;

        download(
            &mut client,
            &test_out(),
            "555",
            tmp.path().to_str().unwrap(),
        )
        .await
        .unwrap();

        let contents: std::collections::BTreeSet<_> =
            saved(tmp.path()).into_iter().map(|(_, c)| c).collect();
        assert_eq!(contents.len(), 3, "{:?}", saved(tmp.path()));
    }

    #[tokio::test]
    async fn transcript_keeps_every_segment_and_every_occurrence() {
        let server = MockServer::start().await;
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_str().unwrap();
        let kind = "audio_transcript";
        let first_week = [
            ("TRANSCRIPT", kind, EARLY, "week 1, part 1"),
            ("TRANSCRIPT", kind, LATE, "week 1, part 2"),
        ];
        // A recurring meeting keeps its ID, so the next one asks for the same names.
        let next = "2026-04-08T10:00:05Z";
        let second_week = [("TRANSCRIPT", kind, next, "week 2")];

        for listed in [&first_week[..], &second_week, &second_week, &first_week] {
            let mut client = serve(&server, listed).await;
            transcript(&mut client, &test_out(), "555", dir)
                .await
                .unwrap();
        }

        assert_eq!(
            saved(tmp.path()),
            files(&[
                ("555_audio_transcript.vtt", "week 1, part 1"),
                (
                    "555_audio_transcript_2026-04-01_10-30-00z.vtt",
                    "week 1, part 2"
                ),
                ("555_audio_transcript_2026-04-08_10-00-05z.vtt", "week 2"),
            ])
        );
    }

    /// Serve a meeting with one file per `(file_type, file_extension)`.
    async fn serve_extensions(server: &MockServer, kinds: &[(&str, Option<&str>)]) -> ZoomClient {
        let listed: Vec<_> = kinds
            .iter()
            .enumerate()
            .map(|(i, (file_type, extension))| {
                let mut file = serde_json::json!({
                    "file_type": file_type,
                    "recording_type": format!("r{i}"),
                    "download_url": format!("{}/download/{i}", server.uri()),
                });
                if let Some(extension) = extension {
                    file["file_extension"] = (*extension).into();
                }
                file
            })
            .collect();
        Mock::given(method("GET"))
            .and(path("/v2/meetings/555/recordings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": 555,
                "topic": "Sync",
                "start_time": "2026-04-01T10:00:00Z",
                "recording_files": listed
            })))
            .mount(server)
            .await;
        for i in 0..kinds.len() {
            Mock::given(method("GET"))
                .and(path(format!("/download/{i}")))
                .respond_with(ResponseTemplate::new(200).set_body_string("content"))
                .mount(server)
                .await;
        }
        ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into())
    }

    fn extensions(dir: &std::path::Path) -> Vec<String> {
        saved(dir)
            .into_iter()
            .map(|(name, _)| name.rsplit_once('.').expect("extension").1.to_string())
            .collect()
    }

    #[tokio::test]
    async fn download_names_files_with_the_extension_zoom_reports() {
        let server = MockServer::start().await;
        let tmp = tempfile::tempdir().unwrap();
        let mut client = serve_extensions(
            &server,
            &[
                ("CC", Some("VTT")),
                ("CSV", Some("CSV")),
                ("SUMMARY", Some("JSON")),
                // Without a reported extension the file type decides.
                ("CC", None),
                ("CSV", None),
                ("MP4", None),
                // An extension that is not a plain word is not used.
                ("M4A", Some("../x")),
                ("TIMELINE", Some("")),
                ("NEW_KIND", None),
            ],
        )
        .await;

        download(
            &mut client,
            &test_out(),
            "555",
            tmp.path().to_str().unwrap(),
        )
        .await
        .unwrap();

        assert_eq!(
            extensions(tmp.path()),
            [
                "vtt", "csv", "json", "vtt", "csv", "mp4", "m4a", "json", "bin"
            ]
        );
    }

    #[tokio::test]
    async fn transcript_names_files_the_same_way() {
        let server = MockServer::start().await;
        let tmp = tempfile::tempdir().unwrap();
        let mut client =
            serve_extensions(&server, &[("TRANSCRIPT", None), ("CHAT", Some("../x"))]).await;

        transcript(
            &mut client,
            &test_out(),
            "555",
            tmp.path().to_str().unwrap(),
        )
        .await
        .unwrap();

        assert_eq!(extensions(tmp.path()), ["vtt", "txt"]);
    }

    /// Serve a meeting whose latest occurrence is `uuid`: its recording as given,
    /// and `transcript` as what Zoom keeps with the meeting itself. The file at
    /// `/download/kept` names the occurrence.
    async fn serve_meeting(
        server: &MockServer,
        (meeting_id, uuid): (&str, &str),
        recording: ResponseTemplate,
        transcript: serde_json::Value,
    ) -> ZoomClient {
        let instances = serde_json::json!({
            "meetings": [{"uuid": uuid, "start_time": "2026-04-01T10:00:00Z"}]
        });
        for (endpoint, response) in [
            (format!("meetings/{meeting_id}/recordings"), recording),
            (
                format!("past_meetings/{meeting_id}/instances"),
                ResponseTemplate::new(200).set_body_json(instances),
            ),
            (
                format!("meetings/{uuid}/transcript"),
                ResponseTemplate::new(200).set_body_json(transcript),
            ),
        ] {
            Mock::given(method("GET"))
                .and(path(format!("/v2/{endpoint}")))
                .respond_with(response)
                .mount(server)
                .await;
        }
        Mock::given(method("GET"))
            .and(path("/download/kept"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_string(format!("WEBVTT {uuid}")))
            .mount(server)
            .await;
        ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into())
    }

    fn no_recording() -> ResponseTemplate {
        ResponseTemplate::new(404).set_body_json(serde_json::json!({
            "code": 3301,
            "message": "There is no recording for this meeting."
        }))
    }

    fn recording_of(file_type: &str, url: &str) -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": 555,
            "topic": "Sync",
            "start_time": "2026-04-01T10:00:00Z",
            "recording_files": [{"file_type": file_type, "download_url": url}]
        }))
    }

    fn kept_transcript(server: &MockServer, created: &str) -> serde_json::Value {
        serde_json::json!({
            "can_download": true,
            "download_url": format!("{}/download/kept", server.uri()),
            "transcript_created_time": created
        })
    }

    #[tokio::test]
    async fn transcript_falls_back_to_the_one_kept_with_the_meeting() {
        for recording in [
            no_recording(),
            recording_of("MP4", "http://192.0.2.1/video"),
        ] {
            let server = MockServer::start().await;
            let tmp = tempfile::tempdir().unwrap();
            let kept = kept_transcript(&server, "2026-04-01T11:00:00Z");
            let mut client = serve_meeting(&server, ("abc==", "abc=="), recording, kept).await;

            let dir = tmp.path().to_str().unwrap();
            transcript(&mut client, &test_out(), "abc==", dir)
                .await
                .unwrap();
            assert_eq!(
                saved(tmp.path()),
                files(&[("abc___audio_transcript.vtt", "WEBVTT abc==")])
            );
        }
    }

    #[tokio::test]
    async fn transcript_of_a_later_occurrence_does_not_replace_the_earlier_one() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_str().unwrap();
        for (uuid, created) in [
            ("week1==", "2026-04-01T11:00:00Z"),
            ("week2==", "2026-04-08T11:00:00Z"),
        ] {
            let server = MockServer::start().await;
            let kept = kept_transcript(&server, created);
            let mut client = serve_meeting(&server, ("555", uuid), no_recording(), kept).await;
            transcript(&mut client, &test_out(), "555", dir)
                .await
                .unwrap();
        }
        assert_eq!(
            saved(tmp.path()),
            files(&[
                ("555_audio_transcript.vtt", "WEBVTT week1=="),
                (
                    "555_audio_transcript_2026-04-08_11-00-00z.vtt",
                    "WEBVTT week2=="
                ),
            ])
        );
    }

    #[tokio::test]
    async fn transcript_of_a_recording_with_only_chat_is_the_chat() {
        let server = MockServer::start().await;
        let tmp = tempfile::tempdir().unwrap();
        let recording = recording_of("CHAT", &format!("{}/download/kept", server.uri()));
        let kept = kept_transcript(&server, "2026-04-01T11:00:00Z");
        let mut client = serve_meeting(&server, ("abc==", "abc=="), recording, kept).await;

        let dir = tmp.path().to_str().unwrap();
        transcript(&mut client, &test_out(), "abc==", dir)
            .await
            .unwrap();
        assert_eq!(
            saved(tmp.path()),
            files(&[("abc___chat.txt", "WEBVTT abc==")])
        );
    }

    #[tokio::test]
    async fn transcript_that_cannot_be_downloaded_says_why() {
        for (reason, kind, expected) in [
            ("NOT_READY", "not_ready", "still processing"),
            ("DELETED_OR_TRASHED", "not_found", "deleted"),
            ("NO_TRANSCRIPT_DATA", "not_found", "no transcript"),
            ("UNSUPPORTED", "not_found", "does not offer"),
        ] {
            for with_url in [false, true] {
                let server = MockServer::start().await;
                let tmp = tempfile::tempdir().unwrap();
                let url = with_url.then(|| format!("{}/download/kept", server.uri()));
                let refused = serde_json::json!({
                    "can_download": false,
                    "download_url": url,
                    "download_restriction_reason": reason
                });
                let mut client =
                    serve_meeting(&server, ("abc==", "abc=="), no_recording(), refused).await;

                let dir = tmp.path().to_str().unwrap();
                let err = transcript(&mut client, &test_out(), "abc==", dir)
                    .await
                    .unwrap_err();
                assert_eq!(err.kind(), kind, "{reason}");
                assert!(err.to_string().contains(expected), "{reason}: {err}");
                assert!(saved(tmp.path()).is_empty());
            }
        }
    }

    #[tokio::test]
    async fn transcript_does_not_hide_a_failed_recording_lookup() {
        let server = MockServer::start().await;
        let tmp = tempfile::tempdir().unwrap();
        let failed = ResponseTemplate::new(400).set_body_json(serde_json::json!({
            "code": 4711,
            "message": "Invalid access token, does not contain scopes:[x]."
        }));
        let kept = kept_transcript(&server, "2026-04-01T11:00:00Z");
        let mut client = serve_meeting(&server, ("abc==", "abc=="), failed, kept).await;

        let dir = tmp.path().to_str().unwrap();
        let err = transcript(&mut client, &test_out(), "abc==", dir)
            .await
            .unwrap_err();
        assert!(matches!(err, ApiError::Api { status: 400, .. }), "{err:?}");
        assert!(saved(tmp.path()).is_empty());
    }
}
