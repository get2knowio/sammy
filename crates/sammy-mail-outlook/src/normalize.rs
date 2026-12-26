//! From what the answer holds to the fields of decision 02 (contracts/outlook-provider.md §5):
//! text decoding, the sender rule and the time. Plain, platform-neutral code that reads no clock
//! and no time zone.

use sammy_core::ReceivedAt;

/// The one address type that is an internet address.
const INTERNET: &str = "SMTP";

/// UTF-16 code units to characters; an unpaired surrogate becomes U+FFFD. Nothing is trimmed,
/// folded or normalized.
pub(crate) fn decode(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

/// The name and the address of a sender. An absent or empty part is none, and the address is
/// given only when its type is exactly `SMTP` (issue #20). Nothing is parsed out of either.
pub(crate) fn sender(
    name: Option<String>,
    kind: Option<&str>,
    address: Option<String>,
) -> (Option<String>, Option<String>) {
    let some = |text: &String| !text.is_empty();
    (
        name.filter(some),
        address.filter(some).filter(|_| kind == Some(INTERNET)),
    )
}

/// The year, month and day of a number of days since 1970-01-01, in the proleptic Gregorian
/// calendar (the era arithmetic of H. Hinnant's `civil_from_days`).
fn civil(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // Months counted from March.
    let from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * from_march + 2) / 5 + 1;
    let month = if from_march < 10 {
        from_march + 3
    } else {
        from_march - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// The instant cut, not rounded, to its whole second, as `YYYY-MM-DDTHH:MM:SSZ`. `None` for a
/// year outside 0000 to 9999.
pub(crate) fn received_at(milliseconds: i64) -> Option<ReceivedAt> {
    let seconds = milliseconds.div_euclid(1_000);
    let (year, month, day) = civil(seconds.div_euclid(86_400));
    if !(0..=9_999).contains(&year) {
        return None;
    }
    let of_day = seconds.rem_euclid(86_400);
    let (hour, minute, second) = (of_day / 3_600, of_day / 60 % 60, of_day % 60);
    ReceivedAt::parse(&format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"
    ))
}

#[cfg(test)]
mod tests {
    use sammy_core::Sender;

    use super::{decode, received_at, sender};

    fn time(milliseconds: i64) -> Option<String> {
        received_at(milliseconds).map(|at| at.as_str().to_owned())
    }

    #[test]
    fn o23_milliseconds_to_time() {
        for (milliseconds, expected) in [
            (0, "1970-01-01T00:00:00Z"),
            (999, "1970-01-01T00:00:00Z"),
            (1_000, "1970-01-01T00:00:01Z"),
            (-1, "1969-12-31T23:59:59Z"),
            (-1_000, "1969-12-31T23:59:59Z"),
            (-1_001, "1969-12-31T23:59:58Z"),
            // The ten instants of the fixtures.
            (1_795_161_600_000, "2026-11-20T08:00:00Z"),
            (1_795_122_300_000, "2026-11-19T21:05:00Z"),
            (1_795_082_400_000, "2026-11-19T10:00:00Z"),
            (1_794_987_000_000, "2026-11-18T07:30:00Z"),
            (1_794_761_110_000, "2026-11-15T16:45:10Z"),
            (1_794_474_000_000, "2026-11-12T09:00:00Z"),
            (1_794_312_000_000, "2026-11-10T12:00:00Z"),
            (1_793_903_400_000, "2026-11-05T18:30:00Z"),
            (1_793_903_400_900, "2026-11-05T18:30:00Z"),
            (1_793_186_400_000, "2026-10-28T11:20:00Z"),
            (1_709_164_800_000, "2024-02-29T00:00:00Z"),
            (4_107_542_400_000, "2100-03-01T00:00:00Z"),
            (4_107_542_399_999, "2100-02-28T23:59:59Z"),
            (253_402_300_799_999, "9999-12-31T23:59:59Z"),
            (-62_167_219_200_000, "0000-01-01T00:00:00Z"),
        ] {
            assert_eq!(
                time(milliseconds).as_deref(),
                Some(expected),
                "{milliseconds}"
            );
        }
        for out_of_range in [
            253_402_300_800_000,
            -62_167_219_200_001,
            9_999_999_999_999_999,
            -9_999_999_999_999_999,
        ] {
            assert_eq!(time(out_of_range), None, "{out_of_range}");
        }
    }

    #[test]
    fn o24_the_sender_rule() {
        let given = |name: Option<&str>, kind: Option<&str>, address: Option<&str>| {
            sender(name.map(str::to_owned), kind, address.map(str::to_owned))
        };
        let text = |value: &str| Some(value.to_owned());
        let (books, orders) = (Some("Fixture Books"), Some("orders@books.example"));
        assert_eq!(
            given(books, Some("SMTP"), orders),
            (text("Fixture Books"), text("orders@books.example"))
        );
        assert_eq!(
            given(books, Some("EX"), Some("/o=Org/cn=x")),
            (text("Fixture Books"), None)
        );
        for kind in [Some("smtp"), Some("SMTP "), Some(""), None] {
            assert_eq!(
                given(books, kind, orders),
                (text("Fixture Books"), None),
                "{kind:?}"
            );
        }
        assert_eq!(
            given(None, Some("SMTP"), orders),
            (None, text("orders@books.example"))
        );
        assert_eq!(
            given(Some("Name"), Some("SMTP"), Some("")),
            (text("Name"), None)
        );
        assert_eq!(
            given(Some("Name"), Some("SMTP"), None),
            (text("Name"), None)
        );
        assert_eq!(given(None, None, None), (None, None));
        assert_eq!(given(Some(""), None, None), (None, None));

        // The bounds are the contract's own constructor's.
        let (name, address) = given(Some(&"n".repeat(300)), Some("SMTP"), Some(&"a".repeat(400)));
        let cut = Sender::new(name, address);
        assert_eq!(cut.name().map(str::len), Some(255));
        assert_eq!(cut.address().map(str::len), Some(320));
    }

    #[test]
    fn o25_decoding() {
        let astral: Vec<u16> = "😀".encode_utf16().collect();
        assert_eq!(astral.len(), 2);
        assert_eq!(decode(&astral), "😀");
        assert_eq!(decode(&[0x61, 0xd800, 0x62]), "a\u{fffd}b");
        assert_eq!(decode(&[0x61, 0xdc00, 0x62]), "a\u{fffd}b");
        assert_eq!(decode(&[0x0a, 0x09, 0x00, 0x20]), "\n\t\0 ");
    }
}
