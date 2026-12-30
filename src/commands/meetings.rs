use crate::api::types::{CreateMeetingRequest, UpdateMeetingRequest};
use crate::api::{ApiError, ZoomClient};
use crate::output::{self, OutputConfig};

/// Returns `true` when `s` looks like a datetime without timezone information.
///
/// A naive datetime has a `T` separator but no `Z`, `+`, or `-` after it
/// (negative offsets like `-05:00` always appear after the time portion, not
/// in the date part). Date-only strings (e.g. `"2026-04-01"`) return `false`
/// because they have no time component to carry timezone ambiguity.
fn is_naive_datetime(s: &str) -> bool {
    let Some(t_pos) = s.find('T') else {
        return false;
    };
    let time_part = &s[t_pos..];
    !time_part.ends_with('Z') && !time_part.contains('+') && !time_part.contains('-')
}

fn warn_naive_start(start: &str) {
    if is_naive_datetime(start) {
        eprintln!(
            "Warning: --start '{start}' has no timezone offset. Zoom will interpret it as UTC. \
             Append 'Z' for UTC or a UTC offset (e.g. +02:00) to be explicit."
        );
    }
}

pub async fn list(
    client: &mut ZoomClient,
    out: &OutputConfig,
    user: &str,
    meeting_type: Option<&str>,
    limit: Option<u32>,
    offset: Option<u32>,
    fields: Option<&[String]>,
) -> Result<(), ApiError> {
    let result = client.list_meetings(user, meeting_type).await?;

    if out.json {
        let mut items: Vec<serde_json::Value> = result
            .meetings
            .iter()
            .map(|m| serde_json::to_value(m).expect("serialize"))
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
        if result.meetings.is_empty() {
            out.print_message("No meetings found.");
            return Ok(());
        }
        let rows: Vec<Vec<String>> = result
            .meetings
            .iter()
            .map(|m| {
                vec![
                    m.id.to_string(),
                    m.topic.clone(),
                    m.start_time
                        .as_deref()
                        .map(output::format_timestamp)
                        .unwrap_or_else(|| "-".into()),
                    m.duration
                        .map(|d| format!("{d} min"))
                        .unwrap_or_else(|| "-".into()),
                ]
            })
            .collect();
        out.print_data(&output::table(
            &["ID", "TOPIC", "START TIME", "DURATION"],
            &rows,
        ));
        if let Some(total) = result.total_records {
            out.print_message(&format!("{total} meeting(s) total"));
        }
    }
    Ok(())
}

pub async fn get(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: u64,
) -> Result<(), ApiError> {
    let meeting = client.get_meeting(meeting_id).await?;

    if out.json {
        out.print_data(&serde_json::to_string_pretty(&meeting).expect("serialize"));
    } else {
        let join_url = meeting.join_url.clone().unwrap_or_else(|| "-".into());
        out.print_data(&output::kv_block(&[
            ("id", meeting.id.to_string()),
            ("topic", meeting.topic.clone()),
            (
                "start_time",
                meeting
                    .start_time
                    .as_deref()
                    .map(output::format_timestamp)
                    .unwrap_or_else(|| "-".into()),
            ),
            (
                "duration",
                meeting
                    .duration
                    .map(|d| format!("{d} min"))
                    .unwrap_or_else(|| "-".into()),
            ),
            (
                "status",
                meeting.status.clone().unwrap_or_else(|| "-".into()),
            ),
            ("join_url", output::hyperlink(&join_url)),
        ]));
    }
    Ok(())
}

pub async fn create(
    client: &mut ZoomClient,
    out: &OutputConfig,
    topic: String,
    duration: Option<u32>,
    start: Option<String>,
    password: Option<String>,
) -> Result<(), ApiError> {
    if let Some(s) = &start {
        warn_naive_start(s);
    }
    let meeting_type = if start.is_some() { 2 } else { 1 };
    let req = CreateMeetingRequest {
        topic,
        start_time: start,
        duration,
        password,
        meeting_type,
    };
    let meeting = client.create_meeting("me", req).await?;

    if out.json {
        out.print_data(&serde_json::to_string_pretty(&meeting).expect("serialize"));
    } else {
        let join_url = meeting.join_url.clone().unwrap_or_else(|| "-".into());
        out.print_result(
            &serde_json::json!({}),
            &format!(
                "Meeting created: {} (ID: {})\nJoin URL: {}",
                meeting.topic,
                meeting.id,
                output::hyperlink(&join_url)
            ),
        );
    }
    Ok(())
}

pub async fn update(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: u64,
    topic: Option<String>,
    duration: Option<u32>,
    start: Option<String>,
) -> Result<(), ApiError> {
    if let Some(s) = &start {
        warn_naive_start(s);
    }
    let req = UpdateMeetingRequest {
        topic,
        duration,
        start_time: start,
    };
    client.update_meeting(meeting_id, req).await?;

    out.print_result(
        &serde_json::json!({"updated": true, "id": meeting_id}),
        &format!("Meeting {meeting_id} updated."),
    );
    Ok(())
}

pub async fn delete(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: u64,
    yes: bool,
) -> Result<(), ApiError> {
    if !yes {
        return Err(ApiError::ConfirmationRequired(
            "Deleting a meeting is irreversible. Pass --yes to confirm.".into(),
        ));
    }
    client.delete_meeting(meeting_id).await?;

    out.print_result(
        &serde_json::json!({"deleted": true, "id": meeting_id}),
        &format!("Meeting {meeting_id} deleted."),
    );
    Ok(())
}

pub async fn end(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: u64,
) -> Result<(), ApiError> {
    client.end_meeting(meeting_id).await?;
    out.print_result(
        &serde_json::json!({"ended": true, "id": meeting_id}),
        &format!("Meeting {meeting_id} ended."),
    );
    Ok(())
}

pub async fn participants(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: &str,
) -> Result<(), ApiError> {
    let result = client.list_past_meeting_participants(meeting_id).await?;

    if out.json {
        out.print_data(&serde_json::to_string_pretty(&result).expect("serialize"));
    } else {
        if result.participants.is_empty() {
            out.print_message("No participants found.");
            return Ok(());
        }
        let rows: Vec<Vec<String>> = result
            .participants
            .iter()
            .map(|p| {
                vec![
                    p.name.clone().unwrap_or_default(),
                    p.user_email.clone().unwrap_or_else(|| "-".into()),
                    p.join_time
                        .as_deref()
                        .map(output::format_timestamp)
                        .unwrap_or_else(|| "-".into()),
                    p.leave_time
                        .as_deref()
                        .map(output::format_timestamp)
                        .unwrap_or_else(|| "-".into()),
                    p.duration
                        .map(|s| format!("{} min", s / 60))
                        .unwrap_or_else(|| "-".into()),
                ]
            })
            .collect();
        out.print_data(&output::table(
            &["NAME", "EMAIL", "JOIN TIME", "LEAVE TIME", "DURATION"],
            &rows,
        ));
        if let Some(total) = result.total_records {
            out.print_message(&format!("{total} participant(s) total"));
        }
    }
    Ok(())
}

pub async fn invite(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: u64,
) -> Result<(), ApiError> {
    let inv = client.get_meeting_invitation(meeting_id).await?;
    if out.json {
        out.print_data(&serde_json::to_string_pretty(&inv).expect("serialize"));
    } else {
        out.print_data(&inv.invitation);
    }
    Ok(())
}

pub async fn summary(
    client: &mut ZoomClient,
    out: &OutputConfig,
    meeting_id: &str,
) -> Result<(), ApiError> {
    let summary = client.get_meeting_summary(meeting_id).await?;
    let content = summary
        .summary_content
        .as_deref()
        .filter(|content| !content.trim().is_empty())
        .ok_or_else(|| {
            ApiError::NotFound(format!("The summary of meeting {meeting_id} has no text."))
        })?;

    if out.json {
        out.print_data(&serde_json::to_string_pretty(&summary).expect("serialize"));
    } else {
        // A numeric ID selects the latest occurrence, so say which one this is.
        out.print_message(&format!(
            "{}, {}",
            summary.meeting_topic.as_deref().unwrap_or("-"),
            summary
                .meeting_start_time
                .as_deref()
                .map(output::format_timestamp)
                .unwrap_or_else(|| "-".into()),
        ));
        out.print_data(content);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::ZoomClient;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn test_out() -> OutputConfig {
        OutputConfig::for_test()
    }

    #[test]
    fn is_naive_datetime_identifies_naive_strings() {
        assert!(
            is_naive_datetime("2026-04-01T09:00:00"),
            "no timezone = naive"
        );
        assert!(
            is_naive_datetime("2026-04-01T09:00:00.000"),
            "fractional seconds, no tz = naive"
        );
    }

    #[test]
    fn is_naive_datetime_accepts_tz_aware_strings() {
        assert!(
            !is_naive_datetime("2026-04-01T09:00:00Z"),
            "Z suffix = tz-aware"
        );
        assert!(
            !is_naive_datetime("2026-04-01T09:00:00+05:30"),
            "positive offset = tz-aware"
        );
        assert!(
            !is_naive_datetime("2026-04-01T09:00:00-05:00"),
            "negative offset = tz-aware"
        );
    }

    #[test]
    fn is_naive_datetime_returns_false_for_date_only() {
        assert!(
            !is_naive_datetime("2026-04-01"),
            "date-only has no time component"
        );
        assert!(!is_naive_datetime(""), "empty string");
    }

    #[tokio::test]
    async fn meetings_list_empty_is_ok() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v2/users/me/meetings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "meetings": [], "total_records": 0
            })))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        list(&mut client, &test_out(), "me", None, None, None, None)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn meetings_create_returns_meeting() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v2/users/me/meetings"))
            .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
                "id": 123456789,
                "topic": "New Meeting",
                "join_url": "https://zoom.us/j/123456789",
                "start_url": "https://zoom.us/s/123456789"
            })))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        create(
            &mut client,
            &test_out(),
            "New Meeting".into(),
            Some(30),
            None,
            None,
        )
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn meetings_delete_without_yes_returns_confirmation_required() {
        let server = MockServer::start().await;
        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        let err = delete(&mut client, &test_out(), 111222333, false)
            .await
            .unwrap_err();
        assert!(
            matches!(err, ApiError::ConfirmationRequired(_)),
            "deleting without --yes must return ConfirmationRequired"
        );
    }

    #[tokio::test]
    async fn meetings_delete_succeeds_on_204() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/v2/meetings/111222333"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        delete(&mut client, &test_out(), 111222333, true)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn meetings_get_not_found_propagates() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v2/meetings/999"))
            .respond_with(ResponseTemplate::new(404).set_body_string("not found"))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        let err = get(&mut client, &test_out(), 999).await.unwrap_err();
        assert!(matches!(err, ApiError::NotFound(_)));
    }

    #[tokio::test]
    async fn meetings_update_sends_patch_and_returns_ok() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/v2/meetings/123"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        update(
            &mut client,
            &test_out(),
            123,
            Some("Updated".into()),
            None,
            None,
        )
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn meetings_end_sends_put_and_returns_ok() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/v2/meetings/555666777/status"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;
        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        end(&mut client, &test_out(), 555666777).await.unwrap();
    }

    #[tokio::test]
    async fn meetings_invite_returns_invitation_text() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v2/meetings/123456789/invitation"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "invitation": "Join Zoom Meeting\nhttps://zoom.us/j/123456789"
            })))
            .mount(&server)
            .await;

        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        invite(&mut client, &test_out(), 123456789).await.unwrap();
    }

    #[tokio::test]
    async fn meetings_participants_returns_table_data() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v2/past_meetings/abc123/participants"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "participants": [
                    {
                        "name": "Alice",
                        "user_email": "alice@example.com",
                        "join_time": "2026-04-01T10:00:00Z",
                        "leave_time": "2026-04-01T10:45:00Z",
                        "duration": 2700
                    }
                ],
                "total_records": 1
            })))
            .mount(&server)
            .await;
        let mut client =
            ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into());
        participants(&mut client, &test_out(), "abc123")
            .await
            .unwrap();
    }

    async fn serve_summary(server: &MockServer, body: serde_json::Value) -> ZoomClient {
        Mock::given(method("GET"))
            .and(path("/v2/meetings/abc==/meeting_summary"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(server)
            .await;
        ZoomClient::new_for_test(format!("{}/v2", server.uri()), server.uri(), "tok".into())
    }

    #[tokio::test]
    async fn summary_prints_only_the_markdown_as_text() {
        let server = MockServer::start().await;
        let content = "## Key takeaways\n- Ship it.";
        let mut client = serve_summary(
            &server,
            serde_json::json!({
                "meeting_topic": "Sync",
                "meeting_start_time": "2026-04-01T10:00:00Z",
                "summary_content": content
            }),
        )
        .await;

        let (out, printed) = OutputConfig::capturing();
        summary(&mut client, &out, "abc==").await.unwrap();
        assert_eq!(*printed.lock().unwrap(), [content]);
    }

    #[tokio::test]
    async fn summary_json_has_every_described_field() {
        let server = MockServer::start().await;
        let body = serde_json::json!({
            "meeting_id": 97763643886u64,
            "meeting_uuid": "abc==",
            "meeting_topic": "Sync",
            "meeting_host_email": "host@example.com",
            "meeting_start_time": "2026-04-01T10:00:00Z",
            "meeting_end_time": "2026-04-01T10:45:00Z",
            "summary_title": "Meeting summary for Sync",
            "summary_content": "## Key takeaways",
            "summary_created_time": "2026-04-01T10:50:00Z",
            "summary_last_modified_time": "2026-04-01T10:55:00Z",
            "summary_doc_url": "https://docs.example.com/doc/1"
        });
        let mut client = serve_summary(&server, body.clone()).await;

        let (out, printed) = OutputConfig::capturing_json();
        summary(&mut client, &out, "abc==").await.unwrap();
        let printed: serde_json::Value =
            serde_json::from_str(&printed.lock().unwrap().join("")).unwrap();
        assert_eq!(printed, body);
    }

    #[tokio::test]
    async fn summary_without_text_is_not_found() {
        for body in [
            serde_json::json!({"meeting_topic": "Sync"}),
            serde_json::json!({"meeting_topic": "Sync", "summary_content": " \n"}),
        ] {
            let server = MockServer::start().await;
            let mut client = serve_summary(&server, body).await;
            let (out, printed) = OutputConfig::capturing_json();
            let err = summary(&mut client, &out, "abc==").await.unwrap_err();
            assert!(matches!(err, ApiError::NotFound(_)), "{err:?}");
            assert!(printed.lock().unwrap().is_empty());
        }
    }
}
