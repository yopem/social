use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::{Span, civil::Date};
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::http::handlers::workspaces::owned_workspace;
use crate::models::posting_slot::PostingSlot;

#[derive(db::FromRow)]
struct PlannedDraft {
    id: String,
    body: String,
    planned_date: Date,
}

#[laravel::query]
pub struct CalendarQuery {
    pub month: Option<String>,
    pub week: Option<String>,
}

pub async fn index(
    session: Session,
    Params(workspace_id): Params<String>,
    Query(query): Query<CalendarQuery>,
    request: Request,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let raw_weeks: Vec<String> = request.full_url().split_once('?').map_or_else(Vec::new, |(_, query)| {
        openidconnect::url::form_urlencoded::parse(query.as_bytes())
            .filter(|(key, _)| key == "week")
            .map(|(_, value)| value.into_owned())
            .collect()
    });
    if !raw_weeks.is_empty() {
        let has_month = request.full_url().split_once('?').is_some_and(|(_, query)| {
            openidconnect::url::form_urlencoded::parse(query.as_bytes()).any(|(key, _)| key == "month")
        });
        if raw_weeks.len() != 1 || Some(&raw_weeks[0]) != query.week.as_ref() || has_month {
            return Err(invalid_week());
        }
        return weekly_calendar(workspace, &raw_weeks[0]).await;
    }
    let raw_months: Vec<String> = request.full_url().split_once('?').map_or_else(Vec::new, |(_, query)| {
        openidconnect::url::form_urlencoded::parse(query.as_bytes())
            .filter(|(key, _)| key == "month")
            .map(|(_, value)| value.into_owned())
            .collect()
    });
    if raw_months.len() > 1 || raw_months.first().is_some_and(|raw| Some(raw) != query.month.as_ref()) {
        return Err(invalid_month());
    }
    let month = match query.month {
        Some(month) => month,
        None => {
            let now = laravel::now()
                .in_tz(&workspace.timezone)
                .map_err(|_| laravel::abort(500))?;
            format!("{:04}-{:02}", now.year(), now.month())
        }
    };
    let bytes = month.as_bytes();
    if bytes.len() != 7
        || bytes[4] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || byte.is_ascii_digit())
        || &bytes[..4] == b"0000"
    {
        return Err(invalid_month());
    }
    let first: Date = format!("{month}-01").parse().map_err(|_| invalid_month())?;
    let (days, has_more_planned_drafts) = calendar_days(&workspace.id, first, first.last_of_month()).await?;
    let first_weekday = first.weekday().to_sunday_zero_offset();
    let year = first.year();
    let number = first.month();
    let previous_month = if year == 1 && number == 1 {
        None
    } else if number == 1 {
        Some(format!("{:04}-12", year - 1))
    } else {
        Some(format!("{year:04}-{:02}", number - 1))
    };
    let next_month = if year == 9999 && number == 12 {
        None
    } else if number == 12 {
        Some(format!("{:04}-01", year + 1))
    } else {
        Some(format!("{year:04}-{:02}", number + 1))
    };
    Ok(inertia::render(
        "calendar",
        props! {
            workspace,
            month,
            days,
            "firstWeekday" => first_weekday,
            "hasMorePlannedDrafts" => has_more_planned_drafts,
            "previousMonth" => previous_month,
            "nextMonth" => next_month,
        },
    )
    .without_ssr()
    .encrypt_history(true)
    .with_header("cache-control", "no-store"))
}

async fn weekly_calendar(
    workspace: crate::models::workspace::Workspace,
    week: &str,
) -> laravel::Result<laravel::inertia::Page> {
    let bytes = week.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
        || &bytes[..4] == b"0000"
    {
        return Err(invalid_week());
    }
    let first: Date = week.parse().map_err(|_| invalid_week())?;
    if first.weekday().to_sunday_zero_offset() != 0 {
        return Err(invalid_week());
    }
    let last = first.checked_add(Span::new().days(6)).map_err(|_| invalid_week())?;
    let (days, has_more_planned_drafts) = calendar_days(&workspace.id, first, last).await?;
    let previous_week = first
        .checked_sub(Span::new().days(7))
        .ok()
        .filter(|date| date.year() >= 1)
        .map(|date| date.to_string());
    let next_week = first
        .checked_add(Span::new().days(13))
        .ok()
        .and_then(|_| first.checked_add(Span::new().days(7)).ok())
        .map(|date| date.to_string());
    Ok(inertia::render(
        "calendar",
        props! {
            workspace,
            "week" => week,
            days,
            "firstWeekday" => 0,
            "hasMorePlannedDrafts" => has_more_planned_drafts,
            "previousWeek" => previous_week,
            "nextWeek" => next_week,
        },
    )
    .without_ssr()
    .encrypt_history(true)
    .with_header("cache-control", "no-store"))
}

async fn calendar_days(workspace_id: &str, first: Date, last: Date) -> laravel::Result<(Vec<serde_json::Value>, bool)> {
    let slots = PostingSlot::query()
        .filter(PostingSlot::workspace_id.eq(workspace_id) & PostingSlot::status.eq("active"))
        .order_by(PostingSlot::time.asc())
        .order_by(PostingSlot::id.asc())
        .get()
        .await?;
    let mut planned = db::query!("SELECT id, substr(body, 1, 200) AS body, planned_date FROM posts WHERE workspace_id = {workspace_id} AND status = 'draft' AND planned_date BETWEEN {first} AND {last} ORDER BY planned_date, id LIMIT 201")
        .select_as::<PlannedDraft>().await?;
    let truncated = planned.len() > 200;
    planned.truncate(200);
    let days = first
        .series(Span::new().days(1))
        .take_while(|date| *date <= last)
        .map(|date| {
            let weekday = i64::from(date.weekday().to_sunday_zero_offset());
            let times: Vec<_> = slots
                .iter()
                .filter(|slot| slot.weekday == weekday)
                .map(|slot| &slot.time)
                .collect();
            let planned_drafts: Vec<_> = planned
                .iter()
                .filter(|post| post.planned_date == date)
                .map(|post| json!({"id": post.id, "body": post.body}))
                .collect();
            json!({"date": date.to_string(), "times": times, "plannedDrafts": planned_drafts})
        })
        .collect();
    Ok((days, truncated))
}

fn invalid_week() -> laravel::Error {
    InvalidInput::new()
        .with("week", "Enter a Sunday in YYYY-MM-DD format.")
        .into()
}

fn invalid_month() -> laravel::Error {
    InvalidInput::new()
        .with("month", "Enter a month in YYYY-MM format.")
        .into()
}
