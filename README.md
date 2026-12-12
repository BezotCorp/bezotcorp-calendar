# bezotcorp-calendar

**English** · [Français](i18n/fr/README.md)

Gregorian calendar utilities for leap years, month lengths, and date parsing.

## Installation

```toml
[dependencies]
bezotcorp-calendar = "0.1.0"
```

## Example

```rust
use bezotcorp_calendar::Calendar;

assert!(Calendar::is_leap_year(2024));
assert_eq!(Calendar::days_in_month(2024, 2), Some(29));

assert!(Calendar::parse_date("2024-02-29").is_some());
assert!(Calendar::parse_date("2023-02-29").is_none());
```

## Features

- Determine whether a Gregorian year is a leap year.
- Retrieve the number of days in a specified month.
- Parse calendar dates using the `YYYY-MM-DD` format.
- Reject invalid calendar dates.

Date parsing returns a `chrono::NaiveDate` when successful.

## Documentation

- [Documentation](documentation/TOC.md)

## License

[Apache-2.0](LICENSE)
