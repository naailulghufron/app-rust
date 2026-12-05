use laravel::model::{create, model};
use laravel::time::Timestamp;

const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;
const WEEK: i64 = 7 * DAY;
/// 1970-01-01, the Unix epoch, was a Thursday.
const EPOCH_WEEKDAY: i64 = 4;

/// The single row that configures automatic backups. Times are UTC.
#[model]
pub struct BackupSchedule {
    pub id: u64,
    #[default]
    pub enabled: bool,
    #[default]
    pub frequency: String,
    #[default]
    pub hour: i16,
    #[default]
    pub minute: i16,
    /// 0 = Sunday … 6 = Saturday, used by weekly schedules.
    #[default]
    pub weekday: i16,
    #[default]
    pub keep: i32,
    pub last_run_at: Option<Timestamp>,
    pub last_status: Option<String>,
    pub last_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl BackupSchedule {
    pub async fn current() -> laravel::Result<BackupSchedule> {
        match BackupSchedule::query().order_by(BackupSchedule::id).first().await? {
            Some(schedule) => Ok(schedule),
            None => create!(BackupSchedule {}).await,
        }
    }

    /// Whether a scheduled slot has passed since the last run and since the schedule was last saved.
    pub fn is_due(&self, now: Timestamp) -> bool {
        let since = self.last_run_at.unwrap_or(self.updated_at).max(self.updated_at);

        self.enabled && self.cadence().latest_slot(now.as_second()) > since.as_second()
    }

    pub fn next_run(&self, now: Timestamp) -> Option<Timestamp> {
        self.enabled.then(|| self.cadence().next_run(now)).flatten()
    }

    fn cadence(&self) -> Cadence<'_> {
        Cadence {
            frequency: &self.frequency,
            hour: self.hour,
            minute: self.minute,
            weekday: self.weekday,
        }
    }
}

struct Cadence<'a> {
    frequency: &'a str,
    hour: i16,
    minute: i16,
    weekday: i16,
}

impl Cadence<'_> {
    fn next_run(&self, now: Timestamp) -> Option<Timestamp> {
        Timestamp::from_second(self.latest_slot(now.as_second()) + self.period()).ok()
    }

    fn period(&self) -> i64 {
        match self.frequency {
            "hourly" => HOUR,
            "weekly" => WEEK,
            _ => DAY,
        }
    }

    /// The most recent scheduled moment at or before `now`, in Unix seconds.
    fn latest_slot(&self, now: i64) -> i64 {
        let minute = i64::from(self.minute) * 60;
        let offset = match self.frequency {
            "hourly" => minute,
            "weekly" => {
                (i64::from(self.weekday) - EPOCH_WEEKDAY).rem_euclid(7) * DAY + i64::from(self.hour) * HOUR + minute
            }
            _ => i64::from(self.hour) * HOUR + minute,
        };
        let period = self.period();

        (now - offset).div_euclid(period) * period + offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    fn next(frequency: &str, hour: i16, minute: i16, weekday: i16, now: &str) -> Timestamp {
        Cadence {
            frequency,
            hour,
            minute,
            weekday,
        }
        .next_run(at(now))
        .unwrap()
    }

    #[test]
    fn daily_slots_fall_on_the_configured_time() {
        assert_eq!(
            next("daily", 1, 30, 0, "2026-12-06T00:00:00Z"),
            at("2026-12-06T01:30:00Z")
        );
        assert_eq!(
            next("daily", 1, 30, 0, "2026-12-06T01:30:00Z"),
            at("2026-12-07T01:30:00Z")
        );
    }

    #[test]
    fn hourly_slots_use_the_minute() {
        assert_eq!(
            next("hourly", 0, 15, 0, "2026-12-06T10:20:00Z"),
            at("2026-12-06T11:15:00Z")
        );
    }

    #[test]
    fn weekly_slots_land_on_the_weekday() {
        // 2026-12-06 is a Sunday; Monday = 1.
        assert_eq!(
            next("weekly", 8, 0, 1, "2026-12-06T12:00:00Z"),
            at("2026-12-07T08:00:00Z")
        );
        assert_eq!(
            next("weekly", 8, 0, 1, "2026-12-07T09:00:00Z"),
            at("2026-12-14T08:00:00Z")
        );
    }

    #[test]
    fn the_latest_slot_is_never_in_the_future() {
        let daily = Cadence {
            frequency: "daily",
            hour: 1,
            minute: 0,
            weekday: 0,
        };

        assert_eq!(
            daily.latest_slot(at("2026-12-06T00:59:00Z").as_second()),
            at("2026-12-05T01:00:00Z").as_second()
        );
        assert_eq!(
            daily.latest_slot(at("2026-12-06T01:00:00Z").as_second()),
            at("2026-12-06T01:00:00Z").as_second()
        );
    }
}
