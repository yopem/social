use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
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
}

pub async fn index(
    session: Session,
    Params(workspace_id): Params<String>,
    Query(query): Query<CalendarQuery>,
    request: Request,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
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
    let slots = PostingSlot::query()
        .filter(PostingSlot::workspace_id.eq(workspace.id.clone()) & PostingSlot::status.eq("active"))
        .order_by(PostingSlot::time.asc())
        .order_by(PostingSlot::id.asc())
        .get()
        .await?;
    let workspace_id = &workspace.id;
    let last = first.last_of_month();
    let mut planned = db::query!("SELECT id, substr(body, 1, 200) AS body, planned_date FROM posts WHERE workspace_id = {workspace_id} AND status = 'draft' AND planned_date BETWEEN {first} AND {last} ORDER BY planned_date, id LIMIT 201")
        .select_as::<PlannedDraft>().await?;
    let has_more_planned_drafts = planned.len() > 200;
    planned.truncate(200);
    let first_weekday = first.weekday().to_sunday_zero_offset();
    let days: Vec<_> = (1..=first.days_in_month())
        .map(|day| {
            let weekday = (first_weekday + day - 1) % 7;
            let times: Vec<_> = slots
                .iter()
                .filter(|slot| slot.weekday == i64::from(weekday))
                .map(|slot| &slot.time)
                .collect();
            let date = format!("{month}-{day:02}");
            let planned_drafts: Vec<_> = planned
                .iter()
                .filter(|post| post.planned_date.day() == day)
                .map(|post| json!({"id": post.id, "body": post.body}))
                .collect();
            json!({"date": date, "times": times, "plannedDrafts": planned_drafts})
        })
        .collect();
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

fn invalid_month() -> laravel::Error {
    InvalidInput::new()
        .with("month", "Enter a month in YYYY-MM format.")
        .into()
}
