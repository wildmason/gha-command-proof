use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::Serialize;

use crate::command::CommandRecord;
use crate::envfile::EnvFileAnalysis;

#[derive(Clone, Debug, Serialize)]
pub struct Receipt {
    pub schema_version: u8,
    pub tool: ToolReceipt,
    #[serde(with = "rfc3339_auto_si")]
    pub checked_at: Timestamp,
    pub mode: String,
    pub summary: Summary,
    pub checks: Vec<Check>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<CommandRecord>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub env_files: Vec<EnvFileAnalysis>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ToolReceipt {
    pub name: &'static str,
    pub version: &'static str,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Summary {
    pub passed: usize,
    pub warned: usize,
    pub failed: usize,
    pub skipped: usize,
}

impl Summary {
    pub fn from_checks(checks: &[Check]) -> Self {
        let mut summary = Self::default();
        for check in checks {
            match check.status {
                CheckStatus::Pass => summary.passed += 1,
                CheckStatus::Warn => summary.warned += 1,
                CheckStatus::Fail => summary.failed += 1,
                CheckStatus::Skip => summary.skipped += 1,
            }
        }
        summary
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Check {
    pub id: String,
    pub status: CheckStatus,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub details: BTreeMap<String, String>,
}

impl Check {
    pub fn pass(
        id: impl Into<String>,
        message: impl Into<String>,
        location: Option<Location>,
    ) -> Self {
        Self::new(id, CheckStatus::Pass, message, location)
    }

    pub fn warn(
        id: impl Into<String>,
        message: impl Into<String>,
        location: Option<Location>,
    ) -> Self {
        Self::new(id, CheckStatus::Warn, message, location)
    }

    pub fn fail(
        id: impl Into<String>,
        message: impl Into<String>,
        location: Option<Location>,
    ) -> Self {
        Self::new(id, CheckStatus::Fail, message, location)
    }

    pub fn skip(
        id: impl Into<String>,
        message: impl Into<String>,
        location: Option<Location>,
    ) -> Self {
        Self::new(id, CheckStatus::Skip, message, location)
    }

    pub fn with_detail(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.details.insert(key.into(), value.into());
        self
    }

    fn new(
        id: impl Into<String>,
        status: CheckStatus,
        message: impl Into<String>,
        location: Option<Location>,
    ) -> Self {
        Self {
            id: id.into(),
            status,
            message: message.into(),
            location,
            details: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
    Skip,
}

#[derive(Clone, Debug, Serialize)]
pub struct Location {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
}

impl Location {
    pub fn new(source: Option<String>, line: Option<usize>) -> Self {
        Self { source, line }
    }

    pub fn line(source: Option<&str>, line: usize) -> Self {
        Self {
            source: source.map(ToString::to_string),
            line: Some(line),
        }
    }
}

mod rfc3339_auto_si {
    use jiff::Timestamp;
    use jiff::fmt::temporal::DateTimePrinter;
    use serde::Serializer;

    /// Serialize `Timestamp` byte-for-byte like `chrono::DateTime<Utc>`:
    /// RFC 3339 UTC with `SecondsFormat::AutoSi` (0, 3, 6, or 9 fractional
    /// digits) and trailing `Z`.
    pub(crate) fn serialize<S>(timestamp: &Timestamp, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let nanos = timestamp.subsec_nanosecond().rem_euclid(1_000_000_000);
        let precision = if nanos == 0 {
            0
        } else if nanos % 1_000_000 == 0 {
            3
        } else if nanos % 1_000 == 0 {
            6
        } else {
            9
        };
        let formatted = DateTimePrinter::new()
            .precision(Some(precision))
            .timestamp_to_string(timestamp);
        serializer.serialize_str(&formatted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    /// Ground-truth vectors captured directly against `chrono::DateTime<Utc>`'s
    /// serde serialization (RFC 3339 with `SecondsFormat::AutoSi` — 0, 3, 6, or
    /// 9 fractional digits — and trailing `Z`).
    const CHRONO_JSON_VECTORS: &[(i64, i32, &str)] = &[
        (1_778_502_896, 0, "2026-05-11T12:34:56Z"),
        (1_778_502_896, 1_000_000, "2026-05-11T12:34:56.001Z"),
        (1_778_502_896, 123_000_000, "2026-05-11T12:34:56.123Z"),
        (1_778_502_896, 123_400_000, "2026-05-11T12:34:56.123400Z"),
        (1_778_502_896, 123_456_000, "2026-05-11T12:34:56.123456Z"),
        (1_778_502_896, 123_456_700, "2026-05-11T12:34:56.123456700Z"),
        (1_778_502_896, 123_456_789, "2026-05-11T12:34:56.123456789Z"),
        (0, 0, "1970-01-01T00:00:00Z"),
    ];

    fn sample_receipt(checked_at: Timestamp) -> Receipt {
        Receipt {
            schema_version: 1,
            tool: ToolReceipt {
                name: "gha-command-proof",
                version: env!("CARGO_PKG_VERSION"),
            },
            checked_at,
            mode: "log".to_owned(),
            summary: Summary::default(),
            checks: Vec::new(),
            commands: Vec::new(),
            env_files: Vec::new(),
            metadata: BTreeMap::new(),
        }
    }

    #[test]
    fn checked_at_json_matches_chrono_auto_si_rfc3339_vectors() {
        for &(secs, nanos, expected) in CHRONO_JSON_VECTORS {
            let ts = Timestamp::new(secs, nanos).expect("valid jiff timestamp");
            let receipt = sample_receipt(ts);
            let value = serde_json::to_value(&receipt).expect("serialize receipt");
            assert_eq!(
                value["checked_at"].as_str(),
                Some(expected),
                "secs={secs}, nanos={nanos}"
            );
        }
    }

    #[test]
    fn legacy_chrono_receipt_json_deserializes_with_jiff_timestamp() {
        #[derive(Debug, Deserialize)]
        struct LegacyReceipt {
            schema_version: u8,
            checked_at: Timestamp,
            mode: String,
        }

        for &(secs, nanos, wire) in CHRONO_JSON_VECTORS {
            let legacy_json = serde_json::json!({
                "schema_version": 1,
                "tool": { "name": "gha-command-proof", "version": "1.0.0" },
                "checked_at": wire,
                "mode": "step",
                "summary": { "passed": 1, "warned": 0, "failed": 0, "skipped": 0 },
                "checks": []
            });
            let loaded: LegacyReceipt =
                serde_json::from_value(legacy_json).expect("load legacy 1.0.0 receipt");
            assert_eq!(loaded.schema_version, 1);
            assert_eq!(loaded.mode, "step");
            assert_eq!(
                loaded.checked_at,
                Timestamp::new(secs, nanos).expect("expected timestamp"),
                "wire={wire}"
            );
            // Re-serializing through `Receipt` reproduces the exact same bytes.
            let reserialized =
                serde_json::to_value(sample_receipt(loaded.checked_at)).expect("reserialize");
            assert_eq!(reserialized["checked_at"].as_str(), Some(wire));
        }

        // Also accept explicit +00:00 offset emitted by older RFC 3339 writers.
        let with_offset: LegacyReceipt = serde_json::from_value(serde_json::json!({
            "schema_version": 1,
            "checked_at": "2026-05-11T12:34:56.123456+00:00",
            "mode": "log"
        }))
        .expect("load +00:00 offset receipt");
        assert_eq!(
            with_offset.checked_at,
            Timestamp::new(1_778_502_896, 123_456_000).unwrap()
        );

        // Pre-epoch timestamps also keep 0/3/6/9 AutoSi digits and trailing Z.
        let pre_epoch: Timestamp = "1969-12-31T23:59:59.123400Z".parse().unwrap();
        let serialized = serde_json::to_value(sample_receipt(pre_epoch)).unwrap();
        assert_eq!(
            serialized["checked_at"].as_str(),
            Some("1969-12-31T23:59:59.123400Z")
        );
    }
}
